//! The builds of the PDF.
//!
//! LaTeX reads the whole document, as often as it takes: the table of contents
//! and the references that it sets are those that it wrote the time before.
//! After each pass, the toolchain's post-processor makes the diagrams, the
//! tables and the report from what LaTeX noted of the artifacts. In the
//! toolchain, `latexmk` does so, with programs that come with the project.
//! Here reqman's own do it, on a copy of the sources, so that nothing of the
//! project changes but its PDF.

// IMP-EDITOR.BUILD-01: satisfy FDS-VIEW.BUILD-01 partial: steps 2 to 6, the progress, the failures and the invariants; session/order.rs reads the sources, builds.py runs the post-processor, pdf.rs puts the PDF in its place, server.rs takes the requests, and reqman-ui shows all that

use crate::bench::{Bench, Cut, Project, Reads, SAID, Task, held, remove};
use crate::drawing::ARGUMENTS;
use crate::log::{self, Fault, Pages};
use crate::overview::REPORT;
use crate::pdf;
use reqman_api::{Build, Problem, Severity, Spot, Stage};
use reqman_git::programs;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

/// The toolchain's post-processor, and what runs it for a build. LaTeX, which
/// writes in the directory of its build alone, changes neither.
const TOOLS: &str = "toolchain";
const PROGRAMS: [(&str, &str); 2] = [("reqman-report.py", REPORT), ("builds.py", include_str!("builds.py"))];

/// What LaTeX reads first, in the place of the main file.
const ENTRY: &str = "reqman-build.tex";

/// Where the post-processor writes. No project has a directory of this name,
/// so LaTeX finds nothing there that an earlier build left in the project.
const FRAGMENTS: &str = "reqman-fragments";

/// What LaTeX writes for its next pass. Before the first, there is one of each
/// all the same, and empty: LaTeX would find the one beside the main file
/// otherwise, which an earlier build left in the project.
const BACK: [&str; 9] = ["aux", "toc", "lof", "lot", "lol", "loa", "loe", "tdo", "out"];

/// How often LaTeX reads the document at most.
const PASSES: u32 = 10;

/// How long a program may take.
const LIMIT: Duration = Duration::from_secs(600);

/// How often somebody looks how far it has come.
const PAUSE: Duration = Duration::from_millis(50);

/// How many names a note lists.
const NAMED: usize = 5;

/// What somebody requested to build: the sources as they were then.
#[derive(Clone, Debug)]
pub struct Order {
    /// When they were read.
    pub at: SystemTime,
    pub project: Project,
    /// The main file, by its path from the root.
    pub main: String,
    /// The sources, by theirs.
    pub files: BTreeMap<String, String>,
    /// The implementation markers of the code, in the order of its files.
    pub markers: Vec<Marker>,
    pub places: Places,
}

/// An implementation marker, as the post-processor has one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Marker {
    #[serde(rename = "Source_ID")]
    pub id: String,
    #[serde(rename = "Target_ID")]
    pub target: String,
    #[serde(rename = "Rel_Type")]
    pub kind: String,
    /// The address of its line, where a code host shows it.
    #[serde(rename = "URL")]
    pub address: Option<String>,
    /// What the document says of it.
    #[serde(rename = "Display")]
    pub shown: String,
}

/// Which artifact or section the lines of the sources belong to.
#[derive(Clone, Debug, Default)]
pub struct Places(pub Vec<Stretch>);

/// Lines of a file that belong to an artifact, or to the text that a section
/// has of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stretch {
    pub file: String,
    /// The first one and the last one.
    pub lines: (u32, u32),
    /// What a reader calls it, and how the page goes there.
    pub name: String,
    pub spot: Spot,
}

impl Places {
    /// Whose a line is. Between the texts of a section stand lines that say
    /// nothing, and yet LaTeX may stop there: they belong to the section whose
    /// text began last.
    fn at(&self, file: &str, line: u32) -> Option<&Stretch> {
        let here = || self.0.iter().filter(|s| s.file == file);
        let holds = here().find(|s| (s.lines.0..=s.lines.1).contains(&line));
        let sections = || here().filter(|s| matches!(s.spot, Spot::Section(_)) && s.lines.0 <= line);
        holds.or_else(|| sections().max_by_key(|s| s.lines.0))
    }

    /// The artifact that a file of the post-processor's is about.
    fn of(&self, made: &str) -> Option<&Stretch> {
        let (stem, _) = made.rsplit_once('.')?;
        self.0.iter().find(|s| {
            let before = stem.strip_suffix(s.name.as_str()).filter(|_| matches!(s.spot, Spot::Artifact(_)));
            before.is_some_and(|before| before.ends_with('-'))
        })
    }
}

/// Builds the PDF of a specification, one at a time.
pub struct Builds(Arc<Yard>);

/// What the thread of a build shares with those who ask for it.
struct Yard {
    bench: Arc<Bench>,
    state: Mutex<State>,
    /// Whether somebody still wants the one under way.
    wanted: AtomicBool,
}

#[derive(Default)]
struct State {
    /// The last one, or the one under way.
    last: Option<Build>,
    thread: Option<JoinHandle<()>>,
    /// What the last whole one has left, for the next.
    kept: Option<Arc<Made>>,
}

/// Why there is no new PDF.
enum End {
    Stopped,
    Failed {
        problem: Box<Problem>,
        /// Whether LaTeX met an error in its first pass. It may lie in what an
        /// earlier build wrote.
        early: bool,
    },
}

impl From<Problem> for End {
    fn from(problem: Problem) -> End {
        End::Failed { problem: Box::new(problem), early: false }
    }
}

impl From<String> for End {
    fn from(message: String) -> End {
        problem(message).into()
    }
}

fn problem(message: String) -> Problem {
    Problem { rule: "build".to_string(), severity: Severity::Error, message, ..Default::default() }
}

impl Builds {
    /// Builds where LaTeX also draws.
    pub fn on(bench: Arc<Bench>) -> Builds {
        Builds(Arc::new(Yard { bench, state: Mutex::default(), wanted: AtomicBool::new(false) }))
    }

    /// The last one, or the one under way.
    pub fn now(&self) -> Option<Build> {
        held(&self.0.state).last.clone()
    }

    /// Starts one, unless one is under way, and says which is.
    pub fn begin(&self, order: Order) -> Build {
        let mut state = held(&self.0.state);
        if let Some(build) = state.last.clone().filter(Build::runs) {
            return build;
        }
        self.0.wanted.store(true, Ordering::Relaxed);
        let yard = self.0.clone();
        let thread = std::thread::Builder::new().name("build".to_string()).spawn(move || yard.build(&order));
        let stage = match &thread {
            Ok(_) => Stage::default(),
            Err(e) => Stage::Failed(problem(format!("This machine starts no build: {e}."))),
        };
        state.thread = thread.ok();
        let build = Build { number: state.last.as_ref().map_or(1, |b| b.number + 1), stage };
        state.last = Some(build.clone());
        build
    }

    /// Has the one under way end, without waiting for it.
    pub fn give_up(&self) {
        self.0.wanted.store(false, Ordering::Relaxed);
    }

    /// Ends the one under way, with its programs, and says how it ended.
    pub fn stop(&self) -> Option<Build> {
        self.give_up();
        let thread = held(&self.0.state).thread.take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
        self.now()
    }
}

impl Yard {
    fn goes_on(&self) -> bool {
        self.wanted.load(Ordering::Relaxed)
    }

    fn show(&self, stage: Stage) {
        if let Some(build) = &mut held(&self.state).last {
            build.stage = stage;
        }
    }

    fn build(&self, order: &Order) {
        let made = catch_unwind(AssertUnwindSafe(|| self.make(order)));
        self.show(match made {
            Ok(Ok(notes)) => Stage::Done(notes),
            Ok(Err(End::Stopped)) => Stage::Stopped,
            Ok(Err(End::Failed { problem, .. })) => Stage::Failed(*problem),
            Err(_) => Stage::Failed(problem("The editor failed over this build.".to_string())),
        });
    }

    /// Builds the PDF, puts it in its place, and says what it lacks.
    fn make(&self, order: &Order) -> Result<Vec<String>, End> {
        let main = order.project.root.join(&order.main);
        let to = pdf::place(&main).map_err(|why| format!("{why}."))?;
        self.look_for_programs(order)?;
        let kept = held(&self.state).kept.clone().filter(|kept| kept.main == order.main);
        let made = match self.passes(order, kept.as_deref()) {
            Err(End::Failed { early: true, .. }) if kept.is_some() => self.passes(order, None),
            made => made,
        }?;
        let whole = made.desk.of_job("pdf");
        self.hand_over(&whole, &to, &pdf::name(&main.with_extension("pdf")), order.at)?;
        let _ = std::fs::remove_file(whole);
        let notes = made.notes.clone();
        let before = held(&self.state).kept.replace(Arc::new(made));
        drop((kept, before));
        Ok(notes)
    }

    /// Finds out what this machine lacks before LaTeX is at work for minutes.
    fn look_for_programs(&self, order: &Order) -> Result<(), End> {
        if programs::find("pdflatex").is_none() {
            return Err(lacks("pdflatex").into());
        }
        let bench = self.bench.path()?;
        let tools = bench.join(TOOLS);
        let wrong = |e: std::io::Error| format!("{}: {e}.", tools.display());
        std::fs::create_dir_all(&tools).map_err(wrong)?;
        PROGRAMS.iter().try_for_each(|(name, text)| std::fs::write(tools.join(name), text)).map_err(wrong)?;
        let dir = tempfile::Builder::new().prefix("programs-").tempdir_in(bench).map_err(wrong)?;
        self.python(&[], dir.path(), order)
    }

    /// Runs the post-processor, or, without arguments, has it say what it
    /// lacks.
    fn python(&self, args: &[&str], dir: &Path, order: &Order) -> Result<(), End> {
        let program = self.bench.path()?.join(TOOLS).join(PROGRAMS[1].0).display().to_string();
        let args: Vec<&str> = ["-B", program.as_str()].into_iter().chain(args.iter().copied()).collect();
        let goes_on = || self.goes_on();
        let task = Task::new("python3", &args, Reads::Written, dir, LIMIT);
        if self.run(&Task { watch: Some((PAUSE, &goes_on)), ..task }, order)? {
            return Ok(());
        }
        let said = std::fs::read(dir.join(SAID)).unwrap_or_default();
        let said = String::from_utf8_lossy(&said);
        let last = said.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("it does not say why");
        Err(match last.strip_prefix("reqman: ") {
            Some(why) => why.to_string(),
            None => format!("The toolchain's post-processor stopped: {last}."),
        }
        .into())
    }

    fn run(&self, task: &Task, order: &Order) -> Result<bool, End> {
        self.bench.run(task, &order.project).map_err(|cut| match cut {
            Cut::Stopped if !self.goes_on() => End::Stopped,
            Cut::Stopped => {
                format!("{} was not done after {} minutes.", called(task.program), LIMIT.as_secs() / 60).into()
            }
            Cut::Missing => lacks(task.program).into(),
            Cut::Unable(why) => why.into(),
            Cut::Asks(why) | Cut::Refused(why) => held_to(&why).into(),
        })
    }

    /// Has LaTeX read the document until there is nothing new for it to read.
    fn passes(&self, order: &Order, kept: Option<&Made>) -> Result<Made, End> {
        let desk = Desk::lay_out(self.bench.path()?, order, kept)?;
        let (out, markers) = (desk.out.display().to_string(), desk.dir.join(MARKERS).display().to_string());
        let noted = desk.out.join(FRAGMENTS).join(format!("{}-artifacts.csv", desk.job));
        let mut before = desk.written();
        // It writes no PDF where another pass is sure to follow.
        let mut pass = Pass { number: 1, of: kept.map(|kept| kept.pages), draft: kept.is_none() };
        loop {
            let (pages, owed) = self.pass(order, &desk, pass)?;
            if noted.is_file() {
                self.python(&[&out, &desk.job, FRAGMENTS, &markers], &desk.dir, order)?;
            }
            let after = desk.written();
            let changed = |file: &String| before.get(file) != after.get(file);
            let new = after.keys().any(|file| !before.contains_key(file)) || desk.read().iter().any(changed);
            if (new || pass.draft) && pass.number < PASSES {
                pass = Pass { number: pass.number + 1, of: Some(pages), draft: false };
                before = after;
                continue;
            }
            if let Some(fault) = owed {
                return Err(desk.told(&fault, order).into());
            }
            if !pdf::is_whole(&desk.of_job("pdf")) {
                return Err("LaTeX made no PDF: the document has no page.".to_string().into());
            }
            let mut notes = Vec::from_iter(leads_nowhere(&log::undefined(&desk.log())));
            if new {
                notes.push(format!(
                    "LaTeX has read the document {PASSES} times, and it still changes: a number in it may be wrong."
                ));
            }
            let files = after.into_keys().collect();
            return Ok(Made { main: order.main.clone(), files, pages, notes, desk });
        }
    }

    /// One pass. It says how many pages LaTeX has set, and gives an error that
    /// the next one may be without.
    fn pass(&self, order: &Order, desk: &Desk, pass: Pass) -> Result<(u32, Option<Fault>), End> {
        let (done, pages) = self.latex(order, desk, pass, true)?;
        if done {
            return Ok((pages, None));
        }
        // An error that counts ends the build here.
        desk.judge(order, pass)?;
        // LaTeX has to come to the end of the document for the next pass to be
        // without the others.
        let (done, pages) = self.latex(order, desk, pass, false)?;
        Ok((pages, if done { None } else { desk.judge(order, pass)? }))
    }

    /// Runs LaTeX on the document, to the end or up to the first error. It says
    /// whether LaTeX found nothing wrong, and how many pages it has set.
    fn latex(&self, order: &Order, desk: &Desk, pass: Pass, halts: bool) -> Result<(bool, u32), End> {
        let (job, out) = (format!("-jobname={}", desk.job), format!("-output-directory={}", desk.out.display()));
        let mut args = ARGUMENTS.to_vec();
        args.extend(["-recorder", &job, &out]);
        args.extend(halts.then_some("-halt-on-error"));
        args.extend(pass.draft.then_some("-draftmode"));
        args.push(ENTRY);
        let prints = desk.dir.join("prints.txt");
        let come = Mutex::new((Pages::default(), 0));
        let look = || {
            let (pages, from) = &mut *held(&come);
            let mut new = Vec::new();
            if let Ok(mut file) = File::open(&prints)
                && file.seek(SeekFrom::Start(*from)).is_ok()
                && let Ok(n) = file.read_to_end(&mut new)
            {
                *from += n as u64;
            }
            pages.read(&new);
            self.show(Stage::Pass { number: pass.number, page: pages.count, of: pass.of });
            self.goes_on()
        };
        let task = Task {
            at: Some(&order.project.directory),
            first: Some(&desk.out),
            prints: Some(&prints),
            watch: Some((PAUSE, &look)),
            ..Task::new("pdflatex", &args, Reads::Document, &desk.dir, LIMIT)
        };
        let done = self.run(&task, order)?;
        look();
        let pages = held(&come).0.count;
        Ok((done, pages))
    }

    /// Puts the PDF in its place. Windows lets nobody replace one that another
    /// program shows, so the build waits for that to end.
    fn hand_over(&self, whole: &Path, to: &Path, name: &str, at: SystemTime) -> Result<(), End> {
        let mut failed = false;
        while let Err(e) = pdf::put(whole, to, at) {
            let open = pdf::open_elsewhere(to);
            // The program may have closed it in between.
            if !open && failed {
                return Err(format!("{name} cannot be written: {e}.").into());
            }
            failed = !open;
            if open {
                self.show(Stage::Waits(name.to_string()));
            }
            for _ in 0..20 {
                if !self.goes_on() {
                    return Err(End::Stopped);
                }
                std::thread::sleep(PAUSE);
            }
        }
        Ok(())
    }
}

/// What a build says of a program that this machine does not have.
fn lacks(program: &str) -> String {
    format!("The build of the PDF needs {}, which is not on this machine.", called(program))
}

/// What a build says where nothing holds LaTeX, for this reason.
pub fn held_to(why: &str) -> String {
    format!("reqman builds the PDF only where the system holds LaTeX to the files of the specification: {why}.")
}

fn called(program: &str) -> &str {
    match program {
        "pdflatex" => "LaTeX",
        "python3" => "Python",
        other => other,
    }
}

/// The note on what the document refers to and does not have.
fn leads_nowhere(names: &[String]) -> Option<String> {
    let shown: Vec<String> = names.iter().take(NAMED).map(|name| format!("`{name}`")).collect();
    let listed = match (names.len(), shown.split_last()?) {
        (n, _) if n > NAMED => format!("{} and {} more", shown.join(", "), n - NAMED),
        (1, (last, _)) => last.clone(),
        (_, (last, others)) => format!("{} and {last}", others.join(", ")),
    };
    Some(format!("The document refers to {listed}, which it does not have."))
}

/// Whether the next pass may be without an error: LaTeX takes the number of a
/// thing that it has not met yet for none.
fn may_pass(fault: &Fault) -> bool {
    let says = |start: &str| fault.message.starts_with(start);
    says("Missing number") || says("Illegal unit of measure") || says("LaTeX does not know `\\r@")
}

/// Which time LaTeX reads the document.
#[derive(Clone, Copy)]
struct Pass {
    number: u32,
    /// How many pages the document had the time before.
    of: Option<u32>,
    /// Whether it writes no PDF.
    draft: bool,
}

/// What a whole build has left. The next one starts from it, and takes fewer
/// passes.
struct Made {
    desk: Desk,
    main: String,
    /// What LaTeX and the post-processor have written, by their paths from the
    /// directory where LaTeX writes.
    files: Vec<String>,
    pages: u32,
    /// What the document lacks.
    notes: Vec<String>,
}

/// Where a build works: a directory of its own on the bench, which goes with
/// it.
struct Desk {
    dir: PathBuf,
    /// The copies of the sources, each under its path from the root.
    tree: PathBuf,
    copies: HashSet<PathBuf>,
    /// Where LaTeX writes: beside the copy of the main file.
    out: PathBuf,
    /// What LaTeX calls the document.
    job: String,
}

/// The file with the markers, for the post-processor.
const MARKERS: &str = "markers.json";

impl Drop for Desk {
    fn drop(&mut self) {
        remove(&self.dir);
    }
}

impl Desk {
    fn lay_out(bench: &Path, order: &Order, kept: Option<&Made>) -> Result<Desk, String> {
        let main = Path::new(&order.main);
        let dir = tempfile::Builder::new().prefix("build-").tempdir_in(bench);
        let dir = dir.map_err(|e| format!("{}: {e}.", bench.display()))?.keep();
        let tree = dir.join("tree");
        let desk = Desk {
            out: plain(&tree.join(main.parent().unwrap_or(main))),
            job: main.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
            copies: order.files.keys().filter(|name| is_plain(name)).map(|name| tree.join(name)).collect(),
            tree,
            dir,
        };
        desk.fill(order, kept).map_err(|e| format!("{}: {e}.", desk.dir.display()))?;
        Ok(desk)
    }

    fn fill(&self, order: &Order, kept: Option<&Made>) -> std::io::Result<()> {
        let room = |file: &Path| std::fs::create_dir_all(file.parent().unwrap_or(&self.dir));
        std::fs::create_dir_all(self.out.join(FRAGMENTS))?;
        for (name, text) in order.files.iter().filter(|(name, _)| is_plain(name)) {
            let copy = self.tree.join(name);
            room(&copy)?;
            std::fs::write(copy, text)?;
        }
        if let Some(kept) = kept {
            for name in &kept.files {
                let to = self.out.join(name);
                // A source of that name may have come since.
                if !self.copies.contains(&to) {
                    room(&to)?;
                    std::fs::copy(kept.desk.out.join(name), to)?;
                }
            }
        }
        for file in BACK.iter().map(|end| self.of_job(end)).filter(|file| !file.exists()) {
            std::fs::write(file, "")?;
        }
        std::fs::write(self.out.join(ENTRY), entry(&format!("{}.tex", self.job)))?;
        std::fs::write(self.dir.join(MARKERS), serde_json::to_vec(&order.markers)?)
    }

    /// The file of the document with this ending.
    fn of_job(&self, end: &str) -> PathBuf {
        self.out.join(format!("{}.{end}", self.job))
    }

    fn log(&self) -> String {
        String::from_utf8_lossy(&std::fs::read(self.of_job("log")).unwrap_or_default()).into_owned()
    }

    /// What LaTeX and the post-processor have written that a pass may read, by
    /// the names that `named` gives them, and what it says.
    fn written(&self) -> BTreeMap<String, [u8; 32]> {
        let mut out = BTreeMap::new();
        let ours = [self.of_job("log"), self.of_job("pdf"), self.of_job("fls"), self.out.join(ENTRY)];
        let mut dirs = vec![self.out.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                    dirs.push(path);
                } else if !self.copies.contains(&path)
                    && !ours.contains(&path)
                    && let (Some(name), Ok(bytes)) = (self.named(&path), std::fs::read(&path))
                {
                    out.insert(name, Sha256::digest(bytes).into());
                }
            }
        }
        out
    }

    /// A file by its path from where LaTeX writes.
    fn named(&self, path: &Path) -> Option<String> {
        path.strip_prefix(&self.out).ok().map(slashed)
    }

    /// Which of the files there the last pass read, by the same names.
    fn read(&self) -> BTreeSet<String> {
        let listed = std::fs::read(self.of_job("fls")).unwrap_or_default();
        let listed = String::from_utf8_lossy(&listed);
        let inputs = listed.lines().filter_map(|l| l.strip_prefix("INPUT "));
        let read: BTreeSet<String> = inputs.filter_map(|file| self.named(Path::new(file))).collect();
        // LaTeX read this one from there. If the list has it under another
        // name, it may have others so, too.
        if read.contains(ENTRY) { read } else { self.written().into_keys().collect() }
    }

    /// Ends the build at an error that counts, once LaTeX has found something
    /// wrong. Otherwise it gives the first of those that the next pass may be
    /// without.
    fn judge(&self, order: &Order, pass: Pass) -> Result<Option<Fault>, End> {
        let log = self.log();
        let faults = log::faults(&log);
        let problem = match faults.iter().find(|fault| !may_pass(fault)) {
            Some(fault) => self.told(fault, order),
            None if faults.is_empty() => {
                let said =
                    String::from_utf8_lossy(&std::fs::read(self.dir.join(SAID)).unwrap_or_default()).into_owned();
                let why = log::refused(&said, &order.project.root).unwrap_or_else(|| log::last(&log));
                problem(format!("{}.", self.without_places(&why, order)))
            }
            None => return Ok(faults.into_iter().next()),
        };
        Err(End::Failed { problem: Box::new(problem), early: pass.number == 1 })
    }

    // IMP-EDITOR.BUILDFAIL-01: satisfy FDS-VIEW.BUILD-01 partial: of the failures, the message of an error with the artifact, the section or the file whose line LaTeX was reading
    /// An error, with the artifact or the section whose source LaTeX was
    /// reading, or else with the file and the line.
    fn told(&self, fault: &Fault, order: &Order) -> Problem {
        if fault.message == log::ENDLESS {
            let main = order.main.clone();
            let message = "The document does not end: its main file has no `\\end{document}`, or LaTeX does not \
                           come to it.";
            return Problem { place: main.clone(), spot: Spot::File(main, None), ..problem(message.to_string()) };
        }
        let message = self.without_places(&fault.message, order);
        let Some((file, line)) = &fault.place else { return problem(format!("{message}.")) };
        let path = plain(&order.project.directory.join(file));
        let written = self.named(&path).filter(|_| !self.copies.contains(&path));
        // The name that a source has in the repository, whether LaTeX read the
        // copy of it or, as for a package, the file itself.
        let lies = [&self.tree, &order.project.root].into_iter().find_map(|dir| path.strip_prefix(dir).ok());
        if let (Some(name), None) = (lies.map(slashed), &written) {
            return match order.places.at(&name, *line) {
                Some(s) => Problem {
                    place: s.name.clone(),
                    spot: s.spot.clone(),
                    ..problem(format!("{message} ({name}, line {line})."))
                },
                None => Problem {
                    place: format!("{name}:{line}"),
                    spot: Spot::File(name, Some(*line)),
                    ..problem(format!("{message}."))
                },
            };
        }
        let Some(name) = written else {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            return Problem { place: format!("{name}:{line}"), ..problem(format!("{message}.")) };
        };
        // LaTeX or the post-processor has written it, and nobody else has it.
        let text = std::fs::read(&path).unwrap_or_default();
        let text = String::from_utf8_lossy(&text);
        let says = text.lines().nth(*line as usize - 1).unwrap_or_default().trim();
        let says: String = says.chars().take(200).collect();
        let message = format!("{message}, where the toolchain has written `{says}`.");
        match order.places.of(&name) {
            Some(s) => Problem { place: s.name.clone(), spot: s.spot.clone(), ..problem(message) },
            None => problem(message),
        }
    }

    /// A message without the directories of this machine. Those who share the
    /// editor are not told of them.
    fn without_places(&self, message: &str, order: &Order) -> String {
        let mut out = message.to_string();
        for dir in [&self.out, &self.tree, &self.dir, &order.project.directory, &order.project.root] {
            let named = dir.display().to_string();
            for form in [named.replace('\\', "/"), named] {
                out = out.replace(&format!("{form}/"), "").replace(&format!("{form}\\"), "");
            }
        }
        out
    }
}

/// Has LaTeX read a main file as if it were that itself, and write what it
/// notes of the artifacts into the directory of the post-processor. The
/// document names another one in its preamble.
fn entry(main: &str) -> String {
    let told = format!("\\ifdefined\\reqmanoutdir\\reqmanoutdir{{{FRAGMENTS}}}\\fi");
    format!(
        "\\ifdefined\\AddToHook\\AddToHook{{begindocument/before}}{{{told}}}\\else\\AtBeginDocument{{{told}}}\\fi\n\
         \\def\\reqmanread#1{{\\endgroup\\csname @@input\\endcsname\"\\detokenize{{#1}}\" }}\n\
         \\begingroup\\catcode`\\%=12 \\catcode`\\#=12 \\reqmanread{{{main}}}\n"
    )
}

/// Whether a path from the root names what lies under it.
fn is_plain(name: &str) -> bool {
    Path::new(name).components().all(|c| matches!(c, Component::Normal(_)))
}

/// A path without the steps up in it.
fn plain(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => drop(out.pop()),
            part => out.push(part),
        }
    }
    out
}

/// A path as Git writes one.
fn slashed(path: &Path) -> String {
    path.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Follows a build to its end, which is the last of the stages. None where
    /// this machine lacks a program for it.
    pub(crate) fn follow(builds: &Builds) -> Option<Vec<Stage>> {
        let mut seen: Vec<Stage> = Vec::new();
        loop {
            let build = builds.now().unwrap();
            if seen.last() != Some(&build.stage) {
                seen.push(build.stage.clone());
            }
            match build.stage {
                Stage::Failed(p) if p.message.ends_with("which is not on this machine.") => {
                    eprintln!("Not checked: {}", p.message);
                    return None;
                }
                _ if !build.runs() => return Some(seen),
                _ => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    }

    #[test]
    fn a_line_belongs_to_an_artifact_or_to_the_section_that_began_last() {
        let stretch = |lines, name: &str, spot| Stretch { file: "doc/a.tex".into(), lines, name: name.into(), spot };
        let section = |lines, name: &str| stretch(lines, name, Spot::Section(name.to_lowercase()));
        let artifact = |lines, id: &str| stretch(lines, id, Spot::Artifact(id[..id.len() - 3].into()));
        let places = Places(vec![
            artifact((3, 9), "ABC-X.ONE-01"),
            artifact((14, 16), "ABC-X.ON-01"),
            section((1, 1), "One"),
            section((10, 11), "One"),
            section((20, 20), "Two"),
        ]);
        let at = |file: &str, line| places.at(file, line).map(|s| s.name.as_str());
        let told = [1, 2, 3, 9, 10, 13, 14, 19, 20, 99].map(|line| at("doc/a.tex", line).unwrap());
        let one = "ABC-X.ONE-01";
        assert_eq!(told, ["One", "One", one, one, "One", "One", "ABC-X.ON-01", "One", "Two", "Two"]);
        assert_eq!(at("doc/b.tex", 3), None);

        // The name of the document may end as an identifier does.
        let of = |made: &str| places.of(made).map(|s| s.name.as_str());
        assert_eq!(of("reqman-fragments/a-reqtables-ABC-X.ONE-01.tex"), Some(one));
        assert_eq!(of("reqman-fragments/a-partial-ABC-X.ON-01-tikz.tikz"), None);
        assert_eq!((of("reqman-fragments/a-tracing-report.tex"), of("a.aux"), of("One.tex")), (None, None, None));
    }

    #[test]
    fn what_a_document_lacks_is_listed_up_to_a_point() {
        let names: Vec<String> = ('a'..='g').map(|c| format!("sec:{c}")).collect();
        let told = |n: usize| leads_nowhere(&names[..n]);
        assert_eq!(told(0), None);
        assert_eq!(told(1).unwrap(), "The document refers to `sec:a`, which it does not have.");
        assert_eq!(told(2).unwrap(), "The document refers to `sec:a` and `sec:b`, which it does not have.");
        assert!(told(5).unwrap().contains("`sec:d` and `sec:e`, which"));
        assert!(told(7).unwrap().contains("`sec:d`, `sec:e` and 2 more, which"));
    }

    #[test]
    fn a_path_is_told_from_one_that_leads_out() {
        assert!(is_plain("doc/a.tex") && is_plain("a b.tex"));
        assert!(!is_plain("../a.tex") && !is_plain("doc/../../a.tex") && !is_plain("/a.tex"));
        assert_eq!(plain(Path::new("/tree/doc/./../words/a.tex")), Path::new("/tree/words/a.tex"));
    }
}

//! The drawings of a specification, as LaTeX draws them.
//!
//! A diagram in the sources is LaTeX code, which uses packages and the macros
//! of the document's own preamble, so that only LaTeX draws it as the
//! document has it. The editor gives LaTeX one drawing at a time. What takes
//! the longest is the preamble, so LaTeX reads it once and writes what it
//! then holds to a format, from which each drawing starts. Its SyncTeX file
//! says which line of the source each text of the picture comes from.

// IMP-EDITOR.DRAWING-01: satisfy FDS-VIEW.PICTURE-03 partial: the diagrams, for the editor's preview; formulas stand as their LaTeX
// IMP-EDITOR.OWNSTY-01: satisfy FDS-ARCH.PROGRAMS-02 partial: step 4, the copies of reqman's LaTeX packages, after the specification's own
// IMP-EDITOR.DRAWNFILES-01: satisfy FDS-INTEROP.ELSEWHERE-01 partial: of step 3, the files that the system lets LaTeX read
// IMP-EDITOR.UNHELD-01: satisfy FDS-VIEW.CONSENT-01 partial: step 1, a machine without LaTeX, and that nothing asks where the system holds it

use crate::confine::{self, Reach};
use crate::overview::{self, Overview};
use crate::problems::sentence;
use reqman_api::{self as api, Drawing};
use reqman_git::programs;
use reqman_import::convert::{FLOATS, LOSS_ENVS, OVERVIEW, after_arguments, arguments_at};
use reqman_import::latex;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant, SystemTime};
use tempfile::TempDir;

/// How long LaTeX may take over one drawing.
const LIMIT: Duration = Duration::from_secs(20);

/// How long a preamble that LaTeX stopped at is taken to be as it was: what
/// it missed may have come since.
const AGAIN: Duration = Duration::from_secs(5);

/// How many drawings are kept.
const KEPT: usize = 200;

/// The margin around a drawing, in points.
const MARGIN: &str = "2pt";

/// Follows the preamble. `reqman.sty` then writes beside the drawing, and not
/// in a directory of the document, and sets the parts of a domain's diagram, or
/// of a local one, one under another, without the figure that the page could
/// not hold. The `reqman.sty` of an earlier release, which a specification may
/// hold, knows figures alone for a local diagram: it learns the parts here.
const PROLOGUE: &str = "
\\makeatletter
\\ifdefined\\reqmanoutdir\\reqmanoutdir{.}\\fi
\\ifdefined\\reqmanfloatsfalse\\reqmanfloatsfalse\\fi
\\ifdefined\\reqman@partsalone\\else\\ifdefined\\reqman@partsfigure
\\def\\reqman@partsfigure#1#2#3{\\setcounter{reqman@partno}{1}\\vbox{\\reqman@partsalone{#2}}}
\\def\\reqman@partsalone#1{\\reqmanpartexists{#1}{\\arabic{reqman@partno}}{%
  \\ifnum\\value{reqman@partno}>1\\relax\\vskip 12pt\\fi
  \\hbox{\\reqdiagrampartinput{#1}{\\arabic{reqman@partno}}}%
  \\stepcounter{reqman@partno}\\reqman@partsalone{#1}}{}}
\\fi\\fi
\\makeatother
";

/// The drawing's own source, as LaTeX reads it. A name that starts so is no
/// other file's: LaTeX looks for it beside the page alone, and not first
/// beside the main file, where the project may have one of the same name.
const SOURCE: &str = "./source.tex";

/// What LaTeX says when the preamble is behind it.
const REACHED: &str = "reqman: the drawing begins";

/// Holds what a program says beside its log, as LaTeX does when it ends at a
/// file that it may not open.
const SAID: &str = "said.txt";

/// reqman's own LaTeX packages, as it was built with them, for a
/// specification that holds none: under their names, and under `tools/`,
/// where the predecessor's projects keep them. A new specification starts
/// with copies of them.
pub(crate) const PACKAGES: &[(&str, &str)] = &[
    ("reqman.sty", include_str!("../../../docs/tools/reqman.sty")),
    ("reqman-uml.sty", include_str!("../../../docs/tools/reqman-uml.sty")),
];

/// Where they are, in the directory where LaTeX works.
const OWN: &str = "packages";

/// What LaTeX needs of the document that a drawing belongs to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document {
    /// What its main file says before `\begin{document}`.
    pub preamble: String,
    /// The project's directory, by its real path. A link in it that leads out
    /// is not followed.
    pub root: PathBuf,
    /// The main file's directory, which its inputs are relative to.
    pub directory: PathBuf,
    /// Other directories that hold packages of the project.
    pub packages: Vec<PathBuf>,
    /// What `\reqid` and `\reqdesc` stand for in the drawing.
    pub names: Option<(String, String)>,
    /// What `\reqoverviewdiagram` and `\reqdomaindiagram` show, if the
    /// drawing has them.
    pub overview: Option<Overview>,
    /// Whether the user of this machine answers for its macros, or reqman
    /// wrote them. LaTeX draws no other where the system does not hold it to
    /// the files.
    pub trusted: bool,
}

/// What every drawing of a document starts from.
struct Start {
    document: Document,
    /// The files that LaTeX read for it, as they were.
    read: Vec<(PathBuf, Option<SystemTime>)>,
    made: Instant,
    number: u64,
    /// Its own directory, which goes with it.
    dir: PathBuf,
    /// The format, where LaTeX could write one.
    format: Option<PathBuf>,
    /// Whether a drawing came out of the format already, and whether one that
    /// LaTeX draws did not.
    proven: AtomicBool,
    faulty: AtomicBool,
}

impl Drop for Start {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Start {
    fn holds(&self, document: &Document) -> bool {
        let same = self.document.preamble == document.preamble
            && self.document.directory == document.directory
            && self.document.packages == document.packages;
        let settled = self.format.is_some() || self.made.elapsed() < AGAIN;
        same && settled && self.read.iter().all(|(path, at)| changed(path) == *at)
    }
}

fn changed(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// Draws, and keeps what it has drawn.
pub struct Drawings {
    /// Where LaTeX works. It goes when the editor ends.
    bench: Result<TempDir, String>,
    start: Mutex<Option<Arc<Start>>>,
    known: Mutex<HashMap<String, (u64, Drawing)>>,
    count: AtomicU64,
    /// How many more may be drawn at the same time.
    free: Mutex<usize>,
    freed: Condvar,
    stopping: AtomicBool,
    /// Whether it draws only where the system holds LaTeX to its files.
    strict: bool,
    /// Whether it takes this system for one that does not.
    unheld: bool,
}

/// Why LaTeX, or the program that turns its page into a picture, gave none.
enum Failure {
    /// It is not on this machine, or the machine stopped it.
    Unable(String),
    /// Nothing here holds it to its files, for this reason, and nobody
    /// answers for the document.
    Asks(String),
    /// It stopped at an error in the drawing.
    Stopped(String, Option<u32>),
    /// It stopped before the drawing.
    Preamble(String),
}

impl From<Failure> for Drawing {
    fn from(failure: Failure) -> Drawing {
        match failure {
            Failure::Unable(why) => Drawing::Unable(why),
            Failure::Asks(why) => Drawing::Asks(why),
            Failure::Stopped(message, line) => Drawing::Stopped { message, line },
            Failure::Preamble(m) => {
                Drawing::Unable(format!("LaTeX stops in the document's preamble, before the drawing: {m}."))
            }
        }
    }
}

fn held<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Default for Drawings {
    fn default() -> Drawings {
        Drawings::new()
    }
}

impl Drawings {
    pub fn new() -> Drawings {
        let bench = tempfile::Builder::new().prefix("reqman-editor-").tempdir();
        let bench = bench.and_then(|b| {
            for dir in [b.path().join(OWN), b.path().join(OWN).join("tools")] {
                std::fs::create_dir_all(&dir)?;
                PACKAGES.iter().try_for_each(|(name, text)| std::fs::write(dir.join(name), text))?;
            }
            Ok(b)
        });
        let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
        Drawings {
            bench: bench.map_err(|e| format!("No directory for LaTeX to work in: {e}.")),
            start: Mutex::new(None),
            known: Mutex::new(HashMap::new()),
            count: AtomicU64::new(0),
            free: Mutex::new((cores / 2).clamp(1, 4)),
            freed: Condvar::new(),
            stopping: AtomicBool::new(false),
            strict: false,
            unheld: false,
        }
    }

    /// Draws what others write. LaTeX's own settings do not keep their
    /// drawings from the other files of this machine, so that nothing is
    /// drawn unless the system does.
    pub fn for_others() -> Drawings {
        Drawings { strict: true, ..Drawings::new() }
    }

    /// Draws as on a system that does not hold LaTeX to its files, so that a
    /// test sees on any system what the user then does.
    pub fn unheld() -> Drawings {
        Drawings { unheld: true, ..Drawings::new() }
    }

    /// Ends what LaTeX is at, and draws no more.
    pub fn stop(&self) {
        self.stopping.store(true, Ordering::Relaxed);
    }

    /// Leaves nothing behind.
    pub fn clear(&self) {
        if let Ok(bench) = &self.bench {
            let _ = std::fs::remove_dir_all(bench.path());
        }
    }

    /// Has LaTeX read the preamble ahead of the first drawing.
    pub fn prepare(&self, document: &Document) {
        if let Ok(bench) = &self.bench {
            let _ = self.start(bench.path(), document);
        }
    }

    /// The picture of a drawing, given its LaTeX without comments.
    pub fn draw(&self, document: &Document, source: &str) -> Drawing {
        let bench = match &self.bench {
            Ok(dir) => dir.path(),
            Err(e) => return Drawing::Unable(e.clone()),
        };
        let start = match self.start(bench, document) {
            Ok(s) => s,
            Err(e) => return e.into(),
        };
        let shown = document.overview.as_ref().map(|o| Sha256::digest(o.json()));
        let name = format!("{}\n{:?}\n{shown:?}\n{source}", start.number, document.names);
        if let Some((_, drawing)) = held(&self.known).get(&name) {
            return drawing.clone();
        }
        let drawing = {
            let _turn = self.turn();
            match self.typeset(bench, &start, document, source) {
                Ok(picture) => Drawing::Picture(picture),
                Err(stopped @ Failure::Stopped(..)) => stopped.into(),
                // What keeps it lies outside the drawing, and may change.
                Err(other) => return other.into(),
            }
        };
        let mut known = held(&self.known);
        known.insert(name, (self.next(), drawing.clone()));
        if known.len() > KEPT
            && let Some(oldest) = known.iter().min_by_key(|(_, (n, _))| *n).map(|(name, _)| name.clone())
        {
            known.remove(&oldest);
        }
        drawing
    }

    fn next(&self) -> u64 {
        self.count.fetch_add(1, Ordering::Relaxed)
    }

    /// Waits until there is room for one more at a time.
    fn turn(&self) -> Turn<'_> {
        let mut free = held(&self.free);
        while *free == 0 {
            free = self.freed.wait(free).unwrap_or_else(|e| e.into_inner());
        }
        *free -= 1;
        Turn(self)
    }

    /// What the drawings of a document start from: what is there already, if
    /// the preamble still says the same.
    fn start(&self, bench: &Path, document: &Document) -> Result<Arc<Start>, Failure> {
        let mut held = held(&self.start);
        if let Some(start) = held.as_ref().filter(|s| s.holds(document)) {
            return Ok(start.clone());
        }
        let number = self.next();
        let dir = bench.join(format!("preamble-{number}"));
        let wrong = |e: std::io::Error| Failure::Unable(format!("{}: {e}", dir.display()));
        std::fs::create_dir(&dir).map_err(wrong)?;
        let text = format!("{}{PROLOGUE}{}\\dump\n", document.preamble, fonts().switch);
        std::fs::write(dir.join("preamble.tex"), text).map_err(wrong)?;
        let mut args = ARGUMENTS.to_vec();
        args.extend(["-halt-on-error", "-ini", "-recorder", "-jobname=preamble", "&pdflatex", "./preamble.tex"]);
        // Not every package lets itself be kept in a format. Each drawing
        // then reads the preamble itself.
        let wrote = match self.run("pdflatex", &args, &dir, document) {
            Ok(done) => done,
            Err(e @ (Failure::Unable(_) | Failure::Asks(_))) => {
                let _ = std::fs::remove_dir_all(&dir);
                return Err(e);
            }
            Err(_) => false,
        };
        let format = dir.join("preamble.fmt");
        let start = Arc::new(Start {
            document: document.clone(),
            read: read(&dir),
            made: Instant::now(),
            number,
            format: (wrote && format.is_file()).then_some(format),
            dir,
            proven: AtomicBool::new(false),
            faulty: AtomicBool::new(false),
        });
        *held = Some(start.clone());
        Ok(start)
    }

    fn typeset(&self, bench: &Path, start: &Start, document: &Document, source: &str) -> Result<api::Picture, Failure> {
        let Some(format) = start.format.as_deref().filter(|_| !start.faulty.load(Ordering::Relaxed)) else {
            return self.attempt(bench, None, document, source);
        };
        match self.attempt(bench, Some(format), document, source) {
            Ok(picture) => {
                start.proven.store(true, Ordering::Relaxed);
                Ok(picture)
            }
            // As long as no drawing came out of the format, it may be at
            // fault itself.
            Err(Failure::Stopped(..) | Failure::Preamble(_)) if !start.proven.load(Ordering::Relaxed) => {
                let plain = self.attempt(bench, None, document, source);
                start.faulty.store(plain.is_ok(), Ordering::Relaxed);
                plain
            }
            failed => failed,
        }
    }

    /// Runs LaTeX on one drawing, from a format or from the preamble's text.
    fn attempt(
        &self,
        bench: &Path,
        format: Option<&Path>,
        document: &Document,
        source: &str,
    ) -> Result<api::Picture, Failure> {
        let dir = tempfile::Builder::new().prefix("drawing-").tempdir_in(bench);
        let wrong = |e: std::io::Error| Failure::Unable(format!("{}: {e}", bench.display()));
        let dir = dir.map_err(wrong)?;
        let dir = dir.path();
        let mut body = unframed(source);
        if fonts().bare {
            body.text = named(&body.text);
        }
        let mut text = match format {
            Some(_) => String::new(),
            None => format!("{}{PROLOGUE}{}", document.preamble, fonts().switch),
        };
        text.push_str(&page(&body, document.names.as_ref()));
        std::fs::write(dir.join("drawing.tex"), text).map_err(wrong)?;
        std::fs::write(dir.join(SOURCE), &body.text).map_err(wrong)?;
        if let Some(overview) = &document.overview {
            let program = overview.lay_out(dir).map_err(wrong)?;
            if !self.run("python3", &["-B", program], dir, document)? {
                let why = std::fs::read_to_string(dir.join(overview::WHY));
                let why =
                    why.unwrap_or_else(|_| "The toolchain's post-processor makes no domain overview.".to_string());
                return Err(Failure::Unable(why));
            }
        }

        let named = format.map(|f| format!("-fmt={}", f.with_extension("").display()));
        let mut args = ARGUMENTS.to_vec();
        args.extend(["-halt-on-error", "-synctex=-1"]);
        args.extend(named.as_deref());
        args.push("./drawing.tex");
        let done = self.run("pdflatex", &args, dir, document)?;
        let text = |name: &str| {
            std::fs::read(dir.join(name)).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
        };
        if !done {
            let log = text("drawing.log");
            let ended = || (refused(&text(SAID), &document.root).unwrap_or_else(|| last(&log)), None);
            let (message, line) = trouble(&log, source).unwrap_or_else(ended);
            let reached = log.contains(REACHED);
            return Err(if reached { Failure::Stopped(message, line) } else { Failure::Preamble(message) });
        }
        if !dir.join("drawing.pdf").is_file() {
            return Err(Failure::Stopped("LaTeX draws nothing here".to_string(), None));
        }
        let drawn = self.run("pdftocairo", &["-svg", "drawing.pdf", "drawing.svg"], dir, document)?;
        let svg = text("drawing.svg");
        let size = |name: &str| {
            let (_, rest) = svg.split_once("<svg")?.1.split_once(&format!(" {name}=\""))?;
            rest.split('"').next()?.trim_end_matches("pt").parse::<f64>().ok()
        };
        match (size("width"), size("height")) {
            // Its points are the PDF's, of which an inch has 72.
            (Some(w), Some(h)) if drawn => {
                let (width, height) = (w * 96.0 / 72.0, h * 96.0 / 72.0);
                let mut parts = parts(&text("drawing.synctex"), width, height);
                let begun = begun(source);
                for p in &mut parts {
                    p.line = begun.get(p.line as usize - 1).copied().unwrap_or(p.line);
                }
                Ok(api::Picture { svg, width, height, parts })
            }
            _ => Err(Failure::Unable("pdftocairo made no picture of the page that LaTeX typeset.".to_string())),
        }
    }

    /// Runs a program in a directory of its own. Says whether it found
    /// nothing wrong.
    fn run(&self, program: &str, args: &[&str], dir: &Path, document: &Document) -> Result<bool, Failure> {
        let work = || self.work(program, args, dir, document);
        // The toolchain is reqman's own, and runs nothing of the document.
        if program == "python3" {
            return work();
        }
        let held = match self.unheld {
            true => Err("reqman takes this system for one that does not".to_string()),
            false => confine::within(&self.reach(dir, document), work),
        };
        match held {
            Ok(done) => done,
            Err(why) if self.strict => Err(Failure::Unable(format!(
                "A shared editor draws only where the system holds LaTeX to the files of the specification: {why}."
            ))),
            Err(_) if document.trusted => work(),
            // Nobody has to answer for what does not run.
            Err(_) if programs::find(program).is_none() => Err(Failure::Unable(missing(program))),
            Err(why) => Err(Failure::Asks(why)),
        }
    }

    /// The directory of the packages that reqman carries.
    pub fn own(&self) -> PathBuf {
        self.bench.as_ref().map(|b| b.path().join(OWN)).unwrap_or_default()
    }

    /// The bitmaps of fonts that LaTeX has made on the way, which it would
    /// keep in the user's home otherwise.
    fn fonts(&self) -> PathBuf {
        self.bench.as_ref().map(|b| b.path().join("fonts")).unwrap_or_default()
    }

    /// What a program that draws opens: itself and LaTeX, the files of the
    /// document, and what was made for its drawings. It writes beside the
    /// drawing alone.
    fn reach(&self, dir: &Path, document: &Document) -> Reach {
        let fonts = self.fonts();
        let _ = std::fs::create_dir(&fonts);
        let dirs = std::iter::once(&document.directory).chain(&document.packages).cloned().collect();
        let mut read = visible(&document.root, dirs);
        read.extend(self.bench.iter().map(|b| b.path().to_path_buf()));
        // Those that the user of this machine has LaTeX look in.
        let more = std::env::var_os("TEXINPUTS").unwrap_or_default();
        read.extend(std::env::split_paths(&more).filter(|p| p.is_absolute()));
        Reach {
            programs: SYSTEM
                .iter()
                .map(PathBuf::from)
                .chain(installation())
                .chain(programs::installed().to_vec())
                .collect(),
            read,
            write: vec![dir.to_path_buf(), fonts, PathBuf::from("/dev/null")],
        }
    }

    fn work(&self, program: &str, args: &[&str], dir: &Path, document: &Document) -> Result<bool, Failure> {
        let mut child = programs::command(program)
            .args(args)
            .current_dir(dir)
            .env("TEXINPUTS", inputs(document, self.bench.as_ref().ok().map(|b| b.path().join(OWN))))
            .envs([("VARTEXFONTS", self.fonts().as_path()), ("TMPDIR", dir)])
            .env("MT_FEATURES", "varfonts")
            // Whole messages, which are cut at 79 characters otherwise.
            .envs([("max_print_line", "10000"), ("error_line", "254"), ("half_error_line", "238")])
            // Whoever opens a specification has not read its macros. They
            // write in this directory alone, and read no file by an absolute
            // path or above the directories that `inputs` lists. TeX Live
            // 2026 gave up the setting for what they read: with that one,
            // the system alone holds them to it (`confine`).
            .envs([("openin_any", "p"), ("openout_any", "p")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(dir.join(SAID)).map_or_else(|_| Stdio::null(), Stdio::from))
            .spawn()
            .map_err(|e| {
                Failure::Unable(match e.kind() {
                    ErrorKind::NotFound => missing(program),
                    _ => format!("{program} does not run: {e}."),
                })
            })?;
        let begun = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return Ok(status.success()),
                Ok(None) if begun.elapsed() < LIMIT && !self.stopping.load(Ordering::Relaxed) => {
                    std::thread::sleep(Duration::from_millis(3));
                }
                ended => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(match ended {
                        Ok(_) if program == "pdflatex" => {
                            Failure::Stopped(format!("LaTeX was not done after {} seconds", LIMIT.as_secs()), None)
                        }
                        Ok(_) => Failure::Unable(format!("{program} was not done after {} seconds.", LIMIT.as_secs())),
                        Err(e) => Failure::Unable(format!("{program}: {e}.")),
                    });
                }
            }
        }
    }
}

/// What a machine lacks that does not have a program.
fn missing(program: &str) -> String {
    match program {
        "pdftocairo" => "Drawings need pdftocairo, of Poppler, which is not on this machine.".to_string(),
        "python3" => "The domain overview needs python3, which is not on this machine.".to_string(),
        _ => format!("Drawings need LaTeX: {program} is not on this machine."),
    }
}

/// Holds one of the places at work until it goes.
struct Turn<'a>(&'a Drawings);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        *held(&self.0.free) += 1;
        self.0.freed.notify_one();
    }
}

/// LaTeX asks nothing, runs no other program, and names a line by its file.
const ARGUMENTS: [&str; 3] = ["-interaction=nonstopmode", "-file-line-error", "-no-shell-escape"];

/// Where a system keeps its programs, with their libraries, their settings and
/// their fonts. `/etc` as a whole holds more than that.
const SYSTEM: &[&str] = &[
    "/usr",
    "/bin",
    "/sbin",
    "/lib",
    "/lib32",
    "/lib64",
    "/opt",
    "/nix/store",
    "/gnu/store",
    "/run/current-system",
    "/etc/alternatives",
    "/etc/fonts",
    "/etc/ld.so.cache",
    "/etc/ld.so.conf",
    "/etc/ld.so.conf.d",
    "/etc/libpaper.d",
    "/etc/localtime",
    "/etc/papersize",
    "/etc/texmf",
    "/var/cache/fontconfig",
    "/var/lib/texmf",
];

/// The program that finds LaTeX's files. It looks in the directory that it runs
/// in, too, and somebody may have started reqman in a project of a stranger's,
/// where a file can be a link to another machine.
fn kpsewhich() -> Command {
    let mut c = programs::command("kpsewhich");
    c.current_dir(std::env::temp_dir()).stdin(Stdio::null()).stderr(Stdio::null());
    c
}

/// Where else this machine has LaTeX: the trees of its files, the settings
/// that name them, and its programs.
fn installation() -> Vec<PathBuf> {
    static FOUND: OnceLock<Vec<PathBuf>> = OnceLock::new();
    if let Some(found) = FOUND.get() {
        return found.clone();
    }
    let ask = |args: &[&str]| kpsewhich().args(args).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    // A machine without LaTeX may have it later.
    let Ok(trees) = ask(&["-expand-braces=$TEXMF"]) else { return Vec::new() };
    let mut out: Vec<PathBuf> =
        std::env::split_paths(trees.trim()).map(|p| p.to_string_lossy().trim_start_matches('!').into()).collect();
    out.extend(ask(&["-all", "texmf.cnf"]).unwrap_or_default().lines().map(PathBuf::from));
    let program = programs::find("pdflatex").and_then(|p| dunce::canonicalize(p).ok());
    out.extend(program.and_then(|p| Some(p.parent()?.to_path_buf())));
    // A tree around the user's whole home is none of LaTeX's.
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    out.retain(|p| p.is_absolute() && !home.starts_with(p));
    FOUND.get_or_init(|| out).clone()
}

/// What these directories of the project at `root` show, down to the last file,
/// and what the links in them lead to. A link may be a stranger's, and lead to
/// a file of the user's, which a drawing would then show: one that leads out of
/// the project, or to what is hidden in it, counts as missing.
fn visible(root: &Path, mut dirs: Vec<PathBuf>) -> Vec<PathBuf> {
    let (mut out, mut known) = (Vec::new(), HashSet::new());
    while let Some(dir) = dirs.pop() {
        if !known.insert(dir.clone()) {
            continue;
        }
        let mut links = Vec::new();
        out.extend(shown(&dir, &mut links));
        for link in links {
            let name = link.strip_prefix(root).unwrap_or(&link).to_string_lossy();
            let Ok(at) = reqman_git::within(root, &name) else { continue };
            if at.strip_prefix(root).is_ok_and(|name| name.iter().any(hidden)) {
                continue;
            }
            if at.is_dir() { dirs.push(at) } else { out.push(at) }
        }
    }
    out
}

/// What a directory holds, down to the last file, with the links in it apart.
/// One that hides nothing counts as a whole.
fn shown(dir: &Path, links: &mut Vec<PathBuf>) -> Vec<PathBuf> {
    let (mut out, mut whole) = (Vec::new(), true);
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, kind) = (entry.path(), entry.file_type());
        if hidden(&entry.file_name()) {
            whole = false;
        } else if kind.as_ref().is_ok_and(|k| k.is_dir()) {
            let below = shown(&path, links);
            whole &= below == [path];
            out.extend(below);
        } else if kind.is_ok_and(|k| k.is_file()) {
            out.push(path);
        } else {
            links.push(path);
        }
    }
    if whole { vec![dir.to_path_buf()] } else { out }
}

/// Whether a file or a directory of this name, such as `.git` or `.env`, is
/// none of a document's. Neither is what build tools fill.
fn hidden(name: &OsStr) -> bool {
    let name = name.to_string_lossy();
    name.starts_with('.') || name == "target" || name == "node_modules"
}

/// Where LaTeX looks for its files: beside the main file first, as it does
/// when it builds the document, then in its own installation, and for what
/// neither holds in the project's directories of packages, and last in
/// reqman's own (`own`).
fn inputs(document: &Document, own: Option<PathBuf>) -> OsString {
    let between = if cfg!(windows) { ";" } else { ":" };
    let mut out = document.directory.clone().into_os_string();
    out.push(between);
    out.push(std::env::var_os("TEXINPUTS").unwrap_or_default());
    for dir in document.packages.iter().chain(&own) {
        out.push(between);
        out.push(dir);
    }
    out
}

/// The files that LaTeX noted as read in a directory, and when each changed.
fn read(dir: &Path) -> Vec<(PathBuf, Option<SystemTime>)> {
    let noted = std::fs::read_to_string(dir.join("preamble.fls")).unwrap_or_default();
    let mut paths: Vec<PathBuf> = noted.lines().filter_map(|l| l.strip_prefix("INPUT ")).map(|p| dir.join(p)).collect();
    paths.sort();
    paths.dedup();
    paths.retain(|p| !p.starts_with(dir));
    paths.into_iter().map(|p| (p.clone(), changed(&p))).collect()
}

/// What stands in for the fonts that this machine has as bitmaps only.
struct Fonts {
    /// Follows the preamble.
    switch: String,
    /// Whether the other fonts have no guillemets.
    bare: bool,
}

/// Text in LaTeX's own fonts with accents comes as bitmaps unless the machine
/// has their outlines, and a browser drops thin strokes of a small bitmap.
/// Other fonts with the same letters then take their place.
fn fonts() -> &'static Fonts {
    static FONTS: OnceLock<Fonts> = OnceLock::new();
    static NONE: Fonts = Fonts { switch: String::new(), bare: false };
    let find = |file: &str| kpsewhich().arg(file).output().map(|o| o.status);
    // A machine without LaTeX may have it later.
    if FONTS.get().is_none() && find("article.cls").is_err() {
        return &NONE;
    }
    FONTS.get_or_init(|| {
        let has = |file: &str| find(file).is_ok_and(|s| s.success());
        let own = Fonts { switch: String::new(), bare: false };
        let (family, bare) = match () {
            () if has("sfrm1000.pfb") => return own,
            () if has("t1lmr.fd") => (["lmr", "lmss", "lmtt"], false),
            () if has("t1aer.fd") => (["aer", "aess", "aett"], true),
            () => return own,
        };
        let mut switch = String::from(SAME);
        for (default, (from, to)) in ["rm", "sf", "tt"].iter().zip(["cmr", "cmss", "cmtt"].iter().zip(family)) {
            let one = format!("\\reqman@same\\{default}default{{{from}}}{{\\def\\{default}default{{{to}}}}}%\n");
            switch.push_str(&one);
        }
        switch.push_str(if bare { GUILLEMETS } else { "" });
        switch.push_str("}\\makeatother\n");
        Fonts { switch, bare }
    })
}

/// Opens what is said if the document writes in those fonts.
const SAME: &str = "\\makeatletter
\\def\\reqman@same#1#2#3{\\edef\\reqman@a{#1}\\def\\reqman@b{#2}\\ifx\\reqman@a\\reqman@b#3\\fi}%
\\reqman@same\\encodingdefault{T1}{%
";

/// Takes the guillemets from the fonts that have them.
const GUILLEMETS: &str = "\\def\\reqman@own#1{{\\fontfamily{\\ifx\\f@family\\sfdefault cmss\\else
  \\ifx\\f@family\\ttdefault cmtt\\else cmr\\fi\\fi}\\selectfont\\symbol{#1}}}%
\\DeclareTextCommand{\\guillemotleft}{T1}{\\reqman@own{19}}%
\\DeclareTextCommand{\\guillemotright}{T1}{\\reqman@own{20}}%
\\DeclareTextCommand{\\guillemetleft}{T1}{\\reqman@own{19}}%
\\DeclareTextCommand{\\guillemetright}{T1}{\\reqman@own{20}}%
\\DeclareTextCommand{\\guilsinglleft}{T1}{\\reqman@own{14}}%
\\DeclareTextCommand{\\guilsinglright}{T1}{\\reqman@own{15}}%
";

/// A drawing with the guillemets of `<<word>>` named, which LaTeX otherwise
/// makes of the signs by itself, in the font at hand.
fn named(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("<<") {
        let word = &rest[at + 2..];
        let end = word.find(|c: char| !c.is_alphanumeric() && c != ' ' && c != '-').unwrap_or(word.len());
        let quoted = word[end..].starts_with(">>")
            && word.starts_with(char::is_alphabetic)
            && word[..end].ends_with(char::is_alphanumeric);
        out.push_str(&rest[..at]);
        if quoted {
            out.push_str(&format!("{{\\guillemotleft}}{}{{\\guillemotright}}", &word[..end]));
            rest = &word[end + 2..];
        } else {
            out.push_str("<<");
            rest = word;
        }
    }
    out.push_str(rest);
    out
}

/// A drawing taken out of the float that holds it.
#[derive(Debug, PartialEq, Eq)]
struct Body {
    /// Its LaTeX. Each line is in the place that it has in the source.
    text: String,
    /// The kind of float that its captions count for.
    kind: &'static str,
    /// Whether it is one box, as wide as what it shows. Otherwise it takes
    /// the width of the document's text.
    single: bool,
}

/// Environments and macros that make one box of what they hold. A macro comes
/// with the number of its arguments in braces.
const BOXES: &[&str] = &["adjustbox", "minipage", "tabular", "turn", "lrbox"];
const BOXING: &[(&str, usize)] = &[
    ("includegraphics", 1),
    ("resizebox", 3),
    ("scalebox", 2),
    ("rotatebox", 2),
    ("reflectbox", 1),
    ("adjustbox", 2),
    ("fbox", 1),
    ("framebox", 1),
    ("makebox", 1),
    ("mbox", 1),
    ("centerline", 1),
    (OVERVIEW, 0),
];

/// Macros that show nothing themselves, with the number of their arguments.
const SILENT: &[(&str, usize)] = &[
    ("centering", 0),
    ("raggedright", 0),
    ("tiny", 0),
    ("scriptsize", 0),
    ("footnotesize", 0),
    ("small", 0),
    ("normalsize", 0),
    ("large", 0),
    ("sffamily", 0),
    ("rmfamily", 0),
    ("ttfamily", 0),
    ("par", 0),
    ("noindent", 0),
    ("hfill", 0),
    ("smallskip", 0),
    ("medskip", 0),
    ("bigskip", 0),
    ("vspace", 1),
    ("setlength", 2),
    ("captionsetup", 1),
];

/// Takes a drawing out of its float, and leaves out the captions and the
/// labels that are the float's own.
fn unframed(source: &str) -> Body {
    let whole = || Body { text: source.to_string(), kind: "figure", single: true };
    let Some((env, inside)) = latex::macro_at(source, 0)
        .filter(|(name, _)| *name == "begin")
        .and_then(|(_, after)| latex::arg(source, after))
        .filter(|(env, _)| FLOATS.contains(env))
    else {
        return whole();
    };
    let Some((_, end, _)) = latex::environment(source, 0, env) else { return whole() };
    let content = latex::opt_arg(source, inside).map_or(inside, |(_, e)| e);
    let mut out: Vec<Range<usize>> = Vec::from([0..content, end..source.len()]);
    let single = one_box(source, content..end, &mut out);
    out.sort_by_key(|r| r.start);
    let kind = if env.starts_with("table") { "table" } else { "figure" };
    Body { text: without(source, &out), kind, single }
}

/// Whether a passage of a float shows one box. Notes in `out` what of it is no
/// part of the drawing: what is the float's own, and what only places the box.
/// Where that moves a wide drawing out of the text, the page would cut it.
fn one_box(source: &str, passage: Range<usize>, out: &mut Vec<Range<usize>>) -> bool {
    let (mut boxes, mut others) = (0, 0);
    let mut places: Vec<Range<usize>> = Vec::new();
    // How a box that places what it holds opens, and how it closes.
    let mut around: Option<(Range<usize>, Range<usize>)> = None;
    let bytes = source.as_bytes();
    let (mut i, end) = (passage.start, passage.end);
    while i < end {
        let c = bytes[i];
        let Some((name, after)) = latex::macro_at(source, i) else {
            // A `%` is what the comment at the end of a line left.
            others += usize::from(!c.is_ascii_whitespace() && c != b'%');
            i = if c == b'{' { latex::matching_brace(source, i).map_or(end, |e| e + 1) } else { i + 1 };
            continue;
        };
        let find = |table: &[(&str, usize)]| table.iter().find(|(m, _)| *m == name).map(|(_, n)| *n);
        i = match name {
            "caption" | "label" => {
                let close = after_arguments(source, after, 1);
                out.push(i..close);
                close
            }
            "captionof" => {
                let close = after_arguments(source, after, 2);
                out.push(i..close);
                close
            }
            "hspace" => {
                let close = after_arguments(source, after, 1);
                places.push(i..close);
                close
            }
            "begin" => match latex::arg(source, after).map(|(env, e)| (env, e, latex::environment(source, i, env))) {
                // What is centred is the drawing all the same.
                Some(("center", open, Some((_, inner, close)))) => {
                    out.extend([i..open, inner..close]);
                    open
                }
                Some((env, open, Some((_, _, close)))) => {
                    let one = BOXES.contains(&env) || LOSS_ENVS.contains(&env);
                    *(if one { &mut boxes } else { &mut others }) += 1;
                    places.extend(centring(source, open).filter(|_| env == "adjustbox"));
                    close
                }
                _ => {
                    others += 1;
                    after
                }
            },
            // The end of what was centred.
            "end" => latex::arg(source, after).map_or(after, |(_, e)| e),
            _ => match (find(SILENT), find(BOXING)) {
                (Some(n), _) => after_arguments(source, after, n),
                (None, Some(n)) => {
                    boxes += 1;
                    let (held, close) = arguments_at(source, after, n);
                    match (name, held.as_slice()) {
                        ("makebox" | "centerline", [held]) => {
                            around = Some((i..close - 1 - held.len(), close - 1..close));
                        }
                        ("adjustbox", _) => places.extend(centring(source, after)),
                        _ => {}
                    }
                    close
                }
                (None, None) => {
                    others += 1;
                    after
                }
            },
        };
    }
    let one = boxes == 1 && others == 0;
    if one {
        out.append(&mut places);
    }
    if let Some((opens, closes)) = around.filter(|_| one) {
        let mut inner = Vec::from([opens.clone(), closes.clone()]);
        if one_box(source, opens.end..closes.start, &mut inner) {
            out.append(&mut inner);
        }
    }
    one
}

/// The option of an `adjustbox` that centres what the others made of it in the
/// text. The options stand at `i`.
fn centring(source: &str, i: usize) -> Option<Range<usize>> {
    let (options, end) = latex::arg(source, i)?;
    let last = options.rfind(',').unwrap_or(0);
    let name = options[last..].trim_start_matches(',').split('=').next().unwrap_or_default();
    (name.trim() == "center").then_some(end - 1 - options.len() + last..end - 1)
}

/// A text without some of its passages, each line of it in its place.
fn without(text: &str, passages: &[Range<usize>]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for r in passages {
        out.push_str(&text[at..r.start.max(at)]);
        out.extend(text[r.clone()].chars().filter(|&c| c == '\n'));
        at = r.end.max(at);
    }
    out.push_str(&text[at..]);
    // An empty line would end a paragraph that was none before.
    let lines = out.split('\n').zip(text.split('\n'));
    let lines = lines.map(|(now, was)| if now.trim().is_empty() && !was.trim().is_empty() { "%" } else { now });
    lines.collect::<Vec<_>>().join("\n")
}

/// The document of one page that is as large as the drawing.
fn page(body: &Body, names: Option<&(String, String)>) -> String {
    let names =
        names.map(|(id, title)| format!("\\def\\reqid{{{id}}}\\def\\reqdesc{{{title}}}%\n")).unwrap_or_default();
    let set = if body.single {
        format!("\\hbox{{\\ignorespaces\\input{{{SOURCE}}}\\unskip}}")
    } else {
        format!("\\vbox{{\\hsize=\\textwidth\\csname @parboxrestore\\endcsname\\input{{{SOURCE}}}\\par}}")
    };
    let kind = body.kind;
    format!(
        "\\begin{{document}}%
{names}\\typeout{{{REACHED}}}%
\\makeatletter\\def\\@captype{{{kind}}}\\makeatother
\\setbox0={set}%
\\hoffset=0pt\\voffset=0pt\\pdfhorigin={MARGIN}\\pdfvorigin={MARGIN}%
\\pdfpagewidth=\\dimexpr\\wd0+{MARGIN}+{MARGIN}\\relax
\\pdfpageheight=\\dimexpr\\ht0+\\dp0+{MARGIN}+{MARGIN}\\relax
\\ifdefined\\RawShipout\\RawShipout\\box0 \\else\\shipout\\box0 \\fi
\\end{{document}}
"
    )
}

/// The file, the line and the message of `FILE:LINE: MESSAGE`.
fn position(line: &str) -> Option<(&str, u32, &str)> {
    line.match_indices(':').find_map(|(i, _)| {
        let (number, message) = line[i + 1..].split_once(": ")?;
        Some((&line[..i], number.parse().ok()?, message.trim())).filter(|(file, ..)| !file.trim().is_empty())
    })
}

/// Which file LaTeX ended at, from what it said there: `PROGRAM: FILE: WHY`. It
/// had found the file, and the system did not let it open it.
fn refused(said: &str, root: &Path) -> Option<String> {
    let (named, _) = said.lines().rev().find(|l| !l.trim().is_empty())?.rsplit_once(": ")?;
    let file = Path::new(named.split_once(": ").map_or(named, |(_, file)| file));
    let name = file.strip_prefix(root).unwrap_or(file).display();
    file.symlink_metadata().ok()?;
    Some(format!(
        "LaTeX may not open `{name}`. The file, or what it links to, lies outside of the project, or is hidden there"
    ))
}

/// The end of a log that says nothing of an error.
fn last(log: &str) -> String {
    let last = log.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.trim()).unwrap_or_default();
    format!("LaTeX stopped: {last}")
}

/// What stopped LaTeX, from its log, and the line of the source.
fn trouble(log: &str, source: &str) -> Option<(String, Option<u32>)> {
    let lines: Vec<&str> = log.lines().collect();
    let found = lines.iter().enumerate().find_map(|(i, l)| match position(l) {
        Some((file, line, message)) if [".tex", ".sty", ".cls", ".fd", ".def"].iter().any(|e| file.ends_with(e)) => {
            Some((i, file.ends_with(SOURCE).then_some(line), message))
        }
        _ => l.strip_prefix("! ").map(|message| (i, None, message.trim())),
    });
    let (at, line, message) = found?;
    let message = message.trim_end_matches('.').replace("\\\\", "\\");
    // LaTeX shows how far it had read: up to what it does not know.
    let context = || lines[at + 1..].iter().find(|l| !l.trim().is_empty()).map(|l| l.trim_end()).unwrap_or_default();
    if message == "Undefined control sequence" {
        let name = context().rfind('\\').map(|p| context()[p..].trim().to_string()).unwrap_or_default();
        return Some((format!("LaTeX does not know `{name}`"), line));
    }
    // An argument that does not end goes on as far as LaTeX reads. It starts
    // with what LaTeX shows of it.
    let runaway = at.checked_sub(2).filter(|&i| lines[i].starts_with("Runaway ")).map(|i| lines[i + 1]);
    if let Some(text) = runaway {
        let first: String = text.trim_start_matches('{').chars().take_while(|c| !c.is_whitespace()).take(40).collect();
        let place = (!first.is_empty()).then(|| source.find(&first)).flatten();
        let line = place.map(|p| latex::line_at(source, p, 1)).or(line);
        return Some((format!("An argument has no closing brace. {message}"), line));
    }
    Some((sentence(&message), line))
}

/// For each line, itself, or the line of the `\\begin` that its `\\end` closes.
/// What an environment draws at its end, such as the answer to a call, was
/// said where it began.
fn begun(source: &str) -> Vec<u32> {
    let mut open: Vec<(&str, u32)> = Vec::new();
    let mut out = Vec::new();
    for (line, text) in (1..).zip(source.split('\n')) {
        let mut says = line;
        for (at, _) in text.match_indices('\\') {
            let Some((name, after)) = latex::macro_at(text, at) else { continue };
            let Some((env, _)) = latex::arg(text, after).filter(|_| name == "begin" || name == "end") else { continue };
            if name == "begin" {
                open.push((env, line));
            } else if let Some(i) = open.iter().rposition(|(e, _)| *e == env) {
                if text[..at].trim().is_empty() {
                    says = open[i].1;
                }
                open.truncate(i);
            }
        }
        out.push(says);
    }
    out
}

/// A box that SyncTeX noted, still open.
struct Open {
    x: f64,
    /// The baseline.
    y: f64,
    width: f64,
    /// Above the baseline, and with what is below it.
    above: f64,
    height: f64,
    line: Option<u32>,
    /// Whether it holds another box of the drawing with a size.
    outer: bool,
    scale: Scale,
}

/// Where the picture shows what SyncTeX noted at a place: the place, times the
/// first, and moved by the others.
type Scale = (f64, f64, f64);

/// The texts of a picture, and the line that each comes from, as SyncTeX
/// noted them: the boxes that hold no other.
fn parts(synctex: &str, width: f64, height: f64) -> Vec<api::Part> {
    let source = synctex
        .lines()
        .filter_map(|l| l.strip_prefix("Input:")?.split_once(':'))
        .find(|(_, path)| path.ends_with(SOURCE))
        .map(|(tag, _)| tag);
    let mut open: Vec<Open> = Vec::new();
    let mut out: Vec<api::Part> = Vec::new();
    for record in synctex.lines().skip_while(|l| !l.starts_with("Content:")) {
        if record == ")" || record == "]" {
            let Some(b) = open.pop() else { break };
            if b.width <= 0.0 || b.height <= 0.0 {
                continue;
            }
            let Some(line) = b.line else { continue };
            for o in &mut open {
                o.outer = true;
            }
            if b.outer {
                continue;
            }
            let (f, right, down) = b.scale;
            let part = api::Part {
                line,
                x: b.x * f + right,
                y: (b.y - b.above) * f + down,
                width: b.width * f,
                height: b.height * f,
            };
            let inside = part.x > -1.0
                && part.y > -1.0
                && part.x + part.width < width + 1.0
                && part.y + part.height < height + 1.0;
            // A picture without texts is no text.
            if inside && (part.width < 0.9 * width || part.height < 0.9 * height) {
                out.push(part);
            }
            continue;
        }
        let Some(rest) = record.strip_prefix(['(', '[']) else { continue };
        let mut fields = rest.split([',', ':']);
        let tag = fields.next();
        let mut number = || fields.next().and_then(|f| f.parse::<f64>().ok());
        let (Some(line), Some(x), Some(y), Some(w), Some(h), Some(d)) =
            (number(), number(), number(), number(), number(), number())
        else {
            break;
        };
        // TeX's points are smaller than those of the PDF, and counted in
        // 65536ths.
        let [x, y, w, h, d] = [x, y, w, h, d].map(|n| n / 65536.0 * 96.0 / 72.27);
        let mut scale = open.last().map_or((1.0, 0.0, 0.0), |o| o.scale);
        // SyncTeX does not know that a box is scaled: it stands, as large as
        // it was, in one of its new size.
        if let Some(around) = open.iter().rev().find(|o| o.width > 0.0 && o.height > 0.0)
            && w > 0.0
            && h + d > 0.0
            && (around.x - x).abs() + (around.y - y).abs() < 0.01
        {
            let (across, down) = (around.width / w, around.height / (h + d));
            if (across - down).abs() < 0.002 * across && (across - 1.0).abs() > 0.002 {
                // About its own corner, and then as what holds it.
                let (f, right, down) = scale;
                let still = f * (1.0 - across);
                scale = (f * across, right + x * still, down + y * still);
            }
        }
        let line = (tag == source).then_some(line as u32).filter(|_| source.is_some());
        open.push(Open { x, y, width: w, above: h, height: h + d, line, outer: false, scale });
    }
    together(out)
}

/// The lines of one text as one part.
fn together(parts: Vec<api::Part>) -> Vec<api::Part> {
    let mut out: Vec<api::Part> = Vec::new();
    for p in parts {
        let near = |o: &api::Part| {
            let gap = (p.y - (o.y + o.height)).max(o.y - (p.y + p.height));
            let across = (p.x + p.width).min(o.x + o.width) - p.x.max(o.x);
            o.line == p.line && across > 0.0 && gap < 0.6 * p.height.min(o.height)
        };
        match out.iter_mut().rev().find(|o| near(o)) {
            Some(o) => {
                let (right, bottom) = ((o.x + o.width).max(p.x + p.width), (o.y + o.height).max(p.y + p.height));
                o.x = o.x.min(p.x);
                o.y = o.y.min(p.y);
                o.width = right - o.x;
                o.height = bottom - o.y;
            }
            None => out.push(p),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_leaves_its_float_with_its_lines_in_place() {
        let body = unframed(
            "\\begin{figure}[H]\n\\centering\n\\begin{adjustbox}{max width=\\textwidth}\n\\begin{tikzpicture}\n  \
             \\node {a};\n\\end{tikzpicture}\\end{adjustbox}\n\\caption[Short]{A \\emph{long}\ncaption.}\\label{fig:a}\n\
             \\end{figure}",
        );
        assert_eq!(
            body.text,
            "%\n\\centering\n\\begin{adjustbox}{max width=\\textwidth}\n\\begin{tikzpicture}\n  \\node \
             {a};\n\\end{tikzpicture}\\end{adjustbox}\n%\n%\n%"
        );
        assert!(body.single);
        assert_eq!(body.kind, "figure");
    }

    #[test]
    fn what_is_one_box_is_as_wide_as_what_it_shows() {
        let picture = "\\begin{tikzpicture}\\node {\\caption};\\end{tikzpicture}";
        let single = |s: &str| unframed(s).single;
        assert!(single(picture));
        assert_eq!(unframed(picture).text, picture);
        assert!(single(&format!("\\begin{{figure}}\\small {picture}\\end{{figure}}")));
        assert!(single(&format!("\\begin{{figure}}\\begin{{center}}%\n{picture}\n\\end{{center}}\\end{{figure}}")));
        assert!(single(&format!("\\begin{{figure}}\\resizebox{{\\textwidth}}{{!}}{{{picture}}}\\end{{figure}}")));
        assert!(single("\\begin{figure}[tb]\\includegraphics[width=3cm]{a}\\end{figure}"));
        assert!(!single(&format!("\\begin{{figure}}{picture}{picture}\\end{{figure}}")));
        assert!(!single(&format!("\\begin{{figure}}Words.{picture}\\end{{figure}}")));
        let two = unframed(&format!(
            "\\begin{{table*}}\\begin{{subfigure}}{{3cm}}{picture}\\caption{{One}}\\end{{subfigure}}\\end{{table*}}"
        ));
        assert!(!two.single && two.text.contains("\\caption{One}"), "{two:?}");
        assert_eq!(two.kind, "table");
    }

    #[test]
    fn a_wide_drawing_leaves_what_only_places_it() {
        let held = |s: &str| {
            let body = unframed(&format!("\\begin{{figure}}\\centering\n{s}\n\\caption{{One}}\\end{{figure}}"));
            assert!(body.single, "{body:?}");
            body.text.trim_start_matches("\\centering\n").trim_end_matches(['\n', '%']).to_string()
        };
        let wide = "\\includegraphics[width=20cm]{a}";
        for placed in
            ["\\makebox[\\textwidth][c]{X}", "\\centerline{X}", "\\hspace*{-2cm}X", "\\makebox[0pt]{\\hspace{1cm}X}"]
        {
            assert_eq!(held(&placed.replace('X', wide)), wide);
        }
        assert_eq!(held("\\makebox[\\textwidth]{%\n\\reqoverviewdiagram}"), "%\n\\reqoverviewdiagram");
        assert_eq!(held("\\adjustbox{width=20cm, center}{a}"), "\\adjustbox{width=20cm}{a}");
        assert_eq!(
            held("\\begin{adjustbox}{center=9cm}\na\n\\end{adjustbox}"),
            "\\begin{adjustbox}{}\na\n\\end{adjustbox}"
        );
        // These stand as they are: their place is part of what they show.
        for kept in
            ["\\makebox[9cm][s]{\\fbox{a}\\hfill\\fbox{b}}", "\\adjustbox{center,frame}{a}", "\\fbox{\\hspace{1cm}a}"]
        {
            assert_eq!(held(kept), kept);
        }
        let two = unframed("\\begin{figure}\\fbox{a}\\hspace{1cm}\\fbox{b}\\end{figure}");
        assert_eq!((two.text.as_str(), two.single), ("\\fbox{a}\\hspace{1cm}\\fbox{b}", false));
    }

    #[test]
    fn guillemets_are_named_where_signs_stand_for_them() {
        assert_eq!(
            named("\\node {<<actor>> User}; \\draw[<<->>] <<flow-1 a>> (a << b);"),
            "\\node {{\\guillemotleft}actor{\\guillemotright} User}; \\draw[<<->>] \
             {\\guillemotleft}flow-1 a{\\guillemotright} (a << b);"
        );
        assert_eq!(named("a <<b"), "a <<b");
    }

    fn stopped(log: &str) -> (String, Option<u32>) {
        trouble(log, "\\begin{call}{a}{b}\n  {end \\x\n\\end{call}").unwrap_or_else(|| (last(log), None))
    }

    #[test]
    fn the_message_names_the_line_and_what_is_wrong() {
        assert_eq!(
            stopped(
                "(./source.tex\n./source.tex:6: Undefined control sequence.\n<argument> \\gett \n   \\_miss\nl.6 x\n"
            ),
            ("LaTeX does not know `\\gett`".to_string(), Some(6))
        );
        assert_eq!(
            stopped("./source.tex:2: Package pgf Error: No shape named `Nobody' is known.\n\nSee the manual.\n"),
            ("Package pgf Error: No shape named `Nobody' is known".to_string(), Some(2))
        );
        assert_eq!(
            stopped(
                "Runaway argument?\n{end \\x \\end {call} \\ETC.\n./drawing.tex:3: File ended while scanning use of \\\\call.\n"
            ),
            ("An argument has no closing brace. File ended while scanning use of \\call".to_string(), Some(2))
        );
        assert_eq!(
            stopped("./drawing.tex:3: Extra }, or forgotten \\endgroup.\n"),
            ("Extra }, or forgotten \\endgroup".to_string(), None)
        );
        assert_eq!(stopped("! Emergency stop.\n"), ("Emergency stop".to_string(), None));
        assert_eq!(stopped("Nothing: to see\n\n"), ("LaTeX stopped: Nothing: to see".to_string(), None));
    }

    #[test]
    fn texts_are_found_where_the_picture_shows_them() {
        // One point of TeX, in its units, and in those of a browser.
        let pt = |n: f64| (n * 65536.0) as i64;
        let px = |n: f64| n * 96.0 / 72.27;
        let record = |line: u32, x: f64, y: f64, w: f64, h: f64, d: f64| {
            format!("(7,{line}:{},{}:{},{},{}\n", pt(x), pt(y), pt(w), pt(h), pt(d))
        };
        // A picture of 200 by 100 points, scaled to half its size, with a
        // text of two lines and one of one line.
        let synctex = [
            "SyncTeX Version:1\nInput:1:/tmp/./drawing.tex\nInput:7:/tmp/./source.tex\nContent:\n{1\n".to_string(),
            record(9, 2.0, 52.0, 100.0, 50.0, 0.0),
            record(9, 2.0, 52.0, 0.0, 50.0, 0.0),
            record(9, 2.0, 52.0, 200.0, 100.0, 0.0),
            "g7,9:2,2\n".to_string(),
            record(3, 22.0, 12.0, 40.0, 8.0, 2.0) + ")\n",
            record(3, 22.0, 24.0, 30.0, 8.0, 2.0) + ")\n",
            record(4, 102.0, 52.0, 10.0, 7.0, 0.0) + ")\n",
            ")\n)\n)\n}1\n".to_string(),
        ]
        .concat();
        let parts = parts(&synctex, px(104.0), px(54.0));
        let found: Vec<(u32, [i64; 4])> = parts
            .iter()
            .map(|p| (p.line, [p.x, p.y, p.width, p.height].map(|n| (n / px(1.0) * 10.0).round() as i64)))
            .collect();
        // Half of 20 from the left edge at 2, and half of 48 above the foot.
        assert_eq!(found, [(3, [120, 280, 200, 110]), (4, [520, 485, 50, 35])]);
    }

    #[test]
    fn what_an_end_draws_was_said_at_its_beginning() {
        let source = "\\begin{call}{a}{x()}{b}{y}\n\\postlevel\n  \\begin{call}{b}{z()}{c}{}\\end{call}\n\\end{call} \
                      \\node {k};\n\\node {l}; \\end{other}\n\\end{none}";
        assert_eq!(begun(source), [1, 2, 3, 1, 5, 6]);
    }

    #[test]
    fn a_second_scale_counts_with_the_first() {
        let pt = |n: f64| (n * 65536.0) as i64;
        let record = |x: f64, y: f64, w: f64, h: f64| format!("(7,1:{},{}:{},{},0\n", pt(x), pt(y), pt(w), pt(h));
        let synctex = [
            "Input:7:/tmp/./source.tex\nContent:\n".to_string(),
            // 50 for 100, and in it, at 20 from its left, 20 for 10.
            record(0.0, 50.0, 50.0, 50.0),
            record(0.0, 50.0, 100.0, 100.0),
            record(20.0, 50.0, 20.0, 20.0),
            record(20.0, 50.0, 10.0, 10.0),
            record(25.0, 50.0, 2.0, 2.0) + ")\n",
            ")\n)\n)\n)\n".to_string(),
        ]
        .concat();
        let px = 96.0 / 72.27;
        let parts = parts(&synctex, 100.0 * px, 100.0 * px);
        let near = |a: f64, b: f64| (a / px - b).abs() < 0.01;
        // 5 further right than 20, twice as far, and half of all that.
        assert!(near(parts[0].x, 15.0) && near(parts[0].width, 2.0), "{parts:?}");
        assert!(near(parts[0].y + parts[0].height, 50.0), "{parts:?}");
    }
}

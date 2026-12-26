//! The bench: where LaTeX works on a specification, and what it may open.
//!
//! LaTeX draws the diagrams (`drawing`), and builds the PDF (`builds`). Its
//! macros are a program of whoever wrote them, so every program that reads
//! them, or what they wrote, starts here and nowhere else: in a directory
//! outside the project, which goes when the editor ends. The system holds it
//! to the files of the specification (`confine`), or else the user of this
//! machine answers for these (`consent`).

// IMP-EDITOR.OWNSTY-01: satisfy FDS-ARCH.PROGRAMS-02 partial: step 4, the copies of reqman's LaTeX packages, after the specification's own
// IMP-EDITOR.DRAWNFILES-01: satisfy FDS-INTEROP.ELSEWHERE-01 partial: of step 3, the files that the system lets LaTeX read
// IMP-EDITOR.UNHELD-01: satisfy FDS-VIEW.CONSENT-01 partial: step 1, that nothing asks where the system holds LaTeX, or where the machine lacks it

use crate::confine::{self, Reach};
use reqman_git::programs;
use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// Holds what a program says beside its log, as LaTeX does when it ends at a
/// file that it may not open.
pub(crate) const SAID: &str = "said.txt";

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

/// Where LaTeX keeps the bitmaps of fonts that it makes on the way. They would
/// go into the user's home otherwise.
const FONTS: &str = "fonts";

/// How long a program that was asked to end may take over that.
const FAREWELL: Duration = Duration::from_secs(2);

/// The files of a specification, and whether somebody answers for its macros.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Project {
    /// Its directory, by its real path. A link in it that leads out is not
    /// followed.
    pub root: PathBuf,
    /// The main file's directory, which its inputs are relative to.
    pub directory: PathBuf,
    /// Other directories that hold packages of it.
    pub packages: Vec<PathBuf>,
    /// Files elsewhere in it that its sources name.
    pub others: Vec<PathBuf>,
    /// Whether the user of this machine answers for its macros, or reqman
    /// wrote them. No others run where the system does not hold them to the
    /// files.
    pub trusted: bool,
}

/// What a program reads, which settles what holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reads {
    /// A passage of the specification, as LaTeX does to draw it.
    Passage,
    /// The whole of it, as LaTeX does to build the document.
    Document,
    /// What LaTeX wrote of that, as the toolchain's post-processor does,
    /// which takes Python and Graphviz.
    Written,
    /// What reqman gives it, and nothing of the specification's macros.
    Given,
}

/// A program to run.
#[derive(Clone, Copy)]
pub struct Task<'a> {
    pub program: &'a str,
    pub args: &'a [&'a str],
    pub reads: Reads,
    /// The one directory where it writes.
    pub dir: &'a Path,
    /// Where it runs, if not there.
    pub at: Option<&'a Path>,
    /// Where LaTeX looks for its files before it looks among the project's.
    pub first: Option<&'a Path>,
    /// Takes what it prints.
    pub prints: Option<&'a Path>,
    /// How long it may take.
    pub limit: Duration,
    /// Looks after it on its way, and says whether it goes on. How often, the
    /// time says.
    pub watch: Option<(Duration, &'a (dyn Fn() -> bool + Sync))>,
}

impl<'a> Task<'a> {
    /// A program that works in `dir` alone, and that nobody looks after.
    pub fn new(program: &'a str, args: &'a [&'a str], reads: Reads, dir: &'a Path, limit: Duration) -> Task<'a> {
        Task { program, args, reads, dir, at: None, first: None, prints: None, limit, watch: None }
    }
}

/// Why a program did not come to an end of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cut {
    /// It is not on this machine.
    Missing,
    /// The machine does not run it, for this reason.
    Unable(String),
    /// Nothing here holds it to the files of the specification, for this
    /// reason, and nobody answers for these.
    Asks(String),
    /// The same in an editor that others share, where nobody can.
    Refused(String),
    /// It took too long, or nobody waits for it any more.
    Stopped,
}

pub struct Bench {
    /// The directory. It goes when the editor ends.
    dir: Result<TempDir, String>,
    stopping: AtomicBool,
    /// Whether nothing runs unless the system holds it.
    strict: bool,
    /// Whether it takes this system for one that holds nothing.
    unheld: bool,
}

impl Bench {
    pub fn new() -> Bench {
        let dir = tempfile::Builder::new().prefix("reqman-editor-").tempdir();
        let dir = dir.and_then(|b| {
            std::fs::create_dir(b.path().join(FONTS))?;
            for dir in [b.path().join(OWN), b.path().join(OWN).join("tools")] {
                std::fs::create_dir_all(&dir)?;
                PACKAGES.iter().try_for_each(|(name, text)| std::fs::write(dir.join(name), text))?;
            }
            Ok(b)
        });
        Bench {
            dir: dir.map_err(|e| format!("No directory for LaTeX to work in: {e}.")),
            stopping: AtomicBool::new(false),
            strict: false,
            unheld: false,
        }
    }

    /// For what others write. LaTeX's own settings do not keep their macros
    /// from the other files of this machine, so that nothing runs unless the
    /// system does.
    pub fn for_others() -> Bench {
        Bench { strict: true, ..Bench::new() }
    }

    /// As on a system that does not hold LaTeX to its files, so that a test
    /// sees on any system what the user then does.
    pub fn unheld() -> Bench {
        Bench { unheld: true, ..Bench::new() }
    }

    /// The directory, or why there is none.
    pub fn path(&self) -> Result<&Path, String> {
        self.dir.as_ref().map(|d| d.path()).map_err(Clone::clone)
    }

    /// The directory of the packages that reqman carries.
    pub fn own(&self) -> PathBuf {
        self.path().map(|dir| dir.join(OWN)).unwrap_or_default()
    }

    fn fonts(&self) -> PathBuf {
        self.path().map(|dir| dir.join(FONTS)).unwrap_or_default()
    }

    /// Whether this system holds LaTeX to its files, or why it does not.
    pub fn holds(&self) -> Result<(), String> {
        if self.unheld { Err(UNHELD.to_string()) } else { confine::holds() }
    }

    /// Whether nothing runs here unless the system holds it.
    pub fn is_strict(&self) -> bool {
        self.strict
    }

    /// Ends what runs, and starts nothing more.
    pub fn stop(&self) {
        self.stopping.store(true, Ordering::Relaxed);
    }

    /// Leaves nothing behind.
    pub fn clear(&self) {
        if let Ok(dir) = self.path() {
            remove(dir);
        }
    }

    /// Runs a program, and says whether it found nothing wrong.
    pub fn run(&self, task: &Task, project: &Project) -> Result<bool, Cut> {
        let work = || self.work(task, project);
        if task.reads == Reads::Given {
            return work();
        }
        let held = match self.unheld {
            true => Err(UNHELD.to_string()),
            // Another system asks for no reach, which takes a look at each
            // file of the project.
            false if cfg!(not(target_os = "linux")) => confine::within(&Reach::default(), work),
            false => confine::within(&self.reach(task, project), work),
        };
        match held {
            Ok(done) => done,
            Err(why) if self.strict => Err(Cut::Refused(why)),
            Err(_) if project.trusted => work(),
            // Nobody has to answer for what does not run.
            Err(_) if programs::find(task.program).is_none() => Err(Cut::Missing),
            Err(why) => Err(Cut::Asks(why)),
        }
    }

    /// What a program opens: itself and LaTeX, the files of the specification,
    /// and what was made for its work. It writes in its own directory alone.
    fn reach(&self, task: &Task, project: &Project) -> Reach {
        let mut programs: Vec<PathBuf> = SYSTEM.iter().map(PathBuf::from).chain(installation()).collect();
        programs.extend(programs::installed().to_vec());
        let mut read = Vec::new();
        if task.reads == Reads::Written {
            programs.extend(python());
        } else {
            let dirs = std::iter::once(&project.directory).chain(&project.packages).cloned().collect();
            read = visible(&project.root, dirs);
            read.extend(project.others.iter().cloned());
            // Those that the user of this machine has LaTeX look in.
            let more = std::env::var_os("TEXINPUTS").unwrap_or_default();
            read.extend(std::env::split_paths(&more).filter(|p| p.is_absolute()));
        }
        read.extend(self.path().map(Path::to_path_buf));
        Reach { programs, read, write: vec![task.dir.to_path_buf(), self.fonts(), PathBuf::from("/dev/null")] }
    }

    fn work(&self, task: &Task, project: &Project) -> Result<bool, Cut> {
        let taken = |file: std::io::Result<File>| file.map_or_else(|_| Stdio::null(), Stdio::from);
        // The post-processor ends once nobody holds the other end of this.
        let line = if task.reads == Reads::Written { Stdio::piped() } else { Stdio::null() };
        // Whoever opens a specification has not read its macros. They write in
        // their own directory alone. Those of a drawing read no file by an
        // absolute path or above the directories that `inputs` lists. A
        // document may share a file with another one, beside its directory: the
        // system alone holds it to the project (`confine`), or the user
        // answers for it. So it is for a drawing, too, with TeX Live 2026,
        // which gave up the setting for what LaTeX reads.
        let reads = if task.reads == Reads::Document { "a" } else { "p" };
        let mut child = programs::command(task.program)
            .args(task.args)
            .current_dir(task.at.unwrap_or(task.dir))
            .env("TEXINPUTS", inputs(task, project, &self.own()))
            .envs([("VARTEXFONTS", self.fonts().as_path()), ("TMPDIR", task.dir)])
            .env("MT_FEATURES", "varfonts")
            // It would lie where LaTeX runs, which may be in the project.
            .env("MISSFONT_LOG", "0")
            // Whole messages, which are cut at 79 characters otherwise.
            .envs([("max_print_line", "10000"), ("error_line", "254"), ("half_error_line", "238")])
            .envs([("openin_any", reads), ("openout_any", "p")])
            .stdin(line)
            .stdout(task.prints.map_or_else(Stdio::null, |file| taken(File::create(file))))
            .stderr(taken(File::create(task.dir.join(SAID))))
            .spawn()
            .map_err(|e| match e.kind() {
                ErrorKind::NotFound => Cut::Missing,
                _ => Cut::Unable(format!("{} does not run: {e}.", task.program)),
            })?;
        let begun = Instant::now();
        let goes_on = || {
            let wanted = begun.elapsed() < task.limit && !self.stopping.load(Ordering::Relaxed);
            wanted && task.watch.is_none_or(|(_, look)| look())
        };
        let pause = task.watch.map_or(Duration::from_millis(3), |(pause, _)| pause);
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return Ok(status.success()),
                Ok(None) if goes_on() => std::thread::sleep(pause),
                ended => {
                    // With what it has started itself, if it can.
                    if child.stdin.take().is_some() {
                        let asked = Instant::now();
                        while asked.elapsed() < FAREWELL && matches!(child.try_wait(), Ok(None)) {
                            std::thread::sleep(Duration::from_millis(3));
                        }
                    }
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(match ended {
                        Ok(_) => Cut::Stopped,
                        Err(e) => Cut::Unable(format!("{}: {e}.", task.program)),
                    });
                }
            }
        }
    }
}

impl Default for Bench {
    fn default() -> Bench {
        Bench::new()
    }
}

/// What a bench says that takes this system for another.
const UNHELD: &str = "reqman takes this system for one that does not";

/// What a lock guards, also after somebody failed while they had it.
pub(crate) fn held<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Removes a directory with all that it holds, and says whether it is gone.
/// What a program that was stopped had started itself may still be at work
/// there, for a moment.
pub(crate) fn remove(dir: &Path) -> bool {
    for _ in 0..20 {
        match std::fs::remove_dir_all(dir) {
            Err(e) if e.kind() != ErrorKind::NotFound => std::thread::sleep(Duration::from_millis(50)),
            _ => return true,
        }
    }
    false
}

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

/// A program that says where the machine has something. It looks in the
/// directory that it runs in, too, and somebody may have started reqman in a
/// project of a stranger's, where a file can be a link to another machine.
fn asked(program: &str) -> Command {
    let mut c = programs::command(program);
    c.current_dir(std::env::temp_dir()).stdin(Stdio::null()).stderr(Stdio::null());
    c
}

/// The program that finds LaTeX's files.
pub(crate) fn kpsewhich() -> Command {
    asked("kpsewhich")
}

fn answer(c: &mut Command) -> std::io::Result<String> {
    c.output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Keeps the directories that hold programs. A tree around the user's whole
/// home is none of theirs.
fn trees(mut dirs: Vec<PathBuf>) -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    dirs.retain(|p| p.is_absolute() && !home.starts_with(p));
    dirs
}

/// Where else this machine has LaTeX: the trees of its files, the settings
/// that name them, and its programs.
fn installation() -> Vec<PathBuf> {
    static FOUND: OnceLock<Vec<PathBuf>> = OnceLock::new();
    if let Some(found) = FOUND.get() {
        return found.clone();
    }
    let ask = |args: &[&str]| answer(kpsewhich().args(args));
    // A machine without LaTeX may have it later.
    let Ok(listed) = ask(&["-expand-braces=$TEXMF"]) else { return Vec::new() };
    let mut out: Vec<PathBuf> =
        std::env::split_paths(listed.trim()).map(|p| p.to_string_lossy().trim_start_matches('!').into()).collect();
    out.extend(ask(&["-all", "texmf.cnf"]).unwrap_or_default().lines().map(PathBuf::from));
    let program = programs::find("pdflatex").and_then(|p| dunce::canonicalize(p).ok());
    out.extend(program.and_then(|p| Some(p.parent()?.to_path_buf())));
    FOUND.get_or_init(|| trees(out)).clone()
}

/// Where else this machine has Python, with its packages, and Graphviz, which
/// the toolchain's post-processor runs.
fn python() -> Vec<PathBuf> {
    static FOUND: OnceLock<Vec<PathBuf>> = OnceLock::new();
    if let Some(found) = FOUND.get() {
        return found.clone();
    }
    // The last one holds what Debian has Python read as it starts.
    const WHERE: &str = "import sys; print(sys.prefix, sys.base_prefix, sys.exec_prefix, *sys.path, \
                         '/etc/python%d.%d' % sys.version_info[:2], sep='\\n')";
    // A machine without Python may have it later.
    let Ok(listed) = answer(asked("python3").args(["-c", WHERE])) else { return Vec::new() };
    let mut out: Vec<PathBuf> = listed.lines().map(PathBuf::from).collect();
    for program in ["python3", "dot"].iter().filter_map(|name| programs::find(name)) {
        // Where a program is a link, the system looks at the link, and then
        // at what it leads to, whose libraries lie beside its directory.
        out.extend(program.parent().map(Path::to_path_buf));
        let real = dunce::canonicalize(&program).unwrap_or(program);
        out.extend(
            real.parent().map(|dir| if dir.ends_with("bin") { dir.parent().unwrap_or(dir) } else { dir }.into()),
        );
    }
    FOUND.get_or_init(|| trees(out)).clone()
}

/// What these directories of the project at `root` show, down to the last file,
/// and what the links in them lead to. A link may be a stranger's, and lead to
/// a file of the user's, which a drawing would then show: one that leads out of
/// the project, or to what is hidden in it, counts as missing.
pub(crate) fn visible(root: &Path, mut dirs: Vec<PathBuf>) -> Vec<PathBuf> {
    let (mut out, mut known) = (Vec::new(), HashSet::new());
    while let Some(dir) = dirs.pop() {
        if !known.insert(dir.clone()) {
            continue;
        }
        let mut links = Vec::new();
        out.extend(shown(&dir, &mut links));
        for link in links {
            let Some(at) = open_to(root, &link) else { continue };
            if at.is_dir() { dirs.push(at) } else { out.push(at) }
        }
    }
    out
}

/// Where a path of the project leads, if that is in it, and not hidden there.
pub(crate) fn open_to(root: &Path, path: &Path) -> Option<PathBuf> {
    let name = path.strip_prefix(root).unwrap_or(path).to_string_lossy().into_owned();
    let at = reqman_git::within(root, &name).ok()?;
    let hides = at.strip_prefix(root).is_ok_and(|name| name.iter().any(hidden));
    (!hides).then_some(at)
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
fn inputs(task: &Task, project: &Project, own: &Path) -> OsString {
    let between = if cfg!(windows) { ";" } else { ":" };
    // pdfTeX notes in a PDF where it found each picture. Where it runs in the
    // project, it finds them by names that say nothing of this machine.
    let named = |dir: &PathBuf| match task.at {
        Some(at) if at.starts_with(&project.root) => from(at, dir),
        _ => dir.clone(),
    };
    let mut out = OsString::new();
    for dir in task.first.map(Path::to_path_buf).iter().chain([&named(&project.directory)]) {
        out.push(dir);
        out.push(between);
    }
    out.push(std::env::var_os("TEXINPUTS").unwrap_or_default());
    for dir in project.packages.iter().map(named).chain([own.to_path_buf()]) {
        out.push(between);
        out.push(dir);
    }
    out
}

/// The way from one directory to another, both of them real paths.
pub(crate) fn from(here: &Path, there: &Path) -> PathBuf {
    let shared = here.components().zip(there.components()).take_while(|(a, b)| a == b).count();
    if shared == 0 {
        return there.to_path_buf();
    }
    let up = here.components().skip(shared).map(|_| Component::ParentDir);
    let way: PathBuf = up.chain(there.components().skip(shared)).collect();
    if way.as_os_str().is_empty() { PathBuf::from(".") } else { way }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latex_finds_the_files_of_a_project_by_names_that_say_nothing_of_the_machine() {
        let root = std::env::temp_dir().join("home/mine/spec");
        let way = |here: &str, there: &str| from(&root.join(here), &root.join(there));
        assert_eq!(way("docs", "docs"), Path::new("."));
        assert_eq!(way("docs", "docs/tools"), Path::new("tools"));
        assert_eq!(way("docs/parts", "tex/one"), Path::new("../../tex/one"));

        let (directory, packages) = (root.join("docs"), vec![root.join("docs/tools"), root.join("tex")]);
        let project = Project { root: root.clone(), directory: directory.clone(), packages, ..Default::default() };
        let (dir, own) = (std::env::temp_dir().join("bench"), std::env::temp_dir().join("own"));
        let listed = |task: &Task| -> Vec<PathBuf> { std::env::split_paths(&inputs(task, &project, &own)).collect() };
        let drawing = Task::new("pdflatex", &[], Reads::Passage, &dir, Duration::ZERO);
        let build = Task { reads: Reads::Document, at: Some(&directory), first: Some(&dir), ..drawing };
        let named = |all: &[PathBuf]| all.iter().filter(|p| p.starts_with(&root)).count();
        let (alone, whole) = (listed(&drawing), listed(&build));
        assert_eq!((alone.first(), alone.last(), named(&alone)), (Some(&directory), Some(&own), 3));
        assert_eq!((&whole[..2], whole.last(), named(&whole)), (&[dir.clone(), ".".into()][..], Some(&own), 0));
    }
}

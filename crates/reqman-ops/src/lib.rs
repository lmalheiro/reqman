//! The operations of reqman on a specification in a working copy and its
//! repository: loading a state, the citation scan, the walk of the main line
//! for suspect marks and history, the checks, the check of a change, and the
//! edits that it lacks.
//!
//! The specification is in LaTeX (ADR-INTEROP.FORMAT-03), or it is a copy of
//! one in Markdown, as `reqman import` writes it. Every operation takes both.
//!
//! In the design, the commands and the MCP server reach these operations
//! through the service's HTTP API (ADR-AGENT.PROTOCOL-01). This release has
//! no service: both call this library, which calls the core library.

// IMP-OPS.CICHECK-01: satisfy FDS-CHECK.CICHECK-03 steps 1 to 4, 6 and 7: the pinned release, the base and the head, the rules that compare them, the breaches brought in and the report; the formal checks and the digest's posting are left for later
// IMP-OPS.MARKS-01: trace FDS-IMPACT.MARKS-01 the log walked on the main line, with the reviews of the current state
// IMP-OPS.PAST-01: trace FRE-MODEL.PAST-01 earlier versions read from the commits that produced them
// IMP-OPS.FORMER-01: satisfy FDS-EDIT.RENAME-02 partial: step 7, the history followed through former keys; the commands take them through State::current

use crate::sources::{directory, Config, Files, Revision, Site};
use reqman_core::check::{self, ChangeFacts, Diagnostic, Input, Report};
use reqman_core::cite::Citation;
use reqman_core::edits::{self, GeneratedEdit, Successors};
use reqman_core::format::{self, FileKind};
use reqman_core::ident::{Ident, Key};
use reqman_core::marks::{self, ChangeSetRef, Mark, Waiting};
use reqman_core::model::Artifact;
use reqman_core::records::{write_record, Approval, Review};
use reqman_core::state::State;
use reqman_git::{real, within, Commit, Repo};
use reqman_import::source::unified;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod reading;
pub mod skills;
pub mod sources;
pub mod text;

pub use reading::Reading;
pub use reqman_core;
pub use reqman_git;

/// How a specification is written, and where it is from the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    /// LaTeX, with this main file.
    Latex(String),
    /// Markdown, in this directory.
    Markdown(String),
}

/// A specification in a working copy.
pub struct Workspace {
    /// The repository's root, or the directory the program started in.
    pub root: PathBuf,
    pub form: Form,
    pub repo: Option<Repo>,
    /// The main files of other specifications in LaTeX that lie as near to
    /// the root as this one, where nobody said which one is meant.
    pub others: Vec<String>,
    /// Why there is no repository, where there is none that reqman can read.
    lacking: String,
}

/// The check of a change: its base, its head, and what it brings in.
pub struct ChangeCheck {
    pub base: Option<Report>,
    pub head: Report,
    pub compared: Vec<Diagnostic>,
    pub brought_in: Vec<Diagnostic>,
}

impl ChangeCheck {
    pub fn fails(&self) -> bool {
        self.brought_in.iter().any(|d| d.blocking)
    }
}

/// The edits that a change lacks, and the files that hold them.
pub struct Fix {
    pub edits: Vec<GeneratedEdit>,
    /// By their paths from the root.
    pub files: Vec<String>,
}

/// A version of an artifact in the history of the main line.
#[derive(Clone, Debug)]
pub struct Version {
    pub id: Ident,
    pub title: String,
    pub body: String,
    pub status: String,
    pub commit: Commit,
}

/// A path relative to the root, or the absolute path of one outside it.
fn rel(root: &Path, path: &Path) -> String {
    match path.strip_prefix(root) {
        Ok(r) => r.to_string_lossy().replace('\\', "/").trim_matches('/').to_string(),
        Err(_) => path.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_string(),
    }
}

// IMP-OPS.ELSEWHERE-01: satisfy FDS-INTEROP.ELSEWHERE-01 partial: steps 2 and 3 for the commands and the MCP server, on the files of the converted specification and on those of a directory in no repository
/// The texts under `dir`, by their paths from it, but for hidden files. A link
/// to a directory is not followed, as by Git, and one to a file only as far as
/// it stays in the project at `root`.
fn read_dir_files(root: &Path, dir: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    let mut left = vec![dir.to_path_buf()];
    while let Some(at) = left.pop() {
        let entries = std::fs::read_dir(&at).map_err(|e| format!("{}: {e}", at.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            let (path, kind) = (entry.path(), entry.file_type().map_err(|e| e.to_string())?);
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if kind.is_dir() {
                left.push(path);
                continue;
            }
            let file = if kind.is_symlink() { within(root, &rel(root, &path)) } else { Ok(path.clone()) };
            // What is no file, such as a named pipe, could keep it waiting.
            if let Some(text) = file.ok().filter(|f| f.is_file()).and_then(|f| std::fs::read_to_string(f).ok()) {
                out.insert(rel(dir, &path), text);
            }
        }
    }
    Ok(out)
}

impl Workspace {
    // IMP-OPS.FORM-01: satisfy FDS-INTEROP.READ-01 partial: step 1 for the commands, which take a copy in Markdown too where the user names one, starts in one, or has nothing else
    /// Opens the specification at `spec`, by its main file or by the directory
    /// of either form, or else finds it: the copy in Markdown that `start` lies
    /// in, the specification in LaTeX nearest to the root of the repository, or
    /// one in Markdown there.
    pub fn open(start: &Path, spec: Option<&Path>) -> Result<Workspace, String> {
        let start = real(start)?;
        match spec {
            Some(spec) => Workspace::named(&start, real(&start.join(spec))?),
            None => Workspace::found(&start),
        }
    }

    fn named(start: &Path, mut at: PathBuf) -> Result<Workspace, String> {
        // The project file stands for its directory.
        if at.file_name().is_some_and(|name| name == format::PROJECT_FILE) {
            at.pop();
        }
        let mut mains = if at.is_file() || sources::holds_copy(&at) { Vec::new() } else { sources::mains_in(&at) };
        if at.is_file() || !mains.is_empty() {
            let main = if mains.is_empty() { at } else { mains.remove(0) };
            let mut site = Site::find(start, Some(&main))?;
            site.others = mains;
            return Ok(Workspace::latex(site));
        }
        if !sources::stands(&at, format::PROJECT_FILE) {
            return Err(format!(
                "{} holds no specification: neither a LaTeX file that declares its types with \\reqmantype, nor {}",
                at.display(),
                format::PROJECT_FILE
            ));
        }
        Ok(Workspace::markdown(start, &at))
    }

    fn found(start: &Path) -> Result<Workspace, String> {
        let repo = Repo::discover(start).ok();
        let root = repo.as_ref().map_or(start, |r| r.root.as_path());
        if let Some(copy) = start.ancestors().take_while(|dir| dir.starts_with(root)).find(|dir| sources::holds_copy(dir))
        {
            return Ok(Workspace::markdown(start, copy));
        }
        if let Some(site) = Site::around(start)? {
            return Ok(Workspace::latex(site));
        }
        let files = repo.as_ref().map(Repo::working_files).transpose()?.unwrap_or_default();
        let from = rel(root, start);
        let dir = sources::project_dir(&from, &|file| sources::stands(root, file), &files);
        let dir = dir.ok_or(
            "no specification found: name its main file in LaTeX, or the directory of one in Markdown, with --spec",
        )?;
        Ok(Workspace::markdown(start, &root.join(sources::native(dir))))
    }

    fn latex(site: Site) -> Workspace {
        let depth = |file: &String| file.matches('/').count();
        let others = site.others.iter().map(|main| rel(&site.root, main));
        let main = site.root.join(sources::native(&site.main));
        let lacking = site.repo.is_none().then(|| Repo::discover(main.parent().unwrap_or(&main)).err()).flatten();
        Workspace {
            others: others.filter(|other| depth(other) == depth(&site.main)).collect(),
            root: site.root,
            form: Form::Latex(site.main),
            repo: site.repo,
            lacking: lacking.unwrap_or_default(),
        }
    }

    fn markdown(start: &Path, dir: &Path) -> Workspace {
        // The repository around, or else that of the specification which the
        // user names, whose files are bounded by it, not by a directory above.
        let (repo, lacking) = match Repo::discover(start).or_else(|why| Repo::discover(dir).map_err(|_| why)) {
            Ok(repo) => (Some(repo), String::new()),
            Err(why) => (None, why),
        };
        let root = repo.as_ref().map(|r| r.root.clone()).unwrap_or_else(|| start.to_path_buf());
        Workspace { form: Form::Markdown(rel(&root, dir)), root, repo, lacking, others: Vec::new() }
    }

    /// The directory from which the reports name the files of the
    /// specification, by its own path from the root.
    pub fn report_dir(&self) -> &str {
        match &self.form {
            Form::Latex(_) => "",
            Form::Markdown(dir) => dir,
        }
    }

    /// The path of a file in the directory of the copy in Markdown.
    fn in_copy(&self, path: &str) -> PathBuf {
        let dir = self.report_dir();
        if dir.is_empty() { self.root.join(path) } else { self.root.join(dir).join(path) }
    }

    /// The directory that the files of the specification may not lie outside
    /// of: the project's, or the specification's own where that is elsewhere.
    fn bounds(&self) -> PathBuf {
        let dir = self.in_copy("");
        if dir.starts_with(&self.root) { self.root.clone() } else { dir }
    }

    /// Where a file of the specification lies that a report names so.
    fn place(&self, path: &str) -> Result<PathBuf, String> {
        let bounds = self.bounds();
        within(&bounds, &rel(&bounds, &self.in_copy(path)))
    }

    /// The repository that holds the specification.
    pub fn repo(&self) -> Result<&Repo, String> {
        match &self.repo {
            Some(r) if !Path::new(self.report_dir()).is_absolute() => Ok(r),
            Some(r) => Err(format!("the specification is not in the git repository at {}", r.root.display())),
            None => Err(self.lacking.clone()),
        }
    }

    /// The specification in the working copy, as its readers see it.
    pub fn load(&self) -> Result<Reading, String> {
        self.read(false)
    }

    /// The specification at a revision, or none if the revision does not
    /// hold it.
    pub fn load_at(&self, rev: &str) -> Result<Option<Reading>, String> {
        self.read_at(rev, false)?.transpose()
    }

    /// The specification at a revision, or in the working copy, to compare it
    /// with another that is read so: a new caption then alters no artifact that
    /// refers to the figure.
    pub fn compared(&self, rev: Option<&str>) -> Result<Reading, String> {
        match rev {
            Some(rev) => self.read_at(rev, true)?.transpose()?.ok_or_else(|| self.holds_none(rev)),
            None => self.read(true),
        }
    }

    fn holds_none(&self, rev: &str) -> String {
        match &self.form {
            Form::Latex(at) | Form::Markdown(at) if !at.is_empty() => format!("{rev} holds no specification at {at}"),
            _ => format!("{rev} holds no specification"),
        }
    }

    /// `keep_labels` is that of `reqman_import::Options`.
    fn read(&self, keep_labels: bool) -> Result<Reading, String> {
        match &self.form {
            Form::Latex(main) => {
                let listed = sources::list(self.repo.as_ref(), &self.root)?;
                let config = Config::read(&self.root, main, &listed)?;
                let read = |path: &str| sources::text_of(&self.root, path).map(unified);
                Reading::of_latex(main, config, &listed, &read, keep_labels)
            }
            Form::Markdown(_) => {
                let files = read_dir_files(&self.bounds(), &self.in_copy(""))?;
                State::load(&files).map(Reading::from)
            }
        }
    }

    /// Reads the specification at a revision, if that holds it. The outer
    /// error is Git's, and the inner one that of the files.
    #[allow(clippy::type_complexity)]
    fn read_at(&self, rev: &str, keep_labels: bool) -> Result<Option<Result<Reading, String>>, String> {
        match &self.form {
            Form::Latex(main) => {
                let then = Revision::of(self.repo()?, rev)?;
                if !then.holds(main) {
                    return Ok(None);
                }
                // The sources and the records in one run of Git, as far as
                // their names tell.
                let near = directory(main);
                then.ahead(|path| {
                    path.ends_with(".tex") && path.starts_with(near)
                        || path == format::PROJECT_FILE
                        || path.ends_with(&format!("/{}", format::PROJECT_FILE))
                        || path.contains("records/") && path.ends_with(".yaml")
                });
                let read = |path: &str| then.read(path).map(unified);
                let reading = Config::at(&then, main)
                    .and_then(|config| Reading::of_latex(main, config, then.paths(), &read, keep_labels));
                then.lacking().map_or(Ok(Some(reading)), Err)
            }
            Form::Markdown(dir) => {
                let files = self.repo()?.dir_at(rev, dir)?;
                let holds = files.contains_key(format::PROJECT_FILE);
                Ok(holds.then(|| State::load(&files).map(Reading::from)))
            }
        }
    }

    /// The files of the governed system that `wanted` names, in the working
    /// copy or at a revision.
    fn source_files(&self, rev: Option<&str>, wanted: &dyn Fn(&str) -> bool) -> Result<Vec<(String, Vec<u8>)>, String> {
        if let (Some(repo), Some(rev)) = (&self.repo, rev) {
            let (paths, ids): (Vec<String>, Vec<String>) = repo.tree(rev)?.into_iter().filter(|(p, _)| wanted(p)).unzip();
            return Ok(paths.into_iter().zip(repo.contents(&ids)?).collect());
        }
        let files = sources::list(self.repo.as_ref(), &self.root)?.into_iter().filter(|f| wanted(f));
        Ok(files.filter_map(|f| std::fs::read(self.root.join(&f)).ok().map(|bytes| (f, bytes))).collect())
    }

    /// The citation index of the governed system's code.
    pub fn citations(&self, read: &Reading, rev: Option<&str>) -> Result<Vec<Citation>, String> {
        let copy = match (&read.sources, &self.form) {
            (Some(sources), _) => sources.config.converted.as_str(),
            (None, _) => self.report_dir(),
        };
        let wanted = |file: &str| !reqman_code::excluded(file, copy, &read.state) && !read.holds(file);
        let files = self.source_files(rev, &wanted)?;
        Ok(reqman_code::scan(files.iter().map(|(p, b)| (p.as_str(), b.as_slice())), copy, &read.state))
    }

    /// The branch of the main line: the origin's, else the local one, else
    /// the current commit.
    pub fn main_ref(&self, state: &State) -> Option<String> {
        let repo = self.repo().ok()?;
        let branches = state.project.project.main_branches();
        let remote = branches.iter().map(|b| format!("refs/remotes/origin/{b}"));
        remote.chain(branches.iter().cloned()).chain(["HEAD".to_string()]).find(|r| repo.exists(r))
    }

    /// Goes along the change sets of the main line that touched the
    /// specification, the oldest first, each with the state that it left. There
    /// is none where the specification was not yet there, or could not be read.
    fn walk(
        &self,
        now: &Reading,
        keep_labels: bool,
        each: &mut dyn FnMut(Commit, Option<State>),
    ) -> Result<(), String> {
        let Some(main) = self.main_ref(&now.state) else {
            return Ok(());
        };
        let paths = match &now.sources {
            Some(sources) => sources.paths().into_iter().collect(),
            None => vec![self.report_dir().to_string()],
        };
        let log = self.repo()?.first_parent_log(&main, &paths)?;
        // A few at a time, so that neither the machine nor its memory holds
        // the whole history at once.
        let some = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
        for commits in log.chunks(some) {
            let read = |commit: &Commit| -> Result<Option<State>, String> {
                Ok(self.read_at(&commit.id, keep_labels)?.and_then(Result::ok).map(|r| r.state))
            };
            let states: Vec<_> = std::thread::scope(|threads| {
                let readers: Vec<_> = commits.iter().map(|c| threads.spawn(move || read(c))).collect();
                readers.into_iter().map(|t| t.join().unwrap_or_else(|why| std::panic::resume_unwind(why))).collect()
            });
            for (commit, state) in commits.iter().zip(states) {
                each(commit.clone(), state?);
            }
        }
        Ok(())
    }

    /// The open suspect marks, and the agents' reviews that wait for an
    /// approval, derived from the main line and the records of `now`.
    pub fn marks(&self, now: &Reading) -> Result<(Vec<Mark>, Vec<Waiting>), String> {
        if self.repo().is_err() {
            return Ok((Vec::new(), Vec::new()));
        }
        let mut all = Vec::new();
        let mut before: Option<State> = None;
        let mut pos = 0;
        self.walk(now, true, &mut |c, after| {
            if let (Some(b), Some(a)) = (&before, &after) {
                let alterations = marks::alterations(b, a);
                let by = ChangeSetRef { id: c.id, time: c.time, author: format!("{} <{}>", c.author, c.email) };
                all.extend(marks::marks_of_change(b, &alterations, &by, pos));
            }
            before = after.or(before.take());
            pos += 1;
        })?;
        let records = &now.state.records;
        let reviews: Vec<Review> =
            records.iter().filter(|r| r.kind == "review").filter_map(|r| Review::from_record(r).ok()).collect();
        let approvals: Vec<Approval> =
            records.iter().filter(|r| r.kind == "approval").filter_map(|r| Approval::from_record(r).ok()).collect();
        Ok(marks::open_marks(all, &reviews, &approvals, &now.state))
    }

    /// The open suspect marks of a project that records reviews. Elsewhere
    /// nobody clears one, so each would be there for good, and deriving them
    /// reads the whole history: only `marks` does, for who asks for them.
    pub fn reviewed(&self, now: &Reading) -> Result<Option<Vec<Mark>>, String> {
        if !now.state.records.iter().any(|r| r.kind == "review") {
            return Ok(None);
        }
        self.marks(now).map(|(marks, _)| Some(marks))
    }

    /// The versions of an artifact on the main line, oldest first
    /// (HLR-MODEL.HISTORY-01), under its former keys too
    /// (FRE-MODEL.FORMERKEY-02).
    pub fn history(&self, key: &Key, now: &Reading) -> Result<Vec<Version>, String> {
        let keys: Vec<Key> = match now.state.holder(key) {
            Some(a) => std::iter::once(a.key()).chain(a.formerly.iter().rev()).cloned().collect(),
            None => vec![key.clone()],
        };
        let mut out: Vec<Version> = Vec::new();
        self.walk(now, false, &mut |commit, state| {
            let Some(a) = state.as_ref().and_then(|s| keys.iter().find_map(|k| s.get(k))) else {
                return;
            };
            let changed = match out.last() {
                Some(v) => v.id != a.id || v.title != a.title || v.body != a.body || v.status != a.status.name(),
                None => true,
            };
            if changed {
                out.push(Version {
                    id: a.id.clone(),
                    title: a.title.clone(),
                    body: a.body.clone(),
                    status: a.status.name().to_string(),
                    commit,
                });
            }
        })?;
        Ok(out)
    }

    /// The report of the checks of a reading.
    fn report(&self, read: &Reading, rev: Option<&str>) -> Result<Report, String> {
        let citations = self.citations(read, rev)?;
        let marks = self.reviewed(read)?;
        let mut report = check::check(&Input {
            state: &read.state,
            label: rev.map_or_else(|| "the working copy".to_string(), |rev| format!("revision {rev}")),
            format: &read.problems,
            citations: &citations,
            marks: marks.as_deref(),
        });
        read.settle(&mut report.diagnostics);
        Ok(report)
    }

    /// The checks of the working copy, or of a revision.
    pub fn check(&self, rev: Option<&str>) -> Result<Report, String> {
        self.report(&self.compared(rev)?, rev)
    }

    /// The check of a change from `base` to `head`, or to the working copy
    /// (ADR-CHECK.CI-02, FDS-CHECK.CICHECK-03).
    pub fn check_change(&self, base: &str, head: Option<&str>, any_release: bool) -> Result<ChangeCheck, String> {
        let after = self.compared(head)?;
        // A project file may leave it out, and then any release does.
        let pinned = &after.state.project.project.reqman;
        if !any_release && !pinned.is_empty() && pinned != reqman_core::RELEASE {
            return Err(format!(
                "the project pins reqman {pinned}, and this is reqman {}: run the pinned release",
                reqman_core::RELEASE
            ));
        }
        let head_report = self.report(&after, head)?;
        let Some(before) = self.read_at(base, true)?.transpose()? else {
            // A change that adds the specification brings in all it holds.
            return Ok(ChangeCheck {
                base: None,
                brought_in: head_report.diagnostics.clone(),
                head: head_report,
                compared: Vec::new(),
            });
        };
        let base_report = self.report(&before, Some(base))?;
        let facts = self.facts(base, head, &after)?;
        let mut compared = check::compare(&before.state, &after.state, &facts);
        after.settle(&mut compared);
        let now = &head_report.diagnostics;
        let (new, _) = check::brought_in((&before.state, &base_report.diagnostics), (&after.state, now));
        let brought_in = now.iter().zip(new).filter(|(_, new)| *new).map(|(d, _)| d).chain(&compared).cloned().collect();
        Ok(ChangeCheck { base: Some(base_report), head: head_report, compared, brought_in })
    }

    /// What the repository says of a change from `base` to `head`, besides the
    /// two states: `after` is the second.
    fn facts(&self, base: &str, head: Option<&str>, after: &Reading) -> Result<ChangeFacts, String> {
        let repo = self.repo()?;
        let mut facts = ChangeFacts::default();
        let mut record = |status: char, kind: &str, path: String| match status {
            'A' => facts.added_records.push((kind.to_string(), path)),
            'M' | 'D' => facts.altered_records.push(path),
            _ => {}
        };
        match &after.sources {
            Some(sources) => {
                for dir in sources.records() {
                    for change in repo.changes(base, head, &dir)? {
                        // One that takes another name is gone, and is new.
                        let status = if change.old_path.is_some() { 'A' } else { change.status };
                        let gone = change.old_path.map(|old| ('D', old));
                        for (status, path) in gone.into_iter().chain([(status, change.path)]) {
                            if let Some(kind) = sources.kind_of_record(&path) {
                                record(status, &kind, path);
                            }
                        }
                    }
                }
            }
            None => {
                let dir = self.report_dir();
                let prefix = if dir.is_empty() { String::new() } else { format!("{dir}/") };
                for ch in repo.changes(base, head, dir)? {
                    let inner = |p: &str| p.strip_prefix(&prefix).unwrap_or(p).to_string();
                    let path = inner(&ch.path);
                    match (ch.status, format::classify(&path)) {
                        ('R', _) => {
                            let old = inner(ch.old_path.as_deref().unwrap_or(""));
                            if let FileKind::Record { kind, .. } = format::classify(&old) {
                                record('D', &kind, old.clone());
                            }
                            facts.renamed.push((old, path));
                        }
                        (status, FileKind::Record { kind, .. }) => record(status, &kind, path),
                        _ => {}
                    }
                }
            }
        }
        let range = format!("{base}..{}", head.unwrap_or("HEAD"));
        let project = &after.state.project;
        facts.agent = repo.commits(&range).unwrap_or_default().iter().find_map(|c| {
            let named = c.coauthors().into_iter().find(|(_, email)| project.is_agent_address(email));
            let agent = named.map(|(name, _)| name);
            agent.or_else(|| project.is_agent_address(&c.email).then(|| c.author.clone()))
        });
        Ok(facts)
    }

    /// Where the change in the working copy left the main line.
    pub fn start_of_change(&self, state: &State) -> Option<String> {
        self.main_ref(state).and_then(|main| self.repo().ok()?.merge_base("HEAD", &main).ok())
    }

    /// Gives each artifact that the change since `base` alters its next
    /// version, and each reference its successor. The change starts where it
    /// left the main line when nobody names a base. A dry run writes nothing.
    pub fn fix(&self, base: Option<&str>, dry_run: bool) -> Result<Fix, String> {
        let now = self.read(true)?;
        let base = base.map(String::from).or_else(|| self.start_of_change(&now.state));
        let before = match &base {
            Some(rev) => self.read_at(rev, true)?.transpose()?.map(|r| r.state),
            None => None,
        };
        let (before, after) = (before.as_ref(), &now.state);
        let Some(sources) = &now.sources else {
            let (fixed, edits) = edits::generate(before, after);
            let texts = changed(after, &fixed);
            // Every place, before anything is written.
            let places = texts.iter().map(|(path, _)| self.place(path)).collect::<Result<Vec<_>, _>>()?;
            if !dry_run {
                for (place, (_, text)) in places.iter().zip(&texts) {
                    write_file(place, text)?;
                }
            }
            return Ok(Fix { edits, files: places.iter().map(|at| rel(&self.root, at)).collect() });
        };
        let (texts, edits) = sources.fixed(&Successors::between(before, after));
        // Read again before anything is written: every other word stays.
        let again = sources.with(&texts, true)?;
        let left = Successors::between(before, &again.state);
        let kept = |state: &State| -> Vec<Key> { state.artifacts.keys().cloned().collect() };
        if !left.versions().is_empty() || kept(&again.state) != kept(after) {
            return Err("the edits would not leave the sources as they are to be, so nothing is written".to_string());
        }
        if !dry_run {
            let from: Files = texts.keys().map(|path| (path.clone(), sources.files[path].clone())).collect();
            sources::put(&self.root, &from, &texts)?;
        }
        Ok(Fix { edits, files: texts.into_keys().collect() })
    }

    /// Writes a record, and says where it lies from the root. Its identifier is
    /// a new one of `new_record_id`.
    pub fn record(&self, now: &Reading, kind: &str, id: &str, fields: &[(&str, String)]) -> Result<String, String> {
        let path = match &now.sources {
            Some(sources) => sources.record(kind, id),
            None => format::record_path(kind, id),
        };
        let place = self.place(&path)?;
        write_file(&place, &write_record(fields))?;
        Ok(rel(&self.root, &place))
    }
}

/// The files of a copy in Markdown that differ between two of its states, so
/// that every other one stays as it is (FRE-INTEROP.STABLE-01).
fn changed(before: &State, after: &State) -> Vec<(String, String)> {
    let artifacts = after.artifacts.iter().filter(|(key, a)| before.get(key) != Some(a));
    let sections = after.sections.iter().filter(|(name, s)| before.sections.get(*name) != Some(s));
    let artifacts = artifacts.map(|(key, a)| (format::artifact_path(key), format::write_artifact(a)));
    artifacts.chain(sections.map(|(name, s)| (format::section_path(name), format::write_section(s)))).collect()
}

pub fn write_file(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// A fresh record identifier, from the clock and the system's randomness.
pub fn new_record_id() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let mut random: u128 = 0;
    for _ in 0..2 {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(ms);
        random = (random << 64) | h.finish() as u128;
    }
    reqman_core::records::ulid(ms, random)
}

/// The key in what a user or an agent names an artifact by: its identifier,
/// at any version, or the key alone.
pub fn key_of(id: &str) -> Result<Key, String> {
    Ident::parse(id).map(|i| i.key).or_else(|_| Key::parse(id)).map_err(|e| format!("{id}: {e}"))
}

/// The artifact that they name so, also by a key that it had before a rename
/// (FRE-MODEL.FORMERFOUND-01).
pub fn held<'a>(state: &'a State, id: &str) -> Result<&'a Artifact, String> {
    let key = key_of(id)?;
    state.holder(&key).ok_or_else(|| format!("the specification holds no {key}"))
}

/// The current time in UTC, as ISO 8601.
pub fn now_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

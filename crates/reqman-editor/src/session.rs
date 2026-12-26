//! A specification open in the editor: its LaTeX sources, what they say, and
//! the edits made to them.
//!
//! The LaTeX is the master copy, so every edit is written there. The session
//! reads the sources as the import does, applies a draft to them in memory to
//! check it, and writes the files when it is saved: the artifact's new text,
//! and, where the edit alters the artifact, its next version and every
//! reference to it.

// IMP-EDITOR.OPEN-01: satisfy FDS-INTEROP.READ-01 partial: step 1, the main file and the project file, and the last state that could be read
// IMP-EDITOR.SAVE-01: satisfy FDS-EDIT.INPLACE-04 partial: steps 5 to 8, the failures, and the refusal of what the specification does not know: an edit applied in memory, read again, checked, and written to the files, all or none; and taken back
// IMP-EDITOR.ARRANGE-01: satisfy FDS-EDIT.ARRANGE-01 partial: the places found in the files as they now are, those that are missing or gone, and step 6, a move written at once; arrange.rs of reqman-import computes the texts
// IMP-EDITOR.UNDO-01: satisfy FDS-EDIT.KEEP-01 the undoing, its failures and its invariants; the keeping is in store.rs of reqman-ui
// IMP-EDITOR.NOTICE-01: satisfy FDS-INTEROP.NOTICE-01 the files compared and read again; store.rs of reqman-ui asks every two seconds, and loads the index again
// IMP-EDITOR.RENAME-01: satisfy FDS-EDIT.RENAME-01 partial: steps 2 and 3, a new key checked, then written with its record and the references that follow it
// IMP-EDITOR.EXTERNALS-01: satisfy FDS-INTEROP.EXTERNALS-01 partial: steps 4 and 5 in the editor, the rows beside the artifact and the rows that follow an edit; the page shows them
// IMP-EDITOR.ELSEWHERE-01: satisfy FDS-INTEROP.ELSEWHERE-01 partial: steps 2, 3 and 5 for the editor, on every file that it reads, watches or writes; pdf.rs has the PDF, and start.rs a new specification

use crate::bench::Project;
use crate::help;
use crate::overview::{self, Overview};
use crate::problems::{self, Placed};
use crate::{drawing, pdf, text};
use reqman_api as api;
use reqman_core::check::{self, Diagnostic, Input, Place, Report};
use reqman_core::cite::Citation;
use reqman_core::ident::{Ident, Key, without_versions};
use reqman_core::marks::{self, AlterationKind};
use reqman_core::model::{
    AgentsConfig, Artifact, External, ObTarget, Placement, RelKind, Role, RulesConfig, SourceConfig, Status,
};
use reqman_core::{State, edits, format};
use reqman_git::{Repo, real, within};
use reqman_import::label::Home;
use reqman_import::narrative::Own;
use reqman_import::source::{self, Found, Layout, Parts, Statement, Within};
use reqman_import::{Imported, Options, arrange, convert, latex};
use sha2::{Digest, Sha256};
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

mod narrative;
mod order;

/// The files of a specification, by their paths from the repository's root.
type Files = BTreeMap<String, String>;

/// What the project file sets, if the repository holds one, and otherwise
/// the defaults.
struct Config {
    /// The project file with its text, or where one would stand.
    file: PathBuf,
    text: Option<String>,
    options: Options,
    /// The roles that it gives to types, by their prefix.
    roles: BTreeMap<String, Role>,
    rules: RulesConfig,
    source: SourceConfig,
    agents: AgentsConfig,
    /// The directory of the converted specification, which the scan of the
    /// code leaves out.
    converted: String,
    /// The names that the main branch may have, the likeliest first.
    main_branches: Vec<String>,
}

/// The state that versions and changes are counted from: where the current
/// branch left the main line.
struct Base {
    /// What the page says of it.
    shown: api::Base,
    state: State,
}

/// The sources at one moment, and what they say.
struct Sources {
    files: Files,
    /// Where each artifact's environment stands, with its file.
    found: HashMap<Key, (String, Found)>,
    /// What each section has of its own in them, by the place of its heading.
    own: BTreeMap<reqman_import::Place, Own>,
    layout: Layout,
    imported: Imported,
    /// The drawings in them, by their sources.
    drawings: HashSet<String>,
    citations: Vec<Citation>,
    report: Vec<Diagnostic>,
    /// The directories that hold LaTeX packages.
    packages: Vec<PathBuf>,
}

impl Sources {
    fn state(&self) -> &State {
        &self.imported.state
    }
}

/// How many edits can be undone. Each is kept as the whole texts of its files,
/// and an editor that people share may run for weeks.
const STEPS: usize = 100;

/// What an edit was about.
#[derive(Clone, Debug)]
enum About {
    /// The artifact of this key.
    Artifact(String),
    /// A text that a section has of its own. The name of the section follows
    /// its title.
    Section { before: String, after: String },
}

/// An edit that was written, as the texts of its files before and after.
struct Step {
    /// Whose it is, where several people share the editor.
    by: Option<String>,
    label: String,
    about: About,
    before: Files,
    after: Files,
}

/// Where a watched file stood, by its path from the root: its time and its
/// length, if it exists.
type Seen = BTreeMap<String, Option<(SystemTime, u64)>>;

pub struct Session {
    root: PathBuf,
    main: String,
    others: Vec<PathBuf>,
    repo: Option<Repo>,
    config: Config,
    base: Option<Base>,
    /// Why the base cannot be read, where there is one. Without it, an edit
    /// would take no version.
    lacking: Option<String>,
    now: Sources,
    seen: Seen,
    revision: u64,
    /// Why the files as they are now cannot be read. The last ones that
    /// could stay in view.
    trouble: Option<String>,
    /// The directory of Git's around a specification outside a repository
    /// that Git refused, as it stood then.
    refused: Option<(PathBuf, Option<SystemTime>)>,
    /// Whom it works for at the moment, where several people share it.
    user: Option<api::User>,
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// What the desktop client around the page offers, where one does.
    desktop: Option<api::Desktop>,
    /// The build of the PDF, as the server knows it at the moment.
    build: Option<api::Build>,
}

/// A draft applied to the sources, in memory.
struct Applied {
    /// The files that it changes.
    files: Files,
    imported: Imported,
    report: Vec<Diagnostic>,
    ident: Ident,
    /// The identifier it had, where it takes another.
    was: Option<Ident>,
    references: usize,
    referring: usize,
    /// What the reports of the checks do not say: of the artifact, or of
    /// another text, which these then name.
    warnings: Vec<api::Problem>,
}

impl Applied {
    /// The artifact's text as readers see it.
    fn html(&self) -> Option<String> {
        let key = &self.ident.key;
        self.imported.state.get(key).map(|a| text::html(&a.body, &Home::Artifact(key.clone()), &self.imported))
    }
}

pub type Answer<T> = Result<T, api::Refusal>;

/// Why a specification outside a Git repository is for reading alone
/// (REQ-ARCH.GITREPO-01).
pub const NO_REPOSITORY: &str = "Edits need a Git repository, and this specification lies in none.";

fn refuse(message: impl Into<String>) -> api::Refusal {
    api::Refusal { message: message.into(), ..Default::default() }
}

fn parse_key(key: &str) -> Answer<Key> {
    Key::parse(key).map_err(|e| refuse(format!("{key}: {e}")))
}

/// LaTeX as words: plain if plain text can say the same.
fn words(latex: &str) -> api::Words {
    match source::unescape(latex) {
        Some(text) => api::Words { text, latex: false },
        None => api::Words { text: latex.to_string(), latex: true },
    }
}

fn in_latex(words: &api::Words) -> String {
    let text = words.text.trim();
    if words.latex { text.to_string() } else { source::escape(text) }
}

/// What LaTeX may stop at, or read in another way than it looks, in the texts
/// of an artifact.
fn stumbles(parts: &Parts, old: Option<&Parts>) -> Vec<api::Problem> {
    fn texts(parts: &Parts) -> Vec<(api::Field, &str)> {
        let obligations = parts.statements.iter().filter(|s| !matches!(s, Statement::Relationship { .. }));
        let short = obligations.enumerate().filter_map(|(i, s)| match s {
            Statement::Expect { note, .. } => Some((api::Field::Obligation(i), note.as_str())),
            Statement::Terminal { reason } => Some((api::Field::Terminal, reason.as_str())),
            _ => None,
        });
        let long = [(api::Field::Body, parts.body.as_str()), (api::Field::Title, parts.title.as_str())];
        long.into_iter().chain(short).collect()
    }
    brought_in(&texts(parts), &old.map(texts).unwrap_or_default(), Within::Requirement)
}

/// The same in the texts of some fields. What their source holds already is
/// no error: its document may well build.
fn brought_in(new: &[(api::Field, &str)], old: &[(api::Field, &str)], within: Within) -> Vec<api::Problem> {
    let passage = |text: &str, l: &source::Lint| (l.message.clone(), text[l.span.clone()].to_string());
    let of = |text: &str| source::lint_in(text, within);
    let mut held: Vec<_> = old.iter().flat_map(|(_, text)| of(text).into_iter().map(|l| passage(text, &l))).collect();
    let mut out = Vec::new();
    for (field, text) in new {
        for l in of(text) {
            let before = held.iter().position(|h| *h == passage(text, &l)).map(|i| held.swap_remove(i)).is_some();
            let severity = if l.breaks && !before { api::Severity::Error } else { api::Severity::Breach };
            let (span, message) = match field {
                api::Field::Body => (Some(problems::units(text, l.span)), l.message),
                // The form points out no passage of the others.
                _ => (None, format!("{}, as in “{}”", l.message, word_at(text, l.span))),
            };
            out.push(api::Problem { severity, span, new: !before, ..problems::error(*field, message) });
        }
    }
    out
}

/// The drawings of a body, each with the line where it starts.
fn sketches_of(body: &str) -> Vec<api::Sketch> {
    let drawings = convert::drawings(body).into_iter();
    drawings.map(|d| api::Sketch { line: latex::line_at(body, d.span.start, 1), source: d.source }).collect()
}

/// The words that a passage of a text is part of.
fn word_at(text: &str, span: std::ops::Range<usize>) -> &str {
    let start = text[..span.start].rfind(char::is_whitespace).map_or(0, |i| i + 1);
    let end = text[span.end..].find(char::is_whitespace).map_or(text.len(), |i| span.end + i);
    text[start..end].trim_end_matches([',', ';', '.'])
}

/// Names an environment's text, whatever the versions of the artifacts it
/// cites: an update of a reference is no one's edit to lose.
fn stamp(text: &str) -> String {
    let digest = Sha256::digest(without_versions(text).as_bytes());
    digest[..12].iter().map(|b| format!("{b:02x}")).collect()
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

impl Config {
    /// The project file, or else where one is looked for first, and the
    /// directory that it marks.
    fn find(root: &Path) -> (PathBuf, String) {
        match reqman_ops::Workspace::open(root, None) {
            Ok(w) => (w.spec_path().join(format::PROJECT_FILE), w.spec_dir),
            Err(_) => (root.join(format::PROJECT_FILE), String::new()),
        }
    }

    fn read(root: &Path, main: &str) -> Result<Config, String> {
        let documents = documents(root, main);
        let (file, converted) = Config::find(root);
        let wrong = |e: String| format!("{}: {e}", named(&file, root));
        let text = match std::fs::read_to_string(within(root, &named(&file, root))?) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(wrong(e.to_string())),
        };
        let mut project = format::parse_project(text.as_deref().unwrap_or_default()).map_err(wrong)?;
        project.source.exclude.extend(documents.iter().cloned());
        Ok(Config {
            file,
            text,
            options: Options {
                project_id: project.project.id.clone(),
                exclude: documents,
                keep_labels: true,
                ..Default::default()
            },
            main_branches: project.project.main_branches(),
            roles: project.types.into_iter().map(|t| (t.prefix, t.role)).collect(),
            rules: project.rules,
            source: project.source,
            agents: project.agents,
            converted,
        })
    }

    fn import(&self, main: &str, read: &dyn Fn(&str) -> Result<String, String>) -> Result<Imported, String> {
        let mut imported = reqman_import::import(main, read, &self.options)?;
        let project = &mut imported.state.project;
        for t in &mut project.types {
            t.role = self.roles.get(&t.prefix).copied().unwrap_or(t.role);
        }
        project.rules = self.rules.clone();
        project.source = self.source.clone();
        project.agents = self.agents.clone();
        Ok(imported)
    }
}

/// The paths of the documents, whose identifiers are no citations in code: the
/// directory of the main file, or, where that is the root, what LaTeX and the
/// toolchain read and write there.
fn documents(root: &Path, main: &str) -> Vec<String> {
    const WRITTEN: [&str; 9] = ["-*.csv", "-*.json", ".html", ".aux", ".fdb_latexmk", ".fls", ".log", ".out", ".toc"];
    if let Some((dir, _)) = main.rsplit_once('/') {
        return vec![format!("{dir}/")];
    }
    let job = main.trim_end_matches(".tex");
    let mut out = vec!["**/*.tex".to_string(), "**/*.sty".to_string()];
    out.extend(WRITTEN.iter().map(|end| format!("{job}{end}")));
    let text = source::mask_comments(&text_of(root, main).unwrap_or_default());
    let dir = text.split_once("\\reqmanoutdir{").and_then(|(_, t)| t.split_once('}')).map(|(dir, _)| dir.trim());
    out.extend(dir.filter(|d| !d.is_empty()).map(|d| format!("{}/", d.trim_end_matches('/'))));
    out
}

/// Whether a LaTeX file is the main file of a specification: a document
/// that declares its types.
fn declares_types(text: &str) -> bool {
    let text = source::mask_comments(text);
    text.contains("\\begin{document}") && text.contains("\\reqmantype")
}

/// The main file of each specification: one that declares its types. The
/// first is the nearest to the root.
fn find_mains(root: &Path, files: &[String]) -> Vec<String> {
    let mut mains: Vec<&String> = files
        .iter()
        .filter(|f| f.ends_with(".tex"))
        .filter(|f| declares_types(&text_of(root, f).unwrap_or_default()))
        .collect();
    mains.sort_by_key(|f| (f.matches('/').count(), f.to_string()));
    mains.into_iter().cloned().collect()
}

/// The files under a directory that is in no repository. As Git does, it
/// follows no link to a directory, and it leaves out one that leads elsewhere.
fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        let (Ok(kind), Some(file)) = (e.file_type(), under(&path, root)) else { continue };
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        if kind.is_dir() {
            walk(&path, root, out);
        } else if kind.is_file() || kind.is_symlink() && within(root, &file).is_ok_and(|at| at.is_file()) {
            out.push(file);
        }
    }
}

/// The text of a file of the project, by its path from the root. A name that
/// leads out of it, itself or through a link, is not followed.
fn text_of(root: &Path, path: &str) -> Result<String, String> {
    std::fs::read_to_string(within(root, path)?).map_err(|e| format!("{path}: {e}"))
}

fn seen(root: &Path, paths: impl Iterator<Item = String>) -> Seen {
    paths
        .map(|p| {
            // What Git keeps is no file of the project, but tells when its
            // state changes.
            let place = if p.starts_with(".git/") { Some(root.join(&p)) } else { within(root, &p).ok() };
            let stands = place.and_then(|place| std::fs::metadata(place).ok());
            (p, stands.and_then(|m| Some((m.modified().ok()?, m.len()))))
        })
        .collect()
}

/// The environments of the files, by their artifacts' keys.
fn locate(files: &Files) -> Result<HashMap<Key, (String, Found)>, String> {
    let mut out = HashMap::new();
    for (path, text) in files {
        for f in source::find(text).map_err(|e| format!("{path}, {e}"))? {
            let id = Ident::parse(&f.parts.id).map_err(|e| format!("{path}, line {}: {}: {e}", f.line, f.parts.id))?;
            out.insert(id.key, (path.clone(), f));
        }
    }
    Ok(out)
}

/// Where a specification is on this machine.
struct Site {
    root: PathBuf,
    repo: Option<Repo>,
    /// Its main file, from the root.
    main: String,
    /// The main files of the other specifications found with it.
    others: Vec<PathBuf>,
}

/// A path from the root as Git writes it (`docs/main.tex`), with the separators
/// of this system. `join` keeps its `/`, and on Windows the user would read
/// `D:\spec\docs/main.tex`.
fn native(path: &str) -> PathBuf {
    Path::new(path).components().collect()
}

/// The other way round: a path under the root, as Git writes it. So does
/// every message name a file, on each system.
fn under(path: &Path, root: &Path) -> Option<String> {
    Some(path.strip_prefix(root).ok()?.to_string_lossy().replace('\\', "/"))
}

/// A file as a message names it, which may lie elsewhere.
fn named(file: &Path, root: &Path) -> String {
    under(file, root).unwrap_or_else(|| file.display().to_string())
}

/// The repository that holds `dir`, with its root.
fn repo_of(dir: &Path) -> Option<(PathBuf, Repo)> {
    Repo::discover(dir).ok().map(|r| (r.root.clone(), r))
}

/// Where specifications are looked for from `start`: the repository around
/// it, or else `start` itself. With the main files found there, the nearest
/// to the root first.
fn surroundings(start: &Path) -> Result<(PathBuf, Vec<String>), String> {
    let start = real(start)?;
    let (around, repo) = repo_of(&start).map_or((start, None), |(root, r)| (root, Some(r)));
    let mains = find_mains(&around, &list(&repo, &around)?);
    Ok((around, mains))
}

/// Where to look for a specification that the user names by its main file, or
/// by a directory, or not at all, and its main file if they named that.
pub fn place(path: Option<&Path>) -> Result<(PathBuf, Option<PathBuf>), String> {
    Ok(match path.map(real).transpose()? {
        Some(p) if p.is_dir() => (p, None),
        main => (PathBuf::from("."), main),
    })
}

/// Whether `dir` is a directory where no specification is found: neither in
/// it nor in the repository around it. One may be started there.
pub fn holds_none(dir: &Path) -> bool {
    real(dir).is_ok_and(|dir| dir.is_dir() && surroundings(&dir).is_ok_and(|(_, mains)| mains.is_empty()))
}

impl Site {
    /// The specification whose main file is `main`, or else the first one
    /// found in the repository around `start`, or under `start`.
    fn find(start: &Path, main: Option<&Path>) -> Result<Site, String> {
        let start = real(start)?;
        let (main, around, others) = match main {
            Some(m) => {
                let main = real(&start.join(m))?;
                let text = std::fs::read_to_string(&main).map_err(|e| format!("{}: {e}", main.display()))?;
                if !declares_types(&text) {
                    return Err(format!(
                        "{} is no specification's main file: it declares no types of artifact with \\reqmantype",
                        main.display()
                    ));
                }
                let around = main.parent().unwrap_or(&start).to_path_buf();
                (main, around, Vec::new())
            }
            None => {
                let (around, mains) = surroundings(&start)?;
                let mut mains = mains.into_iter().map(|m| around.join(native(&m)));
                let main = mains.next().ok_or_else(|| {
                    format!(
                        "no LaTeX file under {} declares the types of a specification with \\reqmantype: name its main file",
                        around.display()
                    )
                })?;
                let others = mains.collect();
                (real(&main)?, around, others)
            }
        };
        // A directory may hold several repositories. Only the specification's
        // own knows its earlier versions.
        let (root, repo) = main.parent().and_then(repo_of).map_or((around, None), |(root, r)| (root, Some(r)));
        let main = under(&main, &root).ok_or_else(|| format!("{} is not under {}", main.display(), root.display()))?;
        Ok(Site { root, repo, main, others })
    }
}

/// The main file of the specification that `Session::open` would open.
pub fn main_file(start: &Path, main: Option<&Path>) -> Result<PathBuf, String> {
    Site::find(start, main).map(|s| s.root.join(native(&s.main)))
}

impl Session {
    /// Opens the specification whose main file is `main`, or else the first
    /// one found in the repository around `start`, or under `start`.
    pub fn open(start: &Path, main: Option<&Path>) -> Result<Session, String> {
        let Site { root, repo, main, others } = Site::find(start, main)?;
        let config = Config::read(&root, &main)?;
        let now = read(&root, &main, &config, repo.as_ref())?;
        let mut session = Session {
            root,
            main,
            others,
            repo,
            config,
            base: None,
            lacking: None,
            now,
            seen: Seen::new(),
            revision: 1,
            trouble: None,
            refused: None,
            user: None,
            undo: Vec::new(),
            redo: Vec::new(),
            desktop: None,
            build: None,
        };
        session.settle();
        Ok(session)
    }

    /// Says whom it works for until the next call, where several people share
    /// it: each undoes their own edits.
    pub fn work_for(&mut self, user: Option<api::User>) {
        self.user = user;
    }

    /// Says how far a build of the PDF has come, for the answers until the next
    /// call.
    pub fn is_built(&mut self, build: Option<api::Build>) {
        self.build = build;
    }

    // IMP-EDITOR.WINDOWED-01: satisfy FDS-EDIT.SWITCH-02 partial: step 1, the list in the index, for the machine's own user alone
    /// Says what the desktop client around the page offers: the index gives it
    /// to the user of this machine, and never to somebody signed in.
    pub fn in_window(&mut self, desktop: api::Desktop) {
        self.desktop = Some(desktop);
    }

    /// The last step that the user made, or had made.
    fn last(&self, steps: &[Step]) -> Option<usize> {
        steps.iter().rposition(|s| s.by.as_ref() == self.user.as_ref().map(|u| &u.name))
    }

    pub fn title(&self) -> &str {
        &self.now.state().project.project.name
    }

    pub fn main(&self) -> &str {
        &self.main
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The main file's path, as this system writes it.
    pub fn main_path(&self) -> PathBuf {
        self.root.join(native(&self.main))
    }

    /// The main files of the other specifications found with this one.
    pub fn others(&self) -> &[PathBuf] {
        &self.others
    }

    // IMP-EDITOR.NOREPO-01: satisfy FDS-ARCH.NOREPO-02 partial: steps 1, 3 and 4, and what the page is told in step 2
    /// Why nobody may edit the specification, if nobody may, and what to do
    /// about it.
    pub fn read_only(&self) -> Option<String> {
        if self.repo.is_none() {
            // Somebody signed in is not told where the files lie.
            let told = self.user.is_none();
            let mut said = format!("{NO_REPOSITORY} To edit it, open it from a clone of its repository");
            // `git init` keeps the settings and the hooks that a `.git` in the
            // root holds, and they may be a stranger's. Git would stop at one
            // nearer to the main file.
            let git = self.git_above();
            if !git.as_ref().is_some_and(|git| git.starts_with(&self.root)) {
                let place = format!("`{}`", self.root.display());
                said +=
                    &format!(", or run `git init` in {}", if told { &place } else { "the directory of the main file" });
            }
            said.push('.');
            let found = git.as_deref().and_then(Path::parent).map(Repo::discover);
            if let (true, Some(git), Some(Err(why))) = (told, git, found) {
                said += &format!(" `{}` is no repository that reqman can read: {why}", git.display());
            }
            return Some(said);
        }
        // IMP-EDITOR.LACKING-01: satisfy FDS-INTEROP.GITREAD-02 partial: the notice of the failures
        self.lacking
            .as_ref()
            .map(|why| format!("Edits take their versions from a base that Git cannot read here: {why}."))
    }

    /// Refuses an edit of a specification that nobody may edit, before
    /// anything of it is read or written.
    fn writable(&self) -> Answer<()> {
        self.read_only().map_or(Ok(()), |why| Err(refuse(why)))
    }

    /// The `.git` nearest to the main file, beside it or above.
    fn git_above(&self) -> Option<PathBuf> {
        self.main_path().parent()?.ancestors().map(|d| d.join(".git")).find(|g| g.symlink_metadata().is_ok())
    }

    /// The repository that holds the main file now, where there was none:
    /// somebody made one, as with `git init`. With the root and the main file
    /// that it gives the specification, as opening it again would.
    fn repository_since(&mut self) -> Option<(PathBuf, Repo, String)> {
        if self.repo.is_some() {
            return None;
        }
        let main = self.main_path();
        let dir = main.parent()?;
        // Git runs only for a directory of Git's that it has not refused yet.
        let git = self.git_above()?;
        let mark = (git.clone(), git.symlink_metadata().and_then(|m| m.modified()).ok());
        if self.refused.as_ref() == Some(&mark) {
            return None;
        }
        let found = repo_of(dir).and_then(|(root, repo)| {
            let main = under(&main, &root)?;
            Some((root, repo, main))
        });
        if found.is_none() {
            self.refused = Some(mark);
        }
        found
    }

    /// Finds the base again, checks against it, and notes where the files
    /// stand.
    fn settle(&mut self) {
        (self.base, self.lacking) = match self.find_base() {
            Ok(base) => (base, None),
            Err(why) => (None, Some(why)),
        };
        self.now.report = self.diagnose(self.now.state(), &self.now.citations);
        self.seen = seen(&self.root, self.watched().into_iter());
    }

    /// The files whose changes matter, by their paths from the root: the
    /// sources, the project file, and the logs of the branches that the base
    /// depends on.
    fn watched(&self) -> Vec<String> {
        let mut out: Vec<String> = self.now.files.keys().cloned().collect();
        out.push(named(&self.config.file, &self.root));
        // The file of external links, also before there is one.
        out.push(reqman_import::externals_file(&self.main));
        if self.repo.is_some() {
            out.push(".git/logs/HEAD".to_string());
            out.extend(self.main_lines().iter().map(|(branch, _)| format!(".git/logs/{branch}")));
        }
        if self.lacking.is_some() {
            // The first changes with each `git fetch`, and the second once
            // another command of Git's has fetched what it reads.
            out.extend([".git/FETCH_HEAD", ".git/objects/pack"].map(String::from));
        }
        out
    }

    /// The branches that may hold the main line, the likeliest first, by
    /// reference and by name.
    fn main_lines(&self) -> Vec<(String, String)> {
        let names = &self.config.main_branches;
        let remote = names.iter().map(|b| (format!("refs/remotes/origin/{b}"), format!("origin/{b}")));
        remote.chain(names.iter().map(|b| (format!("refs/heads/{b}"), b.to_string()))).collect()
    }

    // IMP-EDITOR.CHANGEBASE-01: satisfy FDS-VIEW.CHANGEBASE-01 partial: steps 1 and 2, the main line, the base, and the work compared with it
    /// The base, if there is one: none before the first commit, nor where the
    /// base holds no specification that can be read. An error says that Git
    /// lacks a part of it here.
    fn find_base(&self) -> Result<Option<Base>, String> {
        let Some(repo) = &self.repo else { return Ok(None) };
        let line = self.main_lines().into_iter().find(|(r, _)| repo.exists(r));
        let name = line.as_ref().map_or("HEAD", |(r, _)| r.as_str());
        let (Ok(commit), Ok(head)) = (repo.merge_base("HEAD", name), repo.rev_parse("HEAD")) else { return Ok(None) };
        let tree = repo.tree(&commit)?;
        // The import takes a file that it cannot read for one that is not
        // there.
        let lacking = RefCell::new(None);
        let read = |path: &str| -> Result<String, String> {
            let id = tree.get(path).ok_or_else(|| format!("{path} is not in {commit}"))?;
            let text = repo.contents(&[id]).inspect_err(|e| {
                lacking.replace(Some(e.clone()));
            })?;
            Ok(String::from_utf8_lossy(&text.concat()).into_owned())
        };
        let imported = self.config.import(&self.main, &read);
        if let Some(why) = lacking.into_inner() {
            return Err(why);
        }
        let Ok(Imported { state, .. }) = imported else { return Ok(None) };
        let short = |c: &str| c[..c.len().min(7)].to_string();
        let shown = api::Base {
            at: short(&commit),
            branch: repo.branch(),
            head: short(&head),
            ahead: repo.count(&format!("{commit}..HEAD")).unwrap_or(0),
            behind: line.as_ref().map_or(0, |(r, _)| repo.count(&format!("{commit}..{r}")).unwrap_or(0)),
            line: line.map(|(_, label)| label),
        };
        Ok(Some(Base { shown, state }))
    }

    /// Every check of a state, and its comparison with the base.
    fn diagnose(&self, state: &State, citations: &[Citation]) -> Vec<Diagnostic> {
        let format = self.strangers(state);
        let report: Report =
            check::check(&Input { state, label: "the sources".to_string(), format: &format, citations, marks: &[] });
        let mut out = report.diagnostics;
        if let Some(base) = &self.base {
            out.extend(check::compare(&base.state, state, &Default::default()));
        }
        // The file of external links lies beside the main file.
        for d in &mut out {
            if let Place::SpecFile { file, .. } = &mut d.place
                && file == format::EXTERNALS_FILE
            {
                *file = reqman_import::externals_file(&self.main);
            }
        }
        out
    }

    /// The types to which the project file gives a role, and which the main
    /// file does not declare.
    fn strangers(&self, state: &State) -> Vec<Diagnostic> {
        let file = named(&self.config.file, &self.root);
        let unknown = self.config.roles.keys().filter(|prefix| !state.project.declares(prefix));
        unknown
            .filter_map(|prefix| {
                let message = format!("gives a role to the type {prefix}, which {} does not declare", self.main);
                let place = Place::SpecFile { file: file.clone(), line: None };
                Diagnostic::new(&state.project, "format.schema", place, prefix, message)
            })
            .collect()
    }

    /// Reads the files again if another program changed them. Says whether
    /// what they say is new.
    pub fn refresh(&mut self) -> bool {
        if let Some((root, repo, main)) = self.repository_since() {
            if root != self.root {
                // The steps name the files from the root.
                self.undo.clear();
                self.redo.clear();
            }
            (self.root, self.repo, self.main) = (root, Some(repo), main);
            self.reload();
            // Edits are offered now, whatever the files say.
            self.revision += 1;
            return true;
        }
        let now = seen(&self.root, self.seen.keys().cloned());
        if now == self.seen {
            return false;
        }
        self.reload()
    }

    /// Reads everything again, the project file and the code's citations
    /// included.
    pub fn reload(&mut self) -> bool {
        let before = self.trouble.take();
        let config = Config::read(&self.root, &self.main);
        let now = config.and_then(|c| Ok((read(&self.root, &self.main, &c, self.repo.as_ref())?, c)));
        match now {
            Ok((now, config)) => {
                let same = now.files == self.now.files
                    && now.citations == self.now.citations
                    && config.text == self.config.text;
                let base = self.base.as_ref().map(|b| b.shown.clone());
                self.now = now;
                self.config = config;
                self.settle();
                if same && before.is_none() && base == self.base.as_ref().map(|b| b.shown.clone()) {
                    return false;
                }
            }
            Err(e) => {
                self.config.file = Config::find(&self.root).0;
                self.seen = seen(&self.root, self.watched().into_iter());
                let same = before.as_ref() == Some(&e);
                self.trouble = Some(e);
                if same {
                    return false;
                }
            }
        }
        self.revision += 1;
        true
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// What tells a page whether its index is this one.
    pub fn now(&self) -> api::Now {
        api::Now { revision: self.revision, user: self.user.clone(), pdf: self.pdf(), build: self.build.clone() }
    }

    /// The PDF that LaTeX made of the specification, if there is one, and
    /// whether it is as new as the files are.
    fn pdf(&self) -> Option<api::Pdf> {
        let written = |f: &String| self.seen.get(f).copied().flatten().map(|(at, _)| at);
        pdf::look(&self.main_path(), self.now.files.keys().filter_map(written).max())
    }

    pub fn trouble(&self) -> Option<&str> {
        self.trouble.as_deref()
    }

    /// The index of the specification.
    pub fn spec(&self) -> api::Spec {
        let st = self.now.state();
        let mut by_artifact: HashMap<String, Vec<api::Problem>> = HashMap::new();
        let mut others = Vec::new();
        for d in &self.now.report {
            let parts = problems::artifact_of(d).and_then(|k| Some((k.clone(), &self.now.found.get(&k)?.1.parts)));
            match parts {
                Some((key, parts)) => {
                    by_artifact.entry(key.to_string()).or_default().push(problems::of(d, Placed::In(parts), st))
                }
                None => others.push(problems::of(d, Placed::Elsewhere, st)),
            }
        }
        let mut affected: HashMap<Key, Vec<String>> = HashMap::new();
        let mut removed = Vec::new();
        let renames = self.base.as_ref().map(|b| edits::Renames::between(&b.state, st)).unwrap_or_default();
        if let Some(base) = &self.base {
            let alterations = marks::alterations(&base.state, st);
            let altered: BTreeSet<&Key> =
                alterations.iter().filter(|a| a.kind == AlterationKind::Altered).map(|a| &a.before.key).collect();
            for a in &alterations {
                let what = match (a.kind, &a.after) {
                    (AlterationKind::Altered, Some(after)) => format!("{after} changed"),
                    (AlterationKind::Deprecated, Some(after)) => format!("{after} was deprecated"),
                    _ => format!("{} was removed", a.before),
                };
                if a.kind == AlterationKind::Removed {
                    let title = base.state.get(&a.before.key).map(|x| x.title.clone()).unwrap_or_default();
                    removed.push(api::Named { id: a.before.to_string(), title });
                }
                for (dep, _) in base.state.dependents(&a.before.key) {
                    let now = st.get(renames.of(&dep)).filter(|d| !d.is_deprecated());
                    if let Some(now) = now.filter(|_| !altered.contains(&dep)) {
                        affected.entry(now.key().clone()).or_default().push(what.clone());
                    }
                }
            }
        }
        let mut cited: HashMap<&Key, usize> = HashMap::new();
        for c in &self.now.citations {
            *cited.entry(&c.cited.key).or_default() += 1;
        }
        let unmet: BTreeSet<(&Key, usize)> = self.unmet(st);
        let artifacts = st
            .artifacts_in_order()
            .into_iter()
            .map(|a| {
                let key = a.key();
                let place = self.now.imported.artifact_places.get(key);
                api::Artifact {
                    key: key.to_string(),
                    id: a.id.to_string(),
                    prefix: key.prefix.clone(),
                    domain: key.domain().to_string(),
                    title: a.title.clone(),
                    status: a.status.name().to_string(),
                    stereotype: st.stereotype_of(a),
                    section: st.section_of(key).map(|s| s.name.clone()).unwrap_or_default(),
                    file: place.map(|p| p.file.clone()).unwrap_or_default(),
                    line: place.map(|p| p.line).unwrap_or_default(),
                    links: a
                        .relationships
                        .iter()
                        .map(|r| api::Link {
                            kind: r.kind.name().to_string(),
                            to: r.target.key.to_string(),
                            id: r.target.to_string(),
                        })
                        .collect(),
                    obligations: a
                        .obligations
                        .iter()
                        .enumerate()
                        .map(|(i, o)| api::Obligation {
                            kind: o.kind.clone(),
                            target: o.target.to_string(),
                            of_type: matches!(o.target, ObTarget::Type(_)),
                            note: o.note.clone(),
                            met: !unmet.contains(&(key, i)),
                        })
                        .collect(),
                    terminal: a.terminal.clone(),
                    text: text::plain(&a.body, &self.now.imported.labels),
                    change: self.change(key, &renames),
                    affected_by: affected.remove(key).unwrap_or_default(),
                    problems: by_artifact.remove(&key.to_string()).unwrap_or_default(),
                    citations: cited.get(key).copied().unwrap_or_default(),
                    formerly: a.formerly.iter().map(Key::to_string).collect(),
                }
            })
            .collect();

        let sections = st
            .sections_in_order()
            .into_iter()
            .filter(|(_, s)| s.name != "index")
            .map(|(depth, s)| {
                let children = st.children(&s.name);
                api::SectionInfo {
                    name: s.name.clone(),
                    title: s.title.clone(),
                    depth,
                    artifacts: children
                        .iter()
                        .filter_map(|p| match p {
                            Placement::Artifact(k) => Some(k.to_string()),
                            _ => None,
                        })
                        .collect(),
                    prose: text::blocks(&s.body).iter().filter(|b| !b.trim().is_empty()).count() > children.len(),
                }
            })
            .collect();
        api::Spec {
            revision: self.revision,
            title: self.title().to_string(),
            main: self.main.clone(),
            root: match self.user {
                None => self.root.to_string_lossy().into_owned(),
                // Their own machines do not have this directory.
                Some(_) => String::new(),
            },
            user: self.user.clone(),
            base: self.base.as_ref().map(|b| b.shown.clone()),
            trouble: self.trouble.clone(),
            read_only: self.read_only(),
            types: st
                .project
                .types
                .iter()
                .map(|t| api::TypeInfo {
                    prefix: t.prefix.clone(),
                    name: t.description.split(':').next().unwrap_or(&t.prefix).trim().to_string(),
                    description: t.description.clone(),
                    stereotype: t.stereotype.clone(),
                    role: t.role.name().to_string(),
                    terminal: t.terminal,
                })
                .collect(),
            kinds: RelKind::ALL
                .iter()
                .map(|k| api::KindInfo {
                    name: k.name().to_string(),
                    outgoing: k.outgoing_label().to_string(),
                    incoming: k.incoming_label().to_string(),
                })
                .collect(),
            statuses: Status::ALL.iter().map(|s| s.name().to_string()).collect(),
            stereotypes: self.stereotypes().into_iter().collect(),
            packages: reqman_import::latex::packages(&self.now.files[&self.main]),
            title_limit: st.project.rules.title_limit,
            sections,
            artifacts,
            removed,
            problems: others,
            undo: self.last(&self.undo).map(|i| self.undo[i].label.clone()),
            redo: self.last(&self.redo).map(|i| self.redo[i].label.clone()),
            pdf: self.pdf(),
            build: self.build.clone(),
            desktop: self.desktop.clone().filter(|_| self.user.is_none()),
            help: help::contents(),
        }
    }

    /// Those of its types and of its artifacts.
    fn stereotypes(&self) -> BTreeSet<String> {
        let st = self.now.state();
        let used = st.artifacts.values().map(|a| st.stereotype_of(a));
        st.project.types.iter().map(|t| t.stereotype.clone()).chain(used).collect()
    }

    /// The obligations that nothing meets yet, by artifact and position.
    fn unmet<'a>(&self, st: &'a State) -> BTreeSet<(&'a Key, usize)> {
        let mut markers: HashMap<Key, Vec<&Citation>> = HashMap::new();
        for c in self.now.citations.iter().filter(|c| c.marker.is_some()) {
            markers.entry(c.cited.key.clone()).or_default().push(c);
        }
        st.artifacts
            .iter()
            .flat_map(|(k, a)| a.obligations.iter().enumerate().map(move |(i, o)| (k, a, i, o)))
            .filter(|(_, a, _, o)| !check::obligation_met(st, &markers, a, o))
            .map(|(k, _, i, _)| (k, i))
            .collect()
    }

    /// What the change from the base does to an artifact. A rename is an
    /// edit, and alters neither the artifact nor those that refer to it
    /// (FRE-MODEL.RENAMED-01).
    fn change(&self, key: &Key, renames: &edits::Renames) -> api::Change {
        let Some(base) = &self.base else {
            return api::Change::None;
        };
        let st = self.now.state();
        let Some(now) = st.get(key) else {
            return api::Change::None;
        };
        match edits::earlier(&base.state, st, now) {
            None => api::Change::New,
            Some(b) if edits::altered(b, now, renames) => api::Change::Altered,
            Some(b) => {
                let links = |a: &Artifact, renames: &edits::Renames| -> Vec<String> {
                    let mut v: Vec<String> =
                        a.relationships.iter().map(|r| format!("{} {}", r.kind, renames.of(&r.target.key))).collect();
                    v.extend(a.obligations.iter().map(|o| {
                        let target = match &o.target {
                            ObTarget::Artifact(id) => renames.of(&id.key).to_string(),
                            ObTarget::Type(prefix) => prefix.clone(),
                        };
                        format!("{} {target} {:?}", o.kind, o.note)
                    }));
                    v.push(format!("{:?} {:?} {}", a.terminal, a.stereotype, a.status));
                    v
                };
                let same = b.key() == now.key() && links(b, renames) == links(now, &edits::Renames::default());
                if same { api::Change::None } else { api::Change::Edited }
            }
        }
    }

    /// An artifact as its source writes it, and as readers see it.
    pub fn document(&self, key: &str) -> Answer<api::Document> {
        let key = parse_key(key)?;
        let gone = || refuse(format!("the specification no longer holds {key}"));
        let (path, found) = self.now.found.get(&key).ok_or_else(gone)?;
        let st = self.now.state();
        let a = st.get(&key).ok_or_else(gone)?;
        let before = self.base.as_ref().and_then(|b| {
            let earlier = edits::earlier(&b.state, st, a)?;
            Some((earlier, edits::Renames::between(&b.state, st)))
        });
        let words = |a: &Artifact| format!("{}\n\n{}", a.title, text::plain(&a.body, &self.now.imported.labels));
        Ok(api::Document {
            key: key.to_string(),
            draft: draft_of(&key, &found.parts),
            stamp: stamp(&self.now.files[path][found.span.clone()]),
            html: text::html(&a.body, &Home::Artifact(key.clone()), &self.now.imported),
            citations: self.now.citations.iter().filter(|c| c.cited.key == key).map(citation).collect(),
            externals: st
                .externals_of(&key)
                .into_iter()
                .map(|(row, into)| external(row, into, &reqman_import::externals_file(&self.main)))
                .collect(),
            difference: before.filter(|(b, renames)| edits::altered(b, a, renames)).map(|(b, _)| api::Difference {
                from: b.id.to_string(),
                html: problems::difference(&words(b), &words(a)),
            }),
        })
    }

    /// What a draft would do, were it saved now.
    pub fn check(&self, draft: &api::Draft) -> Answer<api::Checked> {
        self.writable()?;
        let mut checked = match &draft.within {
            Some(at) => self.check_own(draft, at)?,
            None => self.check_artifact(draft)?,
        };
        // The checks read the body without the blanks around it, and the form
        // shows it with them.
        let blanks = &draft.body[..draft.body.len() - draft.body.trim_start().len()];
        let by = blanks.encode_utf16().count();
        for p in checked.problems.iter_mut().filter(|p| p.field == api::Field::Body) {
            p.span = p.span.map(|(from, to)| (from + by, to + by));
        }
        Ok(checked)
    }

    fn check_artifact(&self, draft: &api::Draft) -> Answer<api::Checked> {
        let key = draft.key.as_deref().map(parse_key).transpose()?;
        let old = match &key {
            Some(k) => {
                Some(self.now.found.get(k).ok_or_else(|| refuse(format!("the specification no longer holds {k}")))?)
            }
            None => None,
        };
        let old = old.map(|(path, found)| (path.as_str(), found));
        let sketches = sketches_of(&draft.body);
        let applied = match self.apply(draft, key.as_ref(), old)? {
            Ok(a) => a,
            Err(errors) => {
                let reads = errors.iter().all(|e| e.field != api::Field::Body);
                return Ok(api::Checked {
                    id: old.map(|(_, f)| f.parts.id.clone()).unwrap_or_default(),
                    html: reads.then(|| self.read_alone(draft, key.as_ref(), old)).flatten(),
                    problems: errors,
                    sketches,
                    ..Default::default()
                });
            }
        };
        let st = &applied.imported.state;
        let html = applied.html();
        let (new, settled) = problems::compare(&self.now.report, &applied.report);
        let (mut here, mut elsewhere): (Vec<_>, Vec<_>) =
            applied.warnings.into_iter().partition(|p| p.spot == api::Spot::Here);
        let parts = self.parts_of(draft, old.map(|(_, f)| &f.parts)).0;
        for (d, new) in applied.report.iter().zip(new) {
            if problems::concerns(d, &applied.ident.key) {
                here.push(api::Problem { new, ..problems::of(d, Placed::Of(&applied.ident.key, &parts), st) });
            } else if new {
                elsewhere.push(api::Problem { new, ..problems::of(d, Placed::Elsewhere, st) });
            }
        }
        here.sort_by_key(|p| p.severity);
        elsewhere.sort_by_key(|p| p.severity);
        Ok(api::Checked {
            html,
            id: applied.ident.to_string(),
            problems: here,
            elsewhere,
            settled,
            references: applied.references,
            files: applied.referring,
            sketches,
        })
    }

    /// How the text of a draft reads that cannot be written yet because of its
    /// other fields.
    fn read_alone(&self, draft: &api::Draft, key: Option<&Key>, old: Option<(&str, &Found)>) -> Option<String> {
        let mut alone = match (key, old) {
            (Some(key), Some((_, found))) => draft_of(key, &found.parts),
            // It takes the place of the new artifact, under a name that none has.
            _ => api::Draft {
                prefix: self.now.state().project.types.first()?.prefix.clone(),
                subid: "READ.ALONE".to_string(),
                title: api::Words { text: "New".to_string(), latex: false },
                status: "draft".to_string(),
                // Its text reads the same wherever it goes.
                place: self.now.imported.section_places.keys().next().cloned().map(api::Place::In),
                ..Default::default()
            },
        };
        alone.body = draft.body.clone();
        self.apply(&alone, key, old).ok()?.ok()?.html()
    }

    /// Whether the specification has any drawing.
    pub fn draws(&self) -> bool {
        !self.now.drawings.is_empty()
    }

    /// Whether it has this one, given its LaTeX without comments.
    pub fn has_drawing(&self, source: &str) -> bool {
        self.now.drawings.contains(source)
    }

    /// What LaTeX needs of the document to draw one of its drawings, which
    /// stands in this artifact.
    pub fn drawn_in(&self, key: Option<&str>, source: &str) -> drawing::Document {
        let main = &self.now.files[&self.main];
        let end = source::mask_comments(main).find("\\begin{document}").unwrap_or(main.len());
        let found = key.and_then(|k| self.now.found.get(&Key::parse(k).ok()?));
        drawing::Document {
            preamble: main[..end].to_string(),
            project: self.project(),
            names: found.map(|(_, f)| (f.parts.id.clone(), f.parts.title.clone())),
            overview: self.pictures(source, found.map(|(_, f)| f.parts.id.as_str())),
        }
    }

    /// The files that LaTeX has of the specification. Whether somebody answers
    /// for its macros, the server knows.
    fn project(&self) -> Project {
        Project {
            root: self.root.clone(),
            directory: self.main_path().parent().unwrap_or(&self.root).to_path_buf(),
            packages: self.now.packages.clone(),
            ..Default::default()
        }
    }

    /// What the toolchain's own pictures in a drawing show, whose cards give
    /// titles as the sources write them.
    fn pictures(&self, source: &str, id: Option<&str>) -> Option<Overview> {
        let st = self.now.state();
        // Counted only where there is a card to draw.
        let unmet = OnceCell::new();
        let card = |a: &reqman_core::model::Artifact| {
            let unmet = unmet.get_or_init(|| self.unmet(st));
            let own = |i| unmet.contains(&(a.key(), i));
            overview::Card {
                title: self.now.found.get(a.key()).map_or_else(|| a.title.clone(), |(_, f)| f.parts.title.clone()),
                met: (!a.obligations.is_empty()).then(|| !(0..a.obligations.len()).any(own)),
                stereotype: st.stereotype_of(a),
            }
        };
        Overview::drawn(source, id, st, &card)
    }

    /// A text whose references follow the artifacts that they name, also those
    /// that took another version while the draft was open.
    fn follow(&self, text: &str) -> String {
        let st = self.now.state();
        let successor = |id: &Ident| {
            st.holder(&id.key).map(|a| a.id.clone()).filter(|now| now.key != id.key || id.version < now.version)
        };
        source::rename(text, &successor).0
    }

    /// The parts that a draft gives an artifact, with what stands in the way
    /// of writing them.
    fn parts_of(&self, draft: &api::Draft, old: Option<&Parts>) -> (Parts, Vec<api::Problem>) {
        use api::Field;
        let st = self.now.state();
        let mut errors = Vec::new();
        let mut error = |field: Field, message: String| errors.push(problems::error(field, message));
        let follow = |text: &str| self.follow(text);
        // What the source says already keeps no edit from being saved.
        let held = |parts: &Parts, kind: &str| {
            let kinds = parts.statements.iter().filter_map(|s| match s {
                Statement::Cover { kind, .. } | Statement::Expect { kind, .. } => Some(kind),
                _ => None,
            });
            kinds.into_iter().any(|k| k == kind)
        };
        let short = |w: &api::Words, field: Field, error: &mut dyn FnMut(Field, String)| -> String {
            let text = in_latex(w);
            if source::mask_comments(&text) != text {
                error(field, "write `\\%` for a percent sign: alone, `%` hides the rest of the line".into());
            }
            follow(&text)
        };

        if draft.title.text.trim().is_empty() {
            error(Field::Title, "give the artifact a title".into());
        }
        let title = match old {
            Some(o) if words(&o.title) == draft.title => o.title.clone(),
            _ => short(&draft.title, Field::Title, &mut error),
        };
        if Status::parse(&draft.status).is_none() {
            error(Field::Status, format!("“{}” is no status", draft.status));
        }
        let stereotype = draft.stereotype.trim();
        if !stereotype.is_empty()
            && old.is_none_or(|o| o.stereotype != stereotype)
            && !self.stereotypes().contains(stereotype)
        {
            error(Field::Whole, format!("“{stereotype}” is no stereotype of this specification"));
        }
        let mut statements = Vec::new();
        for (i, r) in draft.relationships.iter().enumerate() {
            let field = Field::Relationship(i);
            if r.id.trim().is_empty() {
                error(field, "choose the artifact that the relationship points at".into());
            } else if let Err(e) = Ident::parse(r.id.trim()) {
                error(field, format!("{}: {e}", r.id.trim()));
            } else if RelKind::parse(&r.kind).is_none() {
                error(field, format!("“{}” is no kind of relationship", r.kind));
            }
            statements.push(Statement::Relationship { kind: r.kind.clone(), target: follow(r.id.trim()) });
        }
        for (i, o) in draft.obligations.iter().enumerate() {
            let field = Field::Obligation(i);
            let target = o.target.trim();
            if RelKind::parse(&o.kind).is_none() && !old.is_some_and(|p| held(p, &o.kind)) {
                error(field, format!("“{}” is no kind of relationship", o.kind));
            }
            if o.of_type {
                let cover = Statement::Cover { kind: o.kind.clone(), prefix: target.to_string() };
                if !st.project.declares(target) && !old.is_some_and(|p| p.statements.contains(&cover)) {
                    error(field, "choose the type of the artifacts that would meet it".into());
                }
                statements.push(cover);
                continue;
            }
            if target.is_empty() {
                error(field, "name the artifact that would meet it".into());
            } else if let Err(e) = Ident::parse(target) {
                error(field, format!("{target}: {e}"));
            }
            let same = old.and_then(|p| {
                p.statements.iter().find_map(|s| match s {
                    Statement::Expect { note, .. } if words(note) == o.note => Some(note.clone()),
                    _ => None,
                })
            });
            statements.push(Statement::Expect {
                kind: o.kind.clone(),
                target: follow(target),
                note: same.unwrap_or_else(|| short(&o.note, field, &mut error)),
            });
        }
        if let Some(reason) = &draft.terminal {
            statements.push(Statement::Terminal { reason: short(reason, Field::Terminal, &mut error) });
        }
        let parts = Parts {
            id: String::new(),
            status: draft.status.clone(),
            stereotype: stereotype.to_string(),
            title,
            body: follow(draft.body.trim()),
            statements,
            formerly: old.map(|o| o.formerly.clone()).unwrap_or_default(),
        };
        errors.extend(stumbles(&parts, old).into_iter().filter(|p| p.severity == api::Severity::Error));
        (parts, errors)
    }

    /// Applies a draft in memory: the artifact's text, its version, and the
    /// references to it. The errors are those that keep the draft from being
    /// written.
    fn apply(
        &self,
        draft: &api::Draft,
        key: Option<&Key>,
        old: Option<(&str, &Found)>,
    ) -> Answer<Result<Applied, Vec<api::Problem>>> {
        let st = self.now.state();
        let (mut parts, mut errors) = self.parts_of(draft, old.map(|(_, f)| &f.parts));
        let wanted = format!("{}-{}", draft.prefix.trim(), draft.subid.trim());
        let wanted = match Key::parse(&wanted) {
            Ok(k) if Some(&k) != key && st.get(&k).is_some() => {
                errors.push(problems::error(api::Field::Identifier, format!("{k} exists already")));
                None
            }
            Ok(k) if Some(&k) != key && st.renamed(&k).is_some_and(|a| Some(a.key()) != key) => {
                let holder = st.renamed(&k).map(|a| a.id.to_string()).unwrap_or_default();
                errors.push(problems::error(
                    api::Field::Identifier,
                    format!("{k} is a former key of {holder}, and stays its own"),
                ));
                None
            }
            Ok(k) => Some(k),
            Err(_) if draft.subid.trim().is_empty() => {
                errors.push(problems::error(
                    api::Field::Identifier,
                    "name the artifact: its domain, a dot and a word, such as MODEL.HISTORY".into(),
                ));
                None
            }
            Err(e) => {
                errors.push(problems::error(api::Field::Identifier, format!("{wanted}: {e}")));
                None
            }
        };
        let place = match old {
            Some(_) => None,
            None => match self.place(draft.place.as_ref()) {
                Ok(place) => Some(place),
                Err(e) => {
                    errors.push(problems::error(api::Field::Place, e));
                    None
                }
            },
        };
        let (Some(wanted), true) = (wanted, errors.is_empty()) else {
            return Ok(Err(errors));
        };

        // The artifact's own text.
        let mut files = Files::new();
        let (home, current) = match (old, place) {
            (Some((path, found)), _) => {
                let id = Ident::parse(&found.parts.id).map_err(|e| refuse(format!("{}: {e}", found.parts.id)))?;
                parts.id = wanted.with_version(id.version).to_string();
                // A renamed artifact keeps the key that the base knows it by
                // (FRE-MODEL.FORMERKEY-02), and no longer the one it takes back.
                if wanted != id.key {
                    parts.formerly.retain(|k| *k != wanted.to_string());
                    let known = self.base.as_ref().is_none_or(|b| b.state.get(&id.key).is_some());
                    if known && !parts.formerly.contains(&id.key.to_string()) {
                        parts.formerly.push(id.key.to_string());
                    }
                }
                let text = source::rewrite(&self.now.files[path], found, &parts, &self.now.layout);
                files.insert(path.to_string(), text);
                (path.to_string(), id)
            }
            (None, Some((path, at))) => {
                let id = wanted.with_version(1);
                parts.id = id.to_string();
                let text = source::insert(&self.now.files[&path], at, &parts, &self.now.layout);
                files.insert(path.clone(), text);
                (path, id)
            }
            (None, None) => return Ok(Err(errors)),
        };
        let mut imported = self.import(&files)?;

        // Its version, and the references to it.
        let mut ident = wanted.with_version(current.version);
        if let Some(base) = &self.base
            && let Some((_, to)) =
                edits::versions(&base.state, &imported.state).into_iter().find(|(from, _)| from.key == wanted)
        {
            ident = to;
        }
        let was = (old.is_some() && ident != current).then(|| current.clone());
        let (mut references, mut referring) = (0, 0);
        if was.is_some() || ident.to_string() != parts.id {
            // After a rename, a reference to an earlier version follows too.
            let renamed = ident.key != current.key;
            let successor = |id: &Ident| {
                let stale = renamed && id.key == current.key && id.version < current.version;
                (*id == current || id.to_string() == parts.id || stale).then(|| ident.clone())
            };
            // A row of the file of external links that leads to the artifact
            // takes its new key alone, and keeps the version that it names
            // (FDS-INTEROP.EXTERNALS-01).
            let externals = reqman_import::externals_file(&self.main);
            let row = |end: format::End, id: &Ident| {
                let to = successor(id)?;
                match end {
                    format::End::Source => Some(to),
                    format::End::Target => Some(to.key.with_version(id.version)).filter(|to| to != id),
                }
            };
            for (path, text) in &self.now.files {
                let text = files.get(path).unwrap_or(text);
                let (renamed, n) = if *path == externals {
                    format::follow_externals(text, &row)
                } else {
                    source::rename(text, &successor)
                };
                if renamed != *text {
                    // The artifact's own identifier is no reference.
                    let n = n - usize::from(*path == home);
                    references += n;
                    referring += usize::from(n > 0);
                    files.insert(path.clone(), renamed);
                }
            }
            imported = self.import(&files)?;
        }
        files.retain(|p, t| self.now.files.get(p) != Some(t));
        let report = self.diagnose(&imported.state, &self.now.citations);

        let mut warnings = stumbles(&parts, old.map(|(_, f)| &f.parts));
        warnings.extend(self.doubts(&imported, &parts.body, &Home::Artifact(ident.key.clone())));
        Ok(Ok(Applied { files, imported, report, ident, was, references, referring, warnings }))
    }

    /// What an edit brings in that neither LaTeX's rules nor the checks tell:
    /// macros that reqman does not know, and references to labels that
    /// nothing sets. `body` is the text that it changed, which stands at
    /// `own`.
    fn doubts(&self, imported: &Imported, body: &str, own: &Home) -> Vec<api::Problem> {
        let mut warnings = Vec::new();
        for name in imported.unknown.difference(&self.now.imported.unknown) {
            let (what, passage) = match name.strip_prefix("environment ") {
                Some(env) => (format!("the environment `{env}`"), format!("{{{env}}}")),
                None => (format!("`{name}`"), name.clone()),
            };
            warnings.push(api::Problem {
                severity: api::Severity::Breach,
                span: body.find(&passage).map(|p| problems::units(body, p..p + passage.len())),
                new: true,
                ..problems::error(
                    api::Field::Body,
                    format!(
                        "reqman does not know {what}. Unless LaTeX does, the PDF will not build, and elsewhere \
                         readers see only the text it holds"
                    ),
                )
            });
        }
        for (label, homes) in &imported.missing {
            let before = self.now.imported.missing.get(label);
            for home in homes.iter().filter(|h| !before.is_some_and(|b| b.contains(h))) {
                let mut warning = problems::missing_label(label, home, &imported.state);
                if home == own {
                    (warning.place, warning.spot) = Default::default();
                    let named = [format!("{{{label}}}"), format!("[{label}]")];
                    let at = named.iter().find_map(|n| body.find(n).map(|p| p..p + n.len()));
                    warning.span = at.map(|r| problems::units(body, r));
                }
                warnings.push(warning);
            }
        }
        warnings
    }

    fn import(&self, changed: &Files) -> Answer<Imported> {
        let read = |path: &str| {
            changed
                .get(path)
                .or_else(|| self.now.files.get(path))
                .cloned()
                .ok_or_else(|| format!("{path}: no such file"))
        };
        self.config.import(&self.main, &read).map_err(refuse)
    }

    /// The file and the position that a place of the document stands for.
    fn place(&self, place: Option<&api::Place>) -> Result<(String, usize), String> {
        let beside = |key: &str| {
            let found = Key::parse(key).ok().and_then(|k| self.now.found.get(&k));
            found.ok_or_else(|| format!("the specification no longer holds {key}"))
        };
        match place {
            Some(api::Place::Before(key)) => {
                beside(key).map(|(path, found)| (path.clone(), arrange::before(&self.now.files[path], found)))
            }
            Some(api::Place::After(key)) => {
                beside(key).map(|(path, found)| (path.clone(), arrange::after(&self.now.files[path], found)))
            }
            Some(api::Place::In(name)) => {
                let heading = self.now.imported.section_places.get(name);
                let end = heading.and_then(|h| self.now.own.get(h)).map(|own| own.end.clone());
                end.ok_or_else(|| format!("the document no longer holds the section {name}"))
            }
            None => Err("choose the section that it goes to".to_string()),
        }
    }

    /// Refuses an edit while the files on the disk cannot be read, or where
    /// the artifact is no longer what the edit started from.
    fn ready(&mut self, key: Option<&Key>, from: &str) -> Answer<()> {
        self.refresh();
        self.writable()?;
        if let Some(t) = &self.trouble {
            return Err(refuse(format!("the files cannot be read as they are now: {t}")));
        }
        let Some(key) = key else { return Ok(()) };
        let document = self.document(&key.to_string())?;
        if document.stamp != from {
            return Err(api::Refusal {
                message: format!(
                    "{} changed in its file since you started to edit it",
                    document.draft.key.as_deref().unwrap_or_default()
                ),
                current: Some(Box::new(document)),
                ..Default::default()
            });
        }
        Ok(())
    }

    /// Writes a draft to the files.
    pub fn save(&mut self, save: &api::Save) -> Answer<api::Saved> {
        if let Some(at) = &save.draft.within {
            return self.save_own(save, at);
        }
        let key = save.draft.key.as_deref().map(parse_key).transpose()?;
        self.ready(key.as_ref(), &save.stamp)?;
        let old = key.as_ref().and_then(|k| self.now.found.get(k));
        let applied = match self.apply(&save.draft, key.as_ref(), old.map(|(p, f)| (p.as_str(), f)))? {
            Ok(a) => a,
            Err(errors) => return Err(refuse(errors.into_iter().map(|e| e.message).collect::<Vec<_>>().join("; "))),
        };
        let id = applied.ident.to_string();
        let (mut message, label) = match (&applied.was, old.is_some()) {
            (_, false) => (format!("Added {id}"), format!("the addition of {id}")),
            (Some(was), true) => (format!("Saved {id}, which was {was}"), format!("the edit that made {id}")),
            (None, true) => (format!("Saved {id}"), format!("the edit of {id}")),
        };
        if applied.references > 0 {
            message.push_str(&format!(
                ". {} in {} {}",
                plural(applied.references, "reference", "references"),
                plural(applied.referring, "file", "files"),
                if applied.references == 1 { "follows" } else { "follow" }
            ));
        }
        let key = applied.ident.key.to_string();
        if applied.files.is_empty() {
            return Ok(self.saved(&key, format!("{id} is as the files have it already."), false));
        }
        self.write(label, About::Artifact(key.clone()), applied.files)?;
        Ok(self.saved(&key, message + ".", true))
    }

    /// Takes an artifact out of the files, if nothing refers to it.
    pub fn delete(&mut self, delete: &api::Delete) -> Answer<api::Saved> {
        let key = parse_key(&delete.key)?;
        self.ready(Some(&key), &delete.stamp)?;
        let (path, found) = &self.now.found[&key];
        let mut text = self.now.files[path].clone();
        text = source::remove(&text, found);
        let files = Files::from([(path.clone(), text)]);
        let imported = self.import(&files)?;
        let report = self.diagnose(&imported.state, &self.now.citations);
        let (new, _) = problems::compare(&self.now.report, &report);
        let mut users: Vec<String> = report
            .iter()
            .zip(new)
            .filter(|(d, new)| {
                *new && matches!(d.rule.as_str(), "model.dangling" | "code.unknown-citation")
                    && d.words.starts_with(&format!("{key}-"))
            })
            .map(|(d, _)| problems::place(d))
            .collect();
        users.dedup();
        if !users.is_empty() {
            let more = users.len().saturating_sub(5);
            users.truncate(5);
            let rest = if more > 0 { format!(" and {more} more") } else { String::new() };
            return Err(refuse(format!(
                "{} is still referred to, by {}{rest}. Change them first, or give it the status “deprecated” instead.",
                found.parts.id,
                users.join(", ")
            )));
        }
        let (id, key) = (found.parts.id.clone(), key.to_string());
        self.write(format!("the deletion of {id}"), About::Artifact(key.clone()), files)?;
        Ok(self.saved(&key, format!("Deleted {id}."), true))
    }

    /// Moves an artifact to another place of the document. Its lines keep their
    /// bytes, and it its version.
    pub fn arrange(&mut self, to: &api::Move) -> Answer<api::Saved> {
        self.ready(None, "")?;
        let key = parse_key(&to.key)?;
        let Some((path, found)) = self.now.found.get(&key) else {
            return Err(refuse(format!("the specification no longer holds {key}")));
        };
        let (home, at) = self.place(Some(&to.to)).map_err(refuse)?;
        let (id, text) = (found.parts.id.clone(), &self.now.files[path]);
        let files = if home == *path {
            arrange::shift(text, found, at).map(|text| Files::from([(home, text)]))
        } else {
            let (without, with) = arrange::transfer(text, found, &self.now.files[&home], at);
            Some(Files::from([(path.clone(), without), (home, with)]))
        };
        let Some(files) = files else {
            return Ok(self.saved(&to.key, format!("{id} stands there already."), false));
        };
        let after = self.import(&files)?.state;
        let message = match (self.now.state().section_of(&key), after.section_of(&key)) {
            (Some(from), Some(to)) if from.name == to.name => format!("Moved {id} within “{}”.", to.title),
            (_, Some(to)) => format!("Moved {id} to “{}”.", to.title),
            (_, None) => format!("Moved {id}."),
        };
        self.write(format!("the move of {id}"), About::Artifact(to.key.clone()), files)?;
        Ok(self.saved(&to.key, message, true))
    }

    fn saved(&self, key: &str, message: String, undoable: bool) -> api::Saved {
        self.told(&About::Artifact(key.to_string()), true, message, undoable, Vec::new())
    }

    /// The answer to an edit, made or undone, and what it was about, if the
    /// specification still holds that.
    fn told(
        &self,
        about: &About,
        made: bool,
        message: String,
        undoable: bool,
        renamed: Vec<(String, String)>,
    ) -> api::Saved {
        let st = self.now.state();
        let (key, section) = match about {
            About::Artifact(key) => (Key::parse(key).is_ok_and(|k| st.get(&k).is_some()).then(|| key.clone()), None),
            About::Section { before, after } => (None, Some(if made { after } else { before }).cloned()),
        };
        let section = section.filter(|s| st.sections.contains_key(s));
        api::Saved { spec: self.spec(), key, section, renamed, message, undoable }
    }

    /// Writes files, and keeps what they said to undo it.
    fn write(&mut self, label: String, about: About, files: Files) -> Answer<()> {
        let before: Files = files.keys().map(|p| (p.clone(), self.now.files[p].clone())).collect();
        self.put(&before, &files)?;
        let by = self.user.as_ref().map(|u| u.name.clone());
        self.redo.retain(|s| s.by != by);
        self.keep(Step { by, label, about, before, after: files });
        self.read_back()
    }

    /// Keeps an edit that can be undone, in the place of the oldest one when
    /// there are too many.
    fn keep(&mut self, step: Step) {
        if self.undo.len() == STEPS {
            self.undo.remove(0);
        }
        self.undo.push(step);
    }

    fn read_back(&mut self) -> Answer<()> {
        self.reload();
        match &self.trouble {
            Some(t) => Err(refuse(format!("the files were written, but cannot be read back: {t}"))),
            None => Ok(()),
        }
    }

    /// Replaces texts on the disk, all of them or none. The lines of each
    /// file go on ending as they do there.
    fn put(&self, from: &Files, to: &Files) -> Answer<()> {
        let mut windows = BTreeSet::new();
        for (path, text) in from {
            let on_disk = text_of(&self.root, path).map_err(refuse)?;
            if source::ends_as_on_windows(&on_disk) {
                windows.insert(path);
            }
            if source::unified(on_disk) != *text {
                return Err(refuse(format!("{path} changed on the disk meanwhile")));
            }
        }
        let write = |path: &String, text: &str| {
            let file = within(&self.root, path).map_err(std::io::Error::other)?;
            if windows.contains(path) { replace(&file, &text.replace('\n', "\r\n")) } else { replace(&file, text) }
        };
        let mut done = Vec::new();
        for (path, text) in to {
            if let Err(e) = write(path, text) {
                for path in done {
                    let _ = write(path, &from[path]);
                }
                return Err(refuse(format!("{path}: {e}")));
            }
            done.push(path);
        }
        Ok(())
    }

    /// Undoes the user's last edit, or redoes the last one undone.
    pub fn step_back(&mut self, redo: bool) -> Answer<api::Saved> {
        self.refresh();
        self.writable()?;
        let Some(last) = self.last(if redo { &self.redo } else { &self.undo }) else {
            return Err(refuse(if redo { "nothing to redo" } else { "nothing to undo" }));
        };
        let step = if redo { self.redo.remove(last) } else { self.undo.remove(last) };
        let (from, to) = if redo { (&step.before, &step.after) } else { (&step.after, &step.before) };
        if let Err(e) = self.put(from, to) {
            return Err(refuse(format!(
                "{}, so this edit can no longer be {}",
                e.message,
                if redo { "redone" } else { "undone" }
            )));
        }
        let message = format!("{} {}.", if redo { "Redid" } else { "Undid" }, step.label);
        let about = step.about.clone();
        if redo {
            self.keep(step)
        } else {
            self.redo.push(step)
        };
        let renamed = self.renaming(Session::read_back)?;
        Ok(self.told(&about, redo, message, false, renamed))
    }
}

fn citation(c: &Citation) -> api::Citation {
    api::Citation {
        file: c.file.clone(),
        line: c.line,
        cited: c.cited.to_string(),
        marker: c.marker.as_ref().map(|m| format!("{} {}", m.id, m.rel.outgoing_label())),
        note: c.marker.as_ref().and_then(|m| m.note.clone()),
    }
}

/// A row of the file of external links, seen from the artifact at one of its
/// ends (FRE-VIEW.EXTERNAL-01). Only the address of a web page or a mail
/// address becomes a link.
fn external(row: &External, into: bool, file: &str) -> api::External {
    let kind = match RelKind::parse(row.kind.trim()) {
        Some(k) if into => k.incoming_label().to_string(),
        Some(k) => k.outgoing_label().to_string(),
        None => row.kind.trim().to_string(),
    };
    let address = row.address.trim();
    let followed = ["https://", "http://", "mailto:"].iter().any(|s| address.to_ascii_lowercase().starts_with(s));
    api::External {
        kind,
        other: row.other_end(into).to_string(),
        address: followed.then(|| address.to_string()),
        file: file.to_string(),
        line: row.line,
    }
}

/// A draft that says what the source says.
fn draft_of(key: &Key, parts: &Parts) -> api::Draft {
    let mut draft = api::Draft {
        key: Some(key.to_string()),
        prefix: key.prefix.clone(),
        subid: key.subid.clone(),
        title: words(&parts.title),
        status: if parts.status.is_empty() { "draft".to_string() } else { parts.status.clone() },
        stereotype: parts.stereotype.clone(),
        body: parts.body.clone(),
        ..Default::default()
    };
    for s in &parts.statements {
        match s {
            Statement::Relationship { kind, target } => draft.relationships.push(api::Link {
                kind: kind.clone(),
                to: Ident::parse(target).map(|i| i.key.to_string()).unwrap_or_default(),
                id: target.clone(),
            }),
            Statement::Cover { kind, prefix } => draft.obligations.push(api::DraftObligation {
                kind: kind.clone(),
                target: prefix.clone(),
                of_type: true,
                note: api::Words::default(),
            }),
            Statement::Expect { kind, target, note } => draft.obligations.push(api::DraftObligation {
                kind: kind.clone(),
                target: target.clone(),
                of_type: false,
                note: words(note),
            }),
            Statement::Terminal { reason } => draft.terminal = Some(words(reason)),
        }
    }
    draft
}

/// The files of the repository, or of the directory where there is none.
fn list(repo: &Option<Repo>, root: &Path) -> Result<Vec<String>, String> {
    match repo {
        Some(r) => r.working_files(),
        None => {
            let mut out = Vec::new();
            walk(root, root, &mut out);
            out.sort();
            Ok(out)
        }
    }
}

/// Reads the sources from the disk, with the citations in the code.
fn read(root: &Path, main: &str, config: &Config, repo: Option<&Repo>) -> Result<Sources, String> {
    let files = RefCell::new(Files::new());
    let from_disk = |path: &str| {
        let text = source::unified(text_of(root, path)?);
        files.borrow_mut().insert(path.to_string(), text.clone());
        Ok(text)
    };
    let imported = config.import(main, &from_disk)?;
    let files = files.into_inner();
    let found = locate(&files)?;
    let own = arrange::sections(main, &files);
    let layout = Layout::of(found.values().map(|(path, f)| (files[path].as_str(), f)));
    let state = &imported.state;
    let listed = list(&repo.cloned(), root)?;
    let packages: BTreeSet<PathBuf> = listed
        .iter()
        .filter(|f| [".sty", ".cls", ".def", ".tikz"].iter().any(|end| f.ends_with(end)))
        .filter_map(|f| Some(root.join(f).parent()?.to_path_buf()))
        .collect();
    let mut code: Vec<(String, Vec<u8>)> = Vec::new();
    for f in listed {
        if !reqman_code::excluded(&f, &config.converted, state)
            && !files.contains_key(&f)
            && let Ok(bytes) = std::fs::read(root.join(&f))
        {
            code.push((f, bytes));
        }
    }
    let citations = reqman_code::scan(code.iter().map(|(p, b)| (p.as_str(), b.as_slice())), &config.converted, state);
    Ok(Sources {
        drawings: files.values().flat_map(|text| convert::drawings(text)).map(|d| d.source).collect(),
        files,
        found,
        own,
        layout,
        imported,
        citations,
        report: Vec::new(),
        packages: packages.into_iter().collect(),
    })
}

/// Replaces the file at a real path whole: a reader sees the old text or the
/// new one. The new one is written beside it, into a file that did not exist
/// before: through a link that the project held there, it would go into
/// another file of the user's.
fn replace(path: &Path, text: &str) -> std::io::Result<()> {
    let mut beside = tempfile::Builder::new().prefix(".reqman-").tempfile_in(path.parent().unwrap_or(path))?;
    beside.write_all(text.as_bytes())?;
    std::fs::set_permissions(beside.path(), std::fs::metadata(path)?.permissions())?;
    beside.persist(path).map(|_| ()).map_err(|e| e.error)
}

#[cfg(test)]
mod tests {
    use super::native;

    #[test]
    fn a_path_from_git_takes_the_separators_of_this_system() {
        let path = native("docs/part/main.tex").display().to_string();
        assert_eq!(path, ["docs", "part", "main.tex"].join(std::path::MAIN_SEPARATOR_STR));
    }
}

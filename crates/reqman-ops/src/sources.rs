//! A specification in LaTeX as it lies on this machine: where its main file and
//! its project file are, what the project file sets, the files of the working
//! copy or of a revision, and how texts are written back to them. The editor
//! and the commands read a specification through here, so that both see the
//! same one.

// IMP-OPS.SOURCES-01: satisfy FDS-INTEROP.READ-01 partial: step 1, the main file and the project file, for the editor and for the commands; reqman-import has the other steps
// IMP-OPS.ELSEWHERE-02: satisfy FDS-INTEROP.ELSEWHERE-01 partial: steps 2, 3 and 5 on the files of a specification in LaTeX: those looked through for it, those read, and those written

use reqman_core::check::{Diagnostic, Place};
use reqman_core::format;
use reqman_core::model::{Project, Role};
use reqman_core::State;
use reqman_git::{real, within, Repo};
use reqman_import::source;
use reqman_import::{Imported, Options};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The files of a specification, by their paths from the repository's root.
pub type Files = BTreeMap<String, String>;

/// Where a specification is on this machine.
pub struct Site {
    pub root: PathBuf,
    pub repo: Option<Repo>,
    /// Its main file, from the root.
    pub main: String,
    /// The main files of the other specifications found with it, the nearest
    /// to the root first.
    pub others: Vec<PathBuf>,
}

impl Site {
    /// The specification whose main file is `main`, or else the first one
    /// found in the repository around `start`, or under `start`.
    pub fn find(start: &Path, main: Option<&Path>) -> Result<Site, String> {
        let Some(main) = main else {
            let start = real(start)?;
            return Site::around(&start)?.ok_or_else(|| {
                let (around, _) = repo_of(&start).unwrap_or((start, None));
                format!(
                    "no LaTeX file under {} declares the types of a specification with \\reqmantype: name its main file",
                    around.display()
                )
            });
        };
        let start = real(start)?;
        let main = real(&start.join(main))?;
        let text = std::fs::read_to_string(&main).map_err(|e| format!("{}: {e}", main.display()))?;
        if !declares_types(&text) {
            return Err(format!(
                "{} is no specification's main file: it declares no types of artifact with \\reqmantype",
                main.display()
            ));
        }
        let around = main.parent().unwrap_or(&start).to_path_buf();
        Site::of(main, around, Vec::new())
    }

    /// The first specification found in the repository around `start`, or
    /// under `start`, if there is one.
    pub fn around(start: &Path) -> Result<Option<Site>, String> {
        let (around, mains) = surroundings(start)?;
        let mut mains = mains.into_iter().map(|m| around.join(native(&m)));
        let Some(main) = mains.next() else { return Ok(None) };
        let others = mains.collect();
        Site::of(real(&main)?, around, others).map(Some)
    }

    /// A directory may hold several repositories. Only the specification's own
    /// knows its earlier versions.
    fn of(main: PathBuf, around: PathBuf, others: Vec<PathBuf>) -> Result<Site, String> {
        let (root, repo) = main.parent().and_then(repo_of).unwrap_or((around, None));
        let main = under(&main, &root).ok_or_else(|| format!("{} is not under {}", main.display(), root.display()))?;
        Ok(Site { root, repo, main, others })
    }
}

/// The main file of the specification that `Site::find` finds.
pub fn main_file(start: &Path, main: Option<&Path>) -> Result<PathBuf, String> {
    Site::find(start, main).map(|s| s.root.join(native(&s.main)))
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

/// The repository that holds `dir`, with its root.
pub fn repo_of(dir: &Path) -> Option<(PathBuf, Option<Repo>)> {
    Repo::discover(dir).ok().map(|r| (r.root.clone(), Some(r)))
}

/// Where specifications are looked for from `start`: the repository around
/// it, or else `start` itself. With the main files found there, the nearest
/// to the root first.
fn surroundings(start: &Path) -> Result<(PathBuf, Vec<String>), String> {
    let start = real(start)?;
    let (around, repo) = repo_of(&start).unwrap_or((start, None));
    let mains = find_mains(&around, &list(repo.as_ref(), &around)?);
    Ok((around, mains))
}

/// Whether a LaTeX file is the main file of a specification: a document
/// that declares its types.
fn declares_types(text: &str) -> bool {
    let text = source::mask_comments(text);
    text.contains("\\begin{document}") && text.contains("\\reqmantype")
}

/// The main file of each specification among these files: one that declares
/// its types. The first is the nearest to the root.
pub(crate) fn find_mains(root: &Path, files: &[String]) -> Vec<String> {
    let mut mains: Vec<&String> = files
        .iter()
        .filter(|f| f.ends_with(".tex"))
        .filter(|f| declares_types(&text_of(root, f).unwrap_or_default()))
        .collect();
    mains.sort_by_key(|f| (f.matches('/').count(), f.to_string()));
    mains.into_iter().cloned().collect()
}

/// The files of the repository, or of the directory where there is none, by
/// their paths from the root.
pub fn list(repo: Option<&Repo>, root: &Path) -> Result<Vec<String>, String> {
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
pub fn text_of(root: &Path, path: &str) -> Result<String, String> {
    std::fs::read_to_string(within(root, path)?).map_err(|e| format!("{path}: {e}"))
}

/// A path from the root as Git writes it (`docs/main.tex`), with the separators
/// of this system. `join` keeps its `/`, and on Windows the user would read
/// `D:\spec\docs/main.tex`.
pub fn native(path: &str) -> PathBuf {
    Path::new(path).components().collect()
}

/// The other way round: a path under the root, as Git writes it. So does
/// every message name a file, on each system.
pub fn under(path: &Path, root: &Path) -> Option<String> {
    Some(path.strip_prefix(root).ok()?.to_string_lossy().replace('\\', "/"))
}

/// A file as a message names it, which may lie elsewhere.
pub fn named(file: &Path, root: &Path) -> String {
    under(file, root).unwrap_or_else(|| file.display().to_string())
}

/// The directory of a file, by its path from the root: nothing for one that
/// lies there itself.
pub(crate) fn directory(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// A file of a directory, by its path from the root.
pub(crate) fn joined(dir: &str, file: &str) -> String {
    if dir.is_empty() { file.to_string() } else { format!("{dir}/{file}") }
}

/// The directory of the project file, by its path from the root: the nearest
/// one that holds it, from `start` up to the root, or else the shallowest
/// among `files`.
pub(crate) fn project_dir<'a>(
    start: &'a str,
    holds: &dyn Fn(&str) -> bool,
    files: impl IntoIterator<Item = &'a String>,
) -> Option<&'a str> {
    let mut above = std::iter::successors(Some(start), |dir| (!dir.is_empty()).then(|| directory(dir)));
    above.find(|dir| holds(&joined(dir, format::PROJECT_FILE))).or_else(|| {
        let named = files.into_iter().filter(|f| f.rsplit('/').next() == Some(format::PROJECT_FILE));
        named.map(|f| directory(f)).min_by_key(|dir| (dir.matches('/').count() + usize::from(!dir.is_empty()), *dir))
    })
}

/// Whether the project at `root` holds a file of this path.
pub(crate) fn stands(root: &Path, file: &str) -> bool {
    within(root, file).is_ok_and(|at| at.is_file())
}

/// Whether a directory holds a specification in Markdown, as `reqman import`
/// writes a copy of one in LaTeX: a project file, and artifacts or sections in
/// files of their own.
pub(crate) fn holds_copy(dir: &Path) -> bool {
    let listed = |name: &str| within(dir, name).ok().and_then(|at| std::fs::read_dir(at).ok());
    let markdown = |name: &str| {
        listed(name).into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".md"))
    };
    let types = || listed("artifacts").into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned());
    stands(dir, format::PROJECT_FILE)
        && (markdown("sections") || types().any(|kind| markdown(&format!("artifacts/{kind}"))))
}

/// The main files that lie in a directory itself.
pub(crate) fn mains_in(dir: &Path) -> Vec<PathBuf> {
    let names = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned());
    let mut mains: Vec<String> =
        names.filter(|n| n.ends_with(".tex") && text_of(dir, n).is_ok_and(|text| declares_types(&text))).collect();
    mains.sort();
    mains.into_iter().map(|name| dir.join(name)).collect()
}

/// What the project file sets, if the repository holds one, and otherwise
/// the defaults.
#[derive(Clone)]
pub struct Config {
    /// The project file, by its path from the root, or where one would stand,
    /// and its text.
    pub file: String,
    pub text: Option<String>,
    /// The directory of the converted specification, which the scan of the
    /// code leaves out.
    pub converted: String,
    /// What the file sets, with a default for the rest. The types in it are
    /// those that it gives a role, and the sources declare them.
    project: Project,
    /// The paths of the documents, whose identifiers are no citations in code.
    documents: Vec<String>,
}

impl Config {
    /// Where the project file of the specification whose main file is `main`
    /// stands, or where one would.
    pub fn place(root: &Path, main: &str, files: &[String]) -> String {
        let dir = project_dir(directory(main), &|file| stands(root, file), files);
        joined(dir.unwrap_or_default(), format::PROJECT_FILE)
    }

    /// The settings of the specification whose main file is `main`, in a
    /// repository, or a directory, that holds `files`.
    pub fn read(root: &Path, main: &str, files: &[String]) -> Result<Config, String> {
        let file = Config::place(root, main, files);
        let text = match std::fs::read_to_string(within(root, &file)?) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{file}: {e}")),
        };
        Config::of(file, text, documents(main, &text_of(root, main).unwrap_or_default()))
    }

    /// The settings as a revision has them.
    pub fn at(revision: &Revision, main: &str) -> Result<Config, String> {
        let dir = project_dir(directory(main), &|file| revision.holds(file), revision.paths());
        let file = joined(dir.unwrap_or_default(), format::PROJECT_FILE);
        let text = if revision.holds(&file) { Some(revision.read(&file)?) } else { None };
        Config::of(file, text, documents(main, &revision.read(main)?))
    }

    fn of(file: String, text: Option<String>, documents: Vec<String>) -> Result<Config, String> {
        let mut project =
            format::parse_project(text.as_deref().unwrap_or_default()).map_err(|e| format!("{file}: {e}"))?;
        project.source.exclude.extend(documents.iter().cloned());
        Ok(Config { converted: directory(&file).to_string(), file, text, project, documents })
    }

    /// The names that the main branch may have, the likeliest first.
    pub fn main_branches(&self) -> Vec<String> {
        self.project.project.main_branches()
    }

    /// The role that the project file gives a type, by its prefix.
    fn role(&self, prefix: &str) -> Option<Role> {
        self.project.role_of(prefix)
    }

    /// What the sources say, with what the project file sets. `keep_labels` is
    /// that of `reqman_import::Options`.
    pub fn import(
        &self,
        main: &str,
        read: &dyn Fn(&str) -> Result<String, String>,
        keep_labels: bool,
    ) -> Result<Imported, String> {
        let options = Options {
            project_id: self.project.project.id.clone(),
            exclude: self.documents.clone(),
            keep_labels,
            ..Default::default()
        };
        let mut imported = reqman_import::import(main, read, &options)?;
        let project = &mut imported.state.project;
        for t in &mut project.types {
            t.role = self.role(&t.prefix).unwrap_or(t.role);
        }
        project.rules = self.project.rules.clone();
        project.source = self.project.source.clone();
        project.agents = self.project.agents.clone();
        project.project.reqman = self.project.project.reqman.clone();
        project.project.main_branch = self.project.project.main_branch.clone();
        Ok(imported)
    }

    /// The types to which the project file gives a role, and which the main
    /// file does not declare.
    pub fn strangers(&self, main: &str, state: &State) -> Vec<Diagnostic> {
        let mut unknown: Vec<&str> = self.project.types.iter().map(|t| t.prefix.as_str()).collect();
        unknown.retain(|prefix| !state.project.declares(prefix));
        unknown.sort_unstable();
        unknown.dedup();
        unknown
            .into_iter()
            .filter_map(|prefix| {
                let message = format!("gives a role to the type {prefix}, which {main} does not declare");
                let place = Place::SpecFile { file: self.file.clone(), line: None };
                Diagnostic::new(&state.project, "format.schema", place, prefix, message)
            })
            .collect()
    }
}

/// The paths of the documents: the directory of the main file, or, where that
/// is the root, what LaTeX and the toolchain read and write there. `text` is
/// that of the main file.
fn documents(main: &str, text: &str) -> Vec<String> {
    const WRITTEN: [&str; 9] = ["-*.csv", "-*.json", ".html", ".aux", ".fdb_latexmk", ".fls", ".log", ".out", ".toc"];
    if let Some((dir, _)) = main.rsplit_once('/') {
        return vec![format!("{dir}/")];
    }
    let job = main.trim_end_matches(".tex");
    let mut out = vec!["**/*.tex".to_string(), "**/*.sty".to_string()];
    out.extend(WRITTEN.iter().map(|end| format!("{job}{end}")));
    let text = source::mask_comments(text);
    let dir = text.split_once("\\reqmanoutdir{").and_then(|(_, t)| t.split_once('}')).map(|(dir, _)| dir.trim());
    out.extend(dir.filter(|d| !d.is_empty()).map(|d| format!("{}/", d.trim_end_matches('/'))));
    out
}

/// The files of a revision, by their paths from the root. Each is read once,
/// when it is asked for.
pub struct Revision<'r> {
    repo: &'r Repo,
    name: String,
    /// The identifier of each file's content.
    ids: BTreeMap<String, String>,
    texts: RefCell<HashMap<String, String>>,
    lacking: RefCell<Option<String>>,
}

impl<'r> Revision<'r> {
    pub fn of(repo: &'r Repo, name: &str) -> Result<Revision<'r>, String> {
        let ids = repo.tree(name)?;
        Ok(Revision { repo, name: name.to_string(), ids, texts: RefCell::default(), lacking: RefCell::default() })
    }

    pub fn paths(&self) -> impl Iterator<Item = &String> {
        self.ids.keys()
    }

    pub fn holds(&self, path: &str) -> bool {
        self.ids.contains_key(path)
    }

    /// Reads the files that `wanted` names in one run of Git, since each run
    /// takes its time. One that Git lacks fails when it is asked for.
    pub fn ahead(&self, wanted: impl Fn(&str) -> bool) {
        let (paths, ids): (Vec<&String>, Vec<&String>) = self.ids.iter().filter(|(path, _)| wanted(path)).unzip();
        let read = self.repo.contents(&ids).unwrap_or_default();
        let texts = read.iter().map(|text| String::from_utf8_lossy(text).into_owned());
        self.texts.borrow_mut().extend(paths.into_iter().cloned().zip(texts));
    }

    pub fn read(&self, path: &str) -> Result<String, String> {
        if let Some(text) = self.texts.borrow().get(path) {
            return Ok(text.clone());
        }
        let id = self.ids.get(path).ok_or_else(|| format!("{path} is not in {}", self.name))?;
        let text = self.repo.contents(&[id]).inspect_err(|e| {
            self.lacking.replace(Some(e.clone()));
        })?;
        let text = String::from_utf8_lossy(&text.concat()).into_owned();
        self.texts.borrow_mut().insert(path.to_string(), text.clone());
        Ok(text)
    }

    /// What kept Git from reading a file that the revision holds, if anything
    /// did: a partial clone lacks some. The import takes such a file for one
    /// that is not there.
    pub fn lacking(&self) -> Option<String> {
        self.lacking.borrow().clone()
    }
}

/// Replaces texts on the disk, all of them or none. The lines of each file go
/// on ending as they do there. `from` is what the files said when they were
/// read, and `to` what they are to say.
pub fn put(root: &Path, from: &Files, to: &Files) -> Result<(), String> {
    let mut windows = BTreeSet::new();
    for (path, text) in from {
        let on_disk = text_of(root, path)?;
        if source::ends_as_on_windows(&on_disk) {
            windows.insert(path);
        }
        if source::unified(on_disk) != *text {
            return Err(format!("{path} changed on the disk meanwhile"));
        }
    }
    let write = |path: &String, text: &str| {
        let file = within(root, path).map_err(std::io::Error::other)?;
        if windows.contains(path) { replace(&file, &text.replace('\n', "\r\n")) } else { replace(&file, text) }
    };
    let mut done = Vec::new();
    for (path, text) in to {
        if let Err(e) = write(path, text) {
            for path in done {
                let _ = write(path, &from[path]);
            }
            return Err(format!("{path}: {e}"));
        }
        done.push(path);
    }
    Ok(())
}

/// Replaces the file at a real path whole: a reader sees the old text or the
/// new one. The new one is written beside it, into a file that did not exist
/// before: through a link that the project held there, it would go into
/// another file of the user's.
pub(crate) fn replace(path: &Path, text: &str) -> std::io::Result<()> {
    let mut beside = tempfile::Builder::new().prefix(".reqman-").tempfile_in(path.parent().unwrap_or(path))?;
    beside.write_all(text.as_bytes())?;
    std::fs::set_permissions(beside.path(), std::fs::metadata(path)?.permissions())?;
    beside.persist(path).map(|_| ()).map_err(|e| e.error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_from_git_takes_the_separators_of_this_system() {
        let path = native("docs/part/main.tex").display().to_string();
        assert_eq!(path, ["docs", "part", "main.tex"].join(std::path::MAIN_SEPARATOR_STR));
    }

    #[test]
    fn the_project_file_is_the_nearest_above_the_main_file_or_the_shallowest() {
        let dir = tempfile::tempdir().unwrap();
        let root = real(dir.path()).unwrap();
        let files = ["a/b/main.tex", "a/reqman.toml", "c/main.tex", "copy/reqman.toml", "copy/of/reqman.toml"];
        for file in files {
            let at = root.join(file);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, "").unwrap();
        }
        let files = files.map(String::from);
        let of = |main: &str, files: &[String]| Config::place(&root, main, files);
        assert_eq!(of("a/b/main.tex", &files), "a/reqman.toml");
        assert_eq!(of("c/main.tex", &files[2..]), "copy/reqman.toml");
        assert_eq!(of("c/main.tex", &[]), "reqman.toml", "where one would stand");
        std::fs::write(root.join("reqman.toml"), "").unwrap();
        assert_eq!(of("c/main.tex", &files), "reqman.toml");
        assert_eq!(of("main.tex", &files), "reqman.toml");
    }

    #[test]
    fn a_copy_in_markdown_is_told_from_a_document_whose_chapters_lie_apart() {
        let dir = tempfile::tempdir().unwrap();
        let root = real(dir.path()).unwrap();
        let write = |file: &str| {
            let at = root.join(file);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, "").unwrap();
        };
        for file in ["doc/reqman.toml", "doc/sections/one.tex", "one/artifacts/ABC/A.md", "two/reqman.toml"] {
            write(file);
        }
        let copies = || ["doc", "one", "two"].map(|name| holds_copy(&root.join(name)));
        assert_eq!(copies(), [false; 3]);
        write("one/reqman.toml");
        write("two/sections/index.md");
        assert_eq!(copies(), [false, true, true]);
    }
}

//! Names that lead elsewhere. A project may come from anybody, and its texts,
//! its links and the settings of its repository name files. Such a name can
//! lead out of the project, and on Windows to another machine, as
//! `\\host\share\file` does. Looking for the file is enough there: Windows
//! offers that machine the user's name, and a digest to guess their password
//! from. So a name is read as words first, and each link on its way without
//! following it. Where one leads out, nothing is looked for.

// IMP-GIT.NAMES-01: satisfy FDS-INTEROP.ELSEWHERE-01 partial: steps 2 to 4, where a name and the links on its way lead, which files of a listing are the project's, and what a repository names; the import settles the inputs of step 1

use crate::{programs, split_nul};
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// How many links a name may take, as on Linux.
const LINKS: usize = 40;

/// Settings that others include, and objects that others share, lie behind
/// none: from there, Git goes on by the words of the name, and `follow` by
/// where it leads.
const NONE: usize = 0;

/// The directory where Git keeps what it knows of a project, which is no part
/// of the project's files, and its name in the short form of Windows.
const GITS: [&str; 2] = [".git", "git~1"];

/// The settings that no reading heeds, by the last part of their names: the
/// addresses of other repositories, since reqman lets Git fetch nothing, whom
/// a commit names, and what `GUARD` sets itself.
const UNHEEDED: [&str; 11] = [
    "url", "pushurl", "insteadof", "pushinsteadof", "remote", "pushremote", "pushdefault", "name", "email", "hookspath",
    "fsmonitor",
];

/// The real path of one that the user gives, which may lead anywhere. But a
/// link on its way may be a stranger's, in a project that lies there. On
/// Windows, one that leads to another machine is therefore not followed.
pub fn real(path: &Path) -> Result<PathBuf, String> {
    reach(path)?;
    dunce::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Whether `real` follows a path, which may lead to nothing yet.
pub fn reach(path: &Path) -> Result<(), String> {
    if cfg!(windows) { stays(path) } else { Ok(()) }
}

fn stays(path: &Path) -> Result<(), String> {
    let whole = std::path::absolute(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let survey = Survey::of(&whole, Vec::new());
    survey.go(&whole, &whole.to_string_lossy(), LINKS).map(|_| ()).ok_or_else(|| {
        format!(
            "{} leads through a link to another machine, or nowhere. reqman follows no such link: name the place itself \
             if you trust that machine",
            path.display()
        )
    })
}

/// Where to write what the user has a command write to `path`, a file or a
/// directory. In the project at `root`, a link may be a stranger's, under a
/// name that somebody is likely to write to: there, it is followed as `within`
/// does. Where the links on the way are all the user's own, the system goes
/// along them, as it does through `/dev/stdout`.
pub fn destination(root: &Path, path: &Path) -> Result<PathBuf, String> {
    /// Goes along the path. `theirs` says whether a link of the project's was
    /// on the way.
    fn go(root: &Path, whole: &Path, links: usize, theirs: &mut bool) -> Result<PathBuf, String> {
        let mut at = top(whole);
        for step in whole.components() {
            match step {
                Component::ParentDir => drop(at.pop()),
                Component::Normal(name) => {
                    // Written as the system writes it, as `root` is.
                    let dir = dunce::canonicalize(&at).unwrap_or(at);
                    at = dir.join(name);
                    if !is_link(&at) {
                        continue;
                    }
                    let wrong = |why: &str| format!("{}: {why}", at.display());
                    at = if let Ok(inside) = at.strip_prefix(root) {
                        *theirs = true;
                        within(root, &inside.to_string_lossy())?
                    } else if links == 0 {
                        return Err(wrong("the link leads nowhere"));
                    } else {
                        let to = std::fs::read_link(&at).map_err(|e| wrong(&e.to_string()))?;
                        go(root, &dir.join(to), links - 1, theirs)?
                    };
                }
                _ => {}
            }
        }
        Ok(at)
    }
    reach(path)?;
    let whole = std::path::absolute(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut theirs = false;
    let at = go(root, &whole, LINKS, &mut theirs)?;
    Ok(if theirs { at } else { path.to_path_buf() })
}

/// Where a name leads from `root`, the directory of a project, with the links
/// on its way followed. An error where that is outside, or in what Git keeps
/// there.
pub fn within(root: &Path, name: &str) -> Result<PathBuf, String> {
    let inside = |path: &Path| path.starts_with(root).then(|| root.to_path_buf());
    let at = follow(root, root, Path::new(name), LINKS, &inside)
        .ok_or_else(|| format!("{name} leads out of the project's directory, where reqman opens nothing"))?;
    // Windows drops the dots and spaces at the end of a name.
    let gits = |name: &str| GITS.iter().any(|git| name.trim_end_matches(['.', ' ']).eq_ignore_ascii_case(git));
    if at.strip_prefix(root).unwrap_or(&at).components().any(|part| gits(&part.as_os_str().to_string_lossy())) {
        return Err(format!("{name} leads to what Git keeps of the project, which is no file of it"));
    }
    Ok(at)
}

/// Whether a file that Git lists lies in the project at `root`. Git gives the
/// names in its index as they stand there, whoever wrote them. `dirs` keeps
/// what is known of their directories.
pub(crate) fn lies_in(root: &Path, name: &str, dirs: &mut HashMap<String, bool>) -> bool {
    let (dir, file) = name.rsplit_once('/').unwrap_or(("", name));
    // Git lists no file beyond a link.
    let plain = || within(root, dir).is_ok_and(|at| at == root.join(dir));
    *dirs.entry(dir.to_string()).or_insert_with(plain)
        && matches!(steps(Path::new(file)), Some(steps) if steps.len() == 1 && steps[0] != "..")
        && (!is_link(&root.join(name)) || within(root, name).is_ok())
}

fn is_link(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink())
}

/// The steps of a relative path, the last one first. None where one is no name
/// of a file: on Windows, a colon names a drive, or a stream beside the text.
fn steps(path: &Path) -> Option<Vec<OsString>> {
    let step = |part: Component| match part {
        Component::Normal(name) if cfg!(windows) && name.to_string_lossy().contains(':') => None,
        Component::Normal(name) => Some(name.to_os_string()),
        Component::ParentDir => Some("..".into()),
        Component::CurDir => Some(OsString::new()),
        Component::RootDir | Component::Prefix(_) => None,
    };
    let steps: Option<Vec<OsString>> = path.components().rev().map(step).collect();
    steps.map(|s| s.into_iter().filter(|step| !step.is_empty()).collect())
}

/// Goes along a path from the directory `from`, step by step, through as many
/// links as `links`, and never above `top`. For an absolute path, or an
/// absolute link on the way, `base` gives the directory that is `top` from
/// there on, or none where it may not be followed. Both `from` and `top` are
/// real paths, without links. A path that goes up behind a link leads nowhere:
/// Windows takes `link/../x` for `x`, and other systems, as Git does, go
/// through the link first.
fn follow(
    top: &Path,
    from: &Path,
    path: &Path,
    links: usize,
    base: &dyn Fn(&Path) -> Option<PathBuf>,
) -> Option<PathBuf> {
    let (mut top, mut at) = (top.to_path_buf(), from.to_path_buf());
    let mut path = path.to_path_buf();
    let mut left = Vec::new();
    for _ in 0..=links {
        if matches!(path.components().next(), Some(Component::RootDir | Component::Prefix(_))) {
            top = base(&path)?;
            at = top.clone();
            path = path.strip_prefix(&top).ok()?.to_path_buf();
        }
        left.extend(steps(&path)?);
        loop {
            let Some(step) = left.pop() else { return Some(at) };
            if step == ".." {
                if at == top {
                    return None;
                }
                at.pop();
                continue;
            }
            at.push(step);
            if is_link(&at) {
                if left.iter().any(|step| step == "..") {
                    return None;
                }
                path = std::fs::read_link(&at).ok()?;
                at.pop();
                break;
            }
        }
    }
    None
}

/// The machine that a path names, if it names one, in each form that Windows
/// takes: `//host/share`, `\\?\UNC\host\share`, `\??\UNC\host\share`. A device
/// of this one, such as `\\.\pipe`, passes for another machine, unless it is a
/// drive or a volume, without a way back from there.
fn machine(path: &str) -> Option<String> {
    let path = path.replace('\\', "/").to_ascii_lowercase();
    let rest = path.strip_prefix("//").or_else(|| path.strip_prefix("/??/").map(|_| &path[2..]))?;
    let Some(device) = rest.strip_prefix("?/").or_else(|| rest.strip_prefix("./")) else {
        return Some(rest.split('/').next().unwrap_or_default().to_string());
    };
    let (first, rest) = device.split_once('/').unwrap_or((device, ""));
    let disk = first.starts_with("volume{") || (first.len() == 2 && first.ends_with(':'));
    match first {
        "unc" => Some(rest.split('/').next().unwrap_or_default().to_string()),
        _ if disk && !rest.split('/').any(|step| step == "..") => None,
        _ => Some(first.to_string()),
    }
}

/// The root, or the drive, that a path starts from.
fn top(path: &Path) -> PathBuf {
    path.ancestors().last().unwrap_or(path).to_path_buf()
}

/// The text of a file of Git's, without the line ends after it, if there is
/// such a file. Git takes it byte by byte, up to the first zero, and makes
/// names of its own of bytes that are no UTF-8.
fn text_of(file: &Path) -> Result<Option<String>, String> {
    let bytes = match std::fs::read(file) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        read => read.map_err(|e| format!("{}: {e}", file.display()))?,
    };
    match String::from_utf8(bytes) {
        Ok(text) if !text.contains('\0') => Ok(Some(text.trim_end_matches(['\n', '\r']).to_string())),
        _ => Err(format!("{} is no text in UTF-8", file.display())),
    }
}

/// The directories of the user of which Git takes one for `~`.
fn homes() -> Vec<PathBuf> {
    let set = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    let mut out: Vec<PathBuf> = ["HOME", "USERPROFILE"].iter().filter_map(|name| set(name)).map(PathBuf::from).collect();
    if let (Some(mut home), Some(path)) = (set("HOMEDRIVE"), set("HOMEPATH")) {
        home.push(path);
        out.push(home.into());
    }
    out
}

/// Refuses the repository whose files are in `dir` where Git would look for a
/// file on another machine as it reads there, and says which name leads to it.
/// Git heeds the settings of a repository, and follows its links, before
/// anybody can tell it not to.
pub(crate) fn stays_here(dir: &Path) -> Result<(), String> {
    Survey::of(dir, homes()).repository(dir)
}

struct Survey {
    /// The machine that holds the project, where that is another one: its user
    /// opened the project there.
    own: Option<String>,
    homes: Vec<PathBuf>,
    /// The directories from which a setting may name a file: the project's,
    /// and those of the repository.
    from: Vec<PathBuf>,
    /// The files and directories looked at.
    known: HashSet<PathBuf>,
}

impl Survey {
    fn of(dir: &Path, homes: Vec<PathBuf>) -> Survey {
        Survey { own: machine(&dir.to_string_lossy()), homes, from: Vec::new(), known: HashSet::new() }
    }

    fn elsewhere(&self, path: &str) -> bool {
        machine(path).is_some_and(|m| self.own.as_ref() != Some(&m))
    }

    /// Where a path leads from the directory `from`, through as many links as
    /// `links`, if it stays on this machine.
    fn go(&self, from: &Path, path: &str, links: usize) -> Option<PathBuf> {
        let base = |path: &Path| (path.is_absolute() && !self.elsewhere(&path.to_string_lossy())).then(|| top(path));
        if self.elsewhere(path) { None } else { follow(&top(from), from, Path::new(path), links, &base) }
    }

    /// Whether the value of a setting, taken for a path from the directory
    /// `from`, goes through a link to another machine, or to where nobody can
    /// tell. Most values name no file, and there is no link of that name.
    fn strays(&self, from: &Path, value: &str) -> bool {
        let path = Path::new(value);
        // Git for Windows takes a path without a drive for one in its own
        // installation, wherever that lies.
        let adrift = path.has_root() && !path.is_absolute();
        let mut at = if path.has_root() { top(if adrift { from } else { path }) } else { from.to_path_buf() };
        let mut unclear = adrift;
        for step in path.components() {
            match step {
                Component::ParentDir if unclear => return true,
                Component::ParentDir => drop(at.pop()),
                Component::Normal(name) => {
                    // Windows takes what follows a colon for a stream of the file.
                    let name = name.to_string_lossy();
                    let name = name.split(':').next().unwrap_or_default();
                    unclear |= is_link(&at.join(name));
                    let Some(next) = self.go(&at, name, LINKS) else { return true };
                    at = next;
                }
                _ => {}
            }
        }
        false
    }

    fn repository(&mut self, dir: &Path) -> Result<(), String> {
        let git = dir.join(".git");
        // Git takes no link for the second either, but looks behind it first.
        for file in [&git, &dir.join(".gitmodules")] {
            if is_link(file) {
                return Err(linked(file));
            }
        }
        let to = |at: Option<PathBuf>, by: &str, path: &str| {
            at.ok_or_else(|| format!("its {by} leads to another machine, or nowhere: {path}"))
        };
        // In a linked work tree and in a submodule, a file says where Git
        // keeps the rest.
        let home = if git.is_dir() {
            git
        } else {
            let text = text_of(&git)?.unwrap_or_default();
            let path = text.strip_prefix("gitdir: ").ok_or_else(|| format!("its .git names no directory: {text}"))?;
            to(self.go(dir, path, LINKS), ".git", path)?
        };
        no_links(&home)?;
        let common = match text_of(&home.join("commondir"))? {
            Some(path) => to(self.go(&home, &path, LINKS), "commondir", &path)?,
            None => home.clone(),
        };
        if common != home {
            no_links(&common)?;
        }
        for at in [&home, &common] {
            // The names of the tables that hold the references, which lie
            // beside this list of them.
            let tables = text_of(&at.join("reftable/tables.list"))?.unwrap_or_default();
            if let Some(name) = tables.lines().find(|name| name.contains(['/', '\\'])) {
                return Err(format!("its reftable/tables.list names a place that reqman does not follow it to: {name}"));
            }
        }
        self.from = vec![dir.to_path_buf(), home.clone(), common.clone()];
        self.settings(common.join("config"))?;
        self.settings(home.join("config.worktree"))?;
        self.alternates(common.join("objects"))
    }

    /// The settings in a file, and in those that it includes.
    fn settings(&mut self, file: PathBuf) -> Result<(), String> {
        if !file.is_file() || !self.known.insert(file.clone()) {
            return Ok(());
        }
        // Git reads them out, and heeds none: it works in no repository here.
        let out = programs::command("git")
            .current_dir(std::env::temp_dir())
            .args(["config", "--no-includes", "--null", "--list", "--file"])
            .arg(&file)
            .output()
            .map_err(|e| format!("cannot run git: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        for setting in split_nul(&out.stdout) {
            let (key, value) = setting.split_once('\n').unwrap_or((&setting, ""));
            let last = key.rsplit('.').next().unwrap_or_default();
            if UNHEEDED.contains(&last) {
                continue;
            }
            let refused = |why: &str| Err(format!("its setting {key} {why}: {value}"));
            const NOT_THERE: &str = "names a place that reqman does not follow it to";
            // Git makes names of its own of other bytes.
            if value.contains('\u{FFFD}') {
                return refused("is no text in UTF-8");
            }
            // A project has no business with a file of Git's own installation,
            // nor with references that it keeps elsewhere.
            if value.contains("%(prefix)/") || (last == "refstorage" && value.contains("://")) {
                return refused(NOT_THERE);
            }
            let includes = last == "path" && (key.starts_with("include.") || key.starts_with("includeif."));
            // Before the path of another file, Git takes this for a word that
            // the file may be missing.
            let path = if includes { value } else { value.strip_prefix(":(optional)").unwrap_or(value) };
            if self.elsewhere(path) {
                return refused("names a file on another machine");
            }
            let (from, path) = match path.strip_prefix("~/") {
                Some(path) => (self.homes.clone(), path),
                None if includes => (vec![file.parent().unwrap_or(&file).to_path_buf()], path),
                None => (self.from.clone(), path),
            };
            for dir in from {
                if !includes {
                    if self.strays(&dir, path) {
                        return refused("leads through a link to another machine, or nowhere");
                    }
                    continue;
                }
                // Nor with a file of a user whom it names, as `~name/x` does.
                let included = if path.starts_with('~') { None } else { self.go(&dir, path, NONE) };
                match included {
                    Some(file) => self.settings(file)?,
                    None => return refused(NOT_THERE),
                }
            }
        }
        Ok(())
    }

    /// The directories of objects that others name, for Git to look in too.
    fn alternates(&mut self, objects: PathBuf) -> Result<(), String> {
        let text = text_of(&objects.join("info/alternates"))?.unwrap_or_default();
        for line in text.lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
            // In quotes, a name can hide what it says.
            let at = if line.starts_with('"') { None } else { self.go(&objects, line, NONE) };
            let at = at.ok_or_else(|| {
                format!("its objects/info/alternates names a place that reqman does not follow it to: {line}")
            })?;
            if self.known.insert(at.clone()) {
                no_links(&at)?;
                self.alternates(at)?;
            }
        }
        Ok(())
    }
}

/// Refuses a directory of Git's with a link in it, wherever that is: a branch
/// can be a reference to any name in there, such as `hooks/x`. Git makes no
/// link itself, and what one leads to could hold more of them.
fn no_links(dir: &Path) -> Result<(), String> {
    let wrong = |e: std::io::Error| format!("{}: {e}", dir.display());
    let entries = match std::fs::read_dir(dir) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        entries => entries.map_err(wrong)?,
    };
    for entry in entries {
        let entry = entry.map_err(wrong)?;
        let kind = entry.file_type().map_err(wrong)?;
        if kind.is_symlink() {
            return Err(linked(&entry.path()));
        }
        if kind.is_dir() {
            no_links(&entry.path())?;
        }
    }
    Ok(())
}

fn linked(at: &Path) -> String {
    format!("{} is a link, which reqman does not follow there", at.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    // IMP-TEST.ELSEWHERE-03: satisfy TC-INTEROP.ELSEWHERE-01 partial: steps 2 and 4 on names alone, in each form that Windows takes, and with links where the system lets a test make them
    /// A project's directory, by its real path, with these files.
    fn project(files: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(dir.path()).unwrap().join("project");
        for (name, text) in files {
            let file = root.join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        (dir, root)
    }

    /// Makes a link, unless the system refuses that, as Windows does without a
    /// right for it. Wine says that it made one, and makes none.
    fn link(to: impl AsRef<Path>, at: PathBuf) -> bool {
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(to, &at);
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_file(to, &at);
        made.is_ok() && is_link(&at)
    }

    #[test]
    fn a_name_stays_in_the_project() {
        let (_dir, root) = project(&[("docs/main.tex", ""), ("common/x.tex", ""), (".git/config", "")]);
        let at = |name: &str| within(&root, name);
        assert_eq!(at("docs/main.tex"), Ok(root.join("docs").join("main.tex")));
        assert_eq!(at("docs/../common/./x.tex"), Ok(root.join("common").join("x.tex")));
        assert_eq!(at("docs/not/there.tex"), Ok(root.join("docs").join("not").join("there.tex")));
        assert_eq!(at(""), Ok(root.clone()));
        for out in ["..", "../x.tex", "docs/../../x.tex", "/etc/hosts", "//host.invalid/share/x.tex"] {
            assert!(at(out).unwrap_err().starts_with(&format!("{out} leads out of the project's directory")), "{out}");
        }
        for gits in [".git/config", "docs/../.GIT/config", "GIT~1/config", ".git./config", ".git . /config"] {
            assert!(at(gits).unwrap_err().contains("leads to what Git keeps"), "{gits}");
        }
        if cfg!(windows) {
            for out in ["\\\\host.invalid\\share\\x", "C:x", "C:\\x", "docs\\..\\..\\x", "docs/C:x", "x.tex:stream"] {
                assert!(at(out).is_err(), "{out}");
            }
        }
    }

    #[test]
    fn a_link_is_followed_as_far_as_it_stays() {
        let (_dir, root) = project(&[("docs/main.tex", ""), (".git/config", ""), ("../secret.tex", "")]);
        if !link("main.tex", root.join("docs/near.tex")) {
            return;
        }
        let main = root.join("docs").join("main.tex");
        link("../docs", root.join("docs/around"));
        link(root.join("docs/near.tex"), root.join("docs/whole.tex"));
        link("../../secret.tex", root.join("docs/out.tex"));
        link("//host.invalid/share/x.tex", root.join("docs/far.tex"));
        link("..", root.join("docs/above"));
        link("../.git/config", root.join("docs/gits.tex"));
        link("circle.tex", root.join("docs/circle.tex"));
        // The words say docs/near.tex, and the links near.tex in the root.
        link("around/../near.tex", root.join("docs/back.tex"));
        let at = |name: &str| within(&root, name).ok();
        assert_eq!(at("docs/near.tex"), Some(main.clone()));
        assert_eq!(at("docs/whole.tex"), Some(main.clone()), "an absolute link into the project");
        assert_eq!(at("docs/around/near.tex"), Some(main));
        for out in
            ["docs/out.tex", "docs/far.tex", "docs/above/../x.tex", "docs/gits.tex", "docs/circle.tex", "docs/back.tex"]
        {
            assert_eq!(at(out), None, "{out}");
        }

        let mut dirs = HashMap::new();
        let mut listed = |name: &str| lies_in(&root, name, &mut dirs);
        assert!(listed("docs/main.tex") && listed("docs/near.tex") && listed("docs/not-there.tex"));
        for out in ["docs/out.tex", "docs/far.tex", "docs/around/main.tex", "//host.invalid/share/x.tex", "../x", ".."] {
            assert!(!listed(out), "{out}");
        }
    }

    #[test]
    fn a_path_names_a_machine_in_many_forms() {
        for path in [
            "//host/share/x",
            "\\\\host\\share\\x",
            "/\\host/share",
            "//?/UNC/host/share",
            "\\\\?\\UNC\\HOST\\share",
            "\\??\\unc\\host\\share",
            "//./UNC/host/share",
        ] {
            assert_eq!(machine(path).as_deref(), Some("host"), "{path}");
        }
        for (path, device) in [
            ("//./pipe/x", "pipe"),
            ("\\\\?\\GLOBALROOT\\Device\\Mup\\host\\share", "globalroot"),
            ("//./C:/../UNC/host/share", "c:"),
            ("//?/Volume{1}/x/../../UNC/host/share", "volume{1}"),
            ("///host/share", ""),
        ] {
            assert_eq!(machine(path).as_deref(), Some(device), "{path}");
        }
        for path in ["", "x", "/x/y", "C:/x//y", "C:\\x", "../x", "https://host/x", "\\x", "/?x", "\\\\?\\C:\\x", "/??/c:/x"] {
            assert_eq!(machine(path), None, "{path}");
        }
        assert_eq!(machine("\\\\?\\Volume{1}\\x"), None);
    }

    #[test]
    fn a_setting_names_no_other_machine() {
        const PLAIN: &str = r#"
            [core]
                worktree = ../..
            [remote "origin"]
                url = //host.invalid/share/x.git
                fetch = +refs/heads/*:refs/remotes/origin/*
            [branch "main"]
                remote = \\\\host.invalid\\share
            [alias]
                up = "!git -C ../.. fetch"
            [http]
                proxy = http://host.invalid:8080
            [include]
                path = more
                path = missing
                path = ../shared
                path = ~/mine"#;
        let (_dir, root) = project(&[(".git/config", PLAIN), ("shared", ""), ("../home/mine", "")]);
        let home = root.parent().unwrap().join("home");
        let look = || Survey::of(&root, vec![home.clone()]).repository(&root);
        let write = |name: &str, text: &str| std::fs::write(root.join(name), text).unwrap();
        write(".git/more", "[core]\n\thooksPath = //host.invalid/share\n");
        assert_eq!(look(), Ok(()));

        // Each setting, whatever it is for, and however its value is written.
        for (setting, key) in [
            ("[core]\nexcludesFile = //host.invalid/share/x", "core.excludesfile"),
            ("[core]\nattributesFile = \"\\\\\\\\host.invalid\\\\share\\\\x\"", "core.attributesfile"),
            ("[core]\nworktree = \"/\"\\\n/host.invalid/share", "core.worktree"),
            ("[core]\nexcludesFile = :(optional)//host.invalid/x", "core.excludesfile"),
            ("[core]\nexcludesFile = //host.invalid/x://y", "core.excludesfile"),
            ("[include]\npath = //host.invalid/share/x", "include.path"),
            ("[includeIf \"onbranch:main\"]\npath = //host.invalid/share/x", "includeif.onbranch:main.path"),
            ("[some \"later\"]\nthing = //?/UNC/host.invalid/share", "some.later.thing"),
        ] {
            write(".git/more", setting);
            let why = look().unwrap_err();
            assert!(why.starts_with(&format!("its setting {key} names a file on another machine: ")), "{setting}: {why}");
        }
        for (setting, key) in [
            ("[core]\nexcludesFile = %(prefix)///host.invalid/x", "core.excludesfile"),
            ("[core]\nexcludesFile = %(prefix)/../../way/x", "core.excludesfile"),
            ("[extensions]\nrefStorage = files:////host.invalid/share", "extensions.refstorage"),
            ("[extensions]\nrefStorage = files://../elsewhere", "extensions.refstorage"),
        ] {
            write(".git/more", setting);
            let why = look().unwrap_err();
            assert!(why.starts_with(&format!("its setting {key} names a place that reqman does not")), "{setting}: {why}");
        }
        if cfg!(windows) {
            write(".git/more", "[core]\nexcludesFile = /../x");
            assert!(look().is_err(), "Git takes it from its installation, wherever that is");
            write(".git/more", "[core]\nexcludesFile = /etc/x");
            assert_eq!(look(), Ok(()));
        }
        // Git makes another name of a byte that is no UTF-8 than reqman would.
        // Whom a commit names is no file's name.
        let latin = |text: &str| text.chars().map(|c| u8::try_from(c).unwrap()).collect::<Vec<u8>>();
        let more = root.join(".git/more");
        std::fs::write(&more, latin("[user]\nname = J\u{f6}rg\nemail = j\u{f6}rg@example.org")).unwrap();
        assert_eq!(look(), Ok(()));
        for setting in ["[include]\npath = m\u{f6}re", "[core]\nexcludesFile = ../w\u{e4}y/x"] {
            std::fs::write(&more, latin(setting)).unwrap();
            assert!(look().unwrap_err().contains(" is no text in UTF-8: "), "{setting}");
        }
        write(".git/more", "[core]\nno end \"");
        assert!(look().unwrap_err().contains("bad config"), "Git stops there too, after what comes before");
        write(".git/more", "");

        // Wherever the files lie that one includes.
        const FAR: &str = "[core]\nexcludesFile = //host.invalid/x";
        for name in ["shared", "../home/mine", ".git/config.worktree"] {
            write(name, FAR);
            assert!(look().unwrap_err().starts_with("its setting core.excludesfile names"), "{name}");
            write(name, "");
        }
        write("shared", FAR);
        for path in ["%(prefix)/../x", "%(prefix)//x", "~someone/x"] {
            write(".git/more", &format!("[include]\npath = {path}"));
            assert!(look().unwrap_err().starts_with("its setting include.path names a place that"), "{path}");
        }
        write(".git/more", "");
        // Behind a link, Windows and Git take different files for this name.
        write("shared", "[include]\npath = way/../more");
        assert_eq!(look(), Ok(()));
        if link(&home, root.join("way")) {
            assert!(look().unwrap_err().starts_with("its setting include.path names a place that"));
        }
    }

    #[test]
    fn a_setting_goes_through_no_link_to_another_machine() {
        let (_dir, root) = project(&[(".git/config", ""), ("docs/x", ""), ("../home/x", "")]);
        let home = root.parent().unwrap().join("home");
        if !link("//host.invalid/share", root.join("far")) {
            return;
        }
        link("//host.invalid/share", home.join("far"));
        link("docs", root.join("near"));
        link("near/../far", root.join("back"));
        let look = |setting: &str| {
            std::fs::write(root.join(".git/config"), setting).unwrap();
            Survey::of(&root, vec![home.clone()]).repository(&root)
        };
        let whole = |name: &str| root.join(name).display().to_string().replace('\\', "/");
        // From where Git runs, from its own directory, or from the user's.
        for value in ["far/x", "../far", "docs/../far/x", "~/far/x", "near/../docs/x", "back", "far:x", &whole("far/x")] {
            let why = look(&format!("[core]\nexcludesFile = \"{value}\"")).unwrap_err();
            assert!(why.starts_with("its setting core.excludesfile leads through a link"), "{value}: {why}");
        }
        for value in ["near/x", "../near", "docs/x", "~/x", "none/../../..", "a:b", "https://far/x", &whole("near/x")] {
            assert_eq!(look(&format!("[core]\nexcludesFile = \"{value}\"")), Ok(()), "{value}");
        }
    }

    #[test]
    fn a_repository_leads_to_no_other_machine() {
        let (_dir, root) = project(&[
            (".git/objects/info/alternates", "# another clone's\n../../../other/objects\n"),
            (".git/refs/heads/x", ""),
            (".git/reftable/tables.list", ""),
            ("../other/objects/info/alternates", ""),
        ]);
        let write = |name: &str, text: &str| std::fs::write(root.join(name), text).unwrap();
        assert_eq!(stays_here(&root), Ok(()));
        for line in ["//host.invalid/share", "\"\\057\\057host.invalid/share\""] {
            write("../other/objects/info/alternates", line);
            assert!(stays_here(&root).unwrap_err().starts_with("its objects/info/alternates names a place"), "{line}");
        }
        write("../other/objects/info/alternates", "");
        write(".git/commondir", "//host.invalid/share/.git\n");
        assert!(stays_here(&root).unwrap_err().starts_with("its commondir leads to another machine"));
        write(".git/commondir", ".\n");
        assert_eq!(stays_here(&root), Ok(()));

        // Git reads bytes, and stops at a zero.
        for name in [".git/commondir", "../other/objects/info/alternates"] {
            for bytes in [b"//host.invalid/share\n\xff\n".as_slice(), b"elsewhere\0/x\n"] {
                std::fs::write(root.join(name), bytes).unwrap();
                assert!(stays_here(&root).unwrap_err().ends_with(" is no text in UTF-8"), "{name}");
            }
            write(name, "");
        }
        write(".git/reftable/tables.list", "0x1-0x1-a.ref\n");
        assert_eq!(stays_here(&root), Ok(()));
        write(".git/reftable/tables.list", "0x1-0x1-a.ref\n../../far/x.ref\n");
        assert!(stays_here(&root).unwrap_err().starts_with("its reftable/tables.list names a place"));
        write(".git/reftable/tables.list", "");
        if link("//host.invalid/share/x", root.join(".gitmodules")) {
            assert!(stays_here(&root).unwrap_err().contains(".gitmodules is a link"));
            std::fs::remove_file(root.join(".gitmodules")).unwrap();
        }
        // A branch can be a reference to any of these, and Git opens it there.
        for name in ["refs/heads/main", "hooks/x", "lfs/x", "modules/one/HEAD", "worktrees/one"] {
            let at = root.join(".git").join(name);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            if link("//host.invalid/share/x", at.clone()) {
                assert!(stays_here(&root).unwrap_err().contains("is a link"), "{name}");
                std::fs::remove_file(at).unwrap();
            }
        }
        assert_eq!(stays_here(&root), Ok(()));

        // A project whose Git directory lies elsewhere.
        let (_dir, root) = project(&[(".git", "gitdir: ../kept/one\n"), ("../kept/one/HEAD", "ref: refs/heads/main\n")]);
        assert_eq!(stays_here(&root), Ok(()));
        for to in ["//host.invalid/share/.git", "\\\\host.invalid\\share"] {
            std::fs::write(root.join(".git"), format!("gitdir: {to}\n")).unwrap();
            assert_eq!(stays_here(&root), Err(format!("its .git leads to another machine, or nowhere: {to}")));
        }
        // Git takes the second space for a part of the name, and no other
        // words for a pointer.
        std::fs::create_dir_all(root.join(" kept")).unwrap();
        std::fs::write(root.join(" kept/commondir"), "//host.invalid/share").unwrap();
        std::fs::write(root.join(".git"), "gitdir:  kept\n").unwrap();
        assert!(stays_here(&root).unwrap_err().starts_with("its commondir leads to another machine"));
        for text in ["gitdir:../kept/one\n", " gitdir: ../kept/one\n", ""] {
            std::fs::write(root.join(".git"), text).unwrap();
            assert!(stays_here(&root).unwrap_err().starts_with("its .git names no directory"), "{text:?}");
        }
        std::fs::write(root.join(".git"), b"gitdir: //host.invalid/share/\xff\n").unwrap();
        assert!(stays_here(&root).unwrap_err().ends_with(".git is no text in UTF-8"));
        std::fs::remove_file(root.join(".git")).unwrap();
        if link("../kept/one", root.join(".git")) {
            assert!(stays_here(&root).unwrap_err().contains("is a link"));
        }
    }

    #[test]
    fn a_users_path_goes_through_no_link_to_another_machine() {
        let (_dir, root) = project(&[("docs/main.tex", "")]);
        let main = root.join("docs/main.tex");
        assert_eq!((stays(&main), stays(&root.join("not/there"))), (Ok(()), Ok(())));
        assert_eq!(real(&main), Ok(root.join("docs").join("main.tex")));
        assert!(real(&root.join("not/there")).is_err());
        if link("main.tex", root.join("docs/near.tex")) {
            link("//host.invalid/share", root.join("far"));
            assert_eq!(stays(&root.join("docs/near.tex")), Ok(()));
            for path in ["far", "far/main.tex", "docs/../far/x"] {
                assert!(stays(&root.join(path)).unwrap_err().contains("leads through a link to another machine"), "{path}");
            }
        }
    }

    #[test]
    fn a_command_writes_through_no_link_of_the_projects() {
        let (_dir, root) = project(&[("docs/main.tex", ""), ("../mine/notes.txt", "")]);
        let outside = root.parent().unwrap().to_path_buf();
        // Without a link on its way, a path stays as the user gave it.
        for path in ["project/new.html", "project/no/new.html", "project/docs/../new.html", "project/../new.html", "mine/new"] {
            assert_eq!(destination(&root, &outside.join(path)), Ok(outside.join(path)), "{path}");
        }
        assert_eq!(destination(&root, Path::new("new.html")), Ok("new.html".into()));
        if !link("docs/main.tex", root.join("near.html")) {
            return;
        }
        // The project's.
        link("../mine/notes.txt", root.join("out.html"));
        link("../mine/new.txt", root.join("none.html"));
        link("../mine", root.join("spec"));
        assert_eq!(destination(&root, &root.join("near.html")), Ok(root.join("docs").join("main.tex")));
        // The user's own, also where nothing is yet.
        link("project", outside.join("work"));
        link("mine", outside.join("again"));
        link("notes.txt", outside.join("mine/last.txt"));
        link("later.txt", outside.join("mine/next.txt"));
        for path in ["again/last.txt", "again/next.txt", "again/new.txt", "work/new.html"] {
            assert_eq!(destination(&root, &outside.join(path)), Ok(outside.join(path)), "{path}");
        }
        // Whichever way one comes to the project's.
        link("work/out.html", outside.join("page.html"));
        for path in
            ["project/out.html", "project/none.html", "project/spec", "project/spec/x", "project/docs/../out.html", "work/out.html", "page.html"]
        {
            let why = destination(&root, &outside.join(path)).unwrap_err();
            assert!(why.contains("leads out of the project's directory"), "{path}: {why}");
        }
        let circle = outside.join("circle");
        link("circle", circle.clone());
        let nowhere = stays(&circle).unwrap_err();
        assert!(nowhere.contains("leads through a link to another machine, or nowhere"), "{nowhere}");
        // On Windows, that comes first, and says why.
        let why = if cfg!(windows) { nowhere } else { format!("{}: the link leads nowhere", circle.display()) };
        assert_eq!(destination(&root, &circle), Err(why));
    }

    #[test]
    fn a_project_on_another_machine_may_name_that_one() {
        let survey = Survey::of(Path::new("\\\\?\\UNC\\Files\\share\\project"), Vec::new());
        assert!(!survey.elsewhere("//files/share/other") && survey.elsewhere("//host.invalid/share"));
    }
}

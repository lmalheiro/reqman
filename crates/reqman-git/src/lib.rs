//! Reading a repository: revisions, trees, files, and the first parents of
//! the main line (SDS-ARCH.CRATES-02). This release runs the `git` program
//! rather than linking a library of its own, and finds it, as the other
//! programs that reqman runs, with `programs`.
//!
//! A repository may come from anybody, such as in an archive, and its own
//! settings and hooks can name programs, which Git then starts. So each call
//! here goes through `reading`, and takes one of the commands that Git has for
//! scripts and that only read. `git log`, `show`, `status` and `diff` do more
//! at the word of the settings, such as checking a signature, or passing a
//! file through a filter, with the programs named there.

// IMP-GIT.MAINLINE-01: satisfy FDS-INTEROP.MAINLINE-02 partial: steps 3 and 4 on the first parents of the main line, read through the git program; the service, its index and step 1's submission are left for later

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub mod merge;
mod names;
pub mod programs;

pub use names::{destination, reach, real, within};

// IMP-GIT.READING-01: satisfy FDS-INTEROP.GITREAD-02 partial: steps 1 to 6 and the failures; the notice of the editor is its session's
/// The settings that each call gives Git, which takes them before those of the
/// repository.
const GUARD: &[&str] = &[
    "--no-pager",
    // The program that says which files changed. Nothing is no program to any
    // version of Git, while `false` is one to those before 2.36.
    "-c", "core.fsmonitor=",
    // A directory that is laid out as a repository itself, with settings of
    // its own.
    "-c", "safe.bareRepository=explicit",
    // A partial clone fetches the objects that it lacks once they are read,
    // through whatever program its settings name. GIT_NO_LAZY_FETCH, which
    // `reading` sets, stops that where Git knows it, as from 2.45. In the
    // versions before, Git runs `git fetch` for it, which stops at this value
    // before it looks at any remote.
    "-c", "fetch.parallel=-1",
    // An index of several packs names them, and could name other files, behind
    // a link to another machine. Each pack has an index of its own, too.
    "-c", "core.multiPackIndex=false",
    // No call here runs a hook, or checks a signature. One that comes to be
    // added shall do neither.
    "-c", "core.hooksPath=/dev/null",
    "-c", "log.showSignature=false",
];

/// Git, to read the repository at `dir` without starting any program that the
/// settings or the hooks of the repository name.
pub fn reading(dir: &Path) -> Command {
    let mut c = programs::command("git");
    c.arg("-C").arg(dir).args(GUARD).env("GIT_NO_LAZY_FETCH", "1");
    c
}

#[derive(Clone, Debug)]
pub struct Repo {
    pub root: PathBuf,
}

/// A commit of the main line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub id: String,
    pub parent: Option<String>,
    pub author: String,
    pub email: String,
    pub time: String,
    pub message: String,
}

impl Commit {
    /// The co-authors that the message names, as (name, address).
    pub fn coauthors(&self) -> Vec<(String, String)> {
        coauthors(&self.message)
    }
}

/// A file that differs between two revisions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// `A`, `M`, `D` or `R`.
    pub status: char,
    pub path: String,
    pub old_path: Option<String>,
}

/// The `Co-Authored-By` trailers of a commit message.
pub fn coauthors(message: &str) -> Vec<(String, String)> {
    message
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            let lower = l.to_ascii_lowercase();
            let rest = lower.strip_prefix("co-authored-by:")?;
            let start = l.len() - rest.len();
            let value = l[start..].trim();
            let (name, email) = match (value.find('<'), value.rfind('>')) {
                (Some(a), Some(b)) if a < b => (value[..a].trim(), value[a + 1..b].trim()),
                _ => (value, ""),
            };
            Some((name.to_string(), email.to_string()))
        })
        .collect()
}

impl Repo {
    /// The repository that holds `start`: the nearest directory above it with
    /// a `.git` that Git takes for the top of a work tree. Git is asked in
    /// that directory alone, so it never looks at one below that is laid out
    /// as a repository. One whose settings place its files elsewhere is
    /// passed over: `root` bounds what reqman reads.
    pub fn discover(start: &Path) -> Result<Repo, String> {
        let start = real(start)?;
        let mut why = format!("{} is not in a git repository", start.display());
        for dir in start.ancestors().filter(|d| d.join(".git").symlink_metadata().is_ok()) {
            // Windows alone goes to another machine for a file that a path
            // names there.
            if cfg!(windows) {
                names::stays_here(dir)?;
            }
            if !dir.join(".git").exists() {
                continue;
            }
            let repo = Repo { root: dir.to_path_buf() };
            // Whether the directory is in a work tree, and the way from it to
            // the top.
            let told = repo.run(&["rev-parse", "--is-inside-work-tree", "--show-cdup"]);
            // Users read why Git refuses one, in its own words.
            if told.map_err(|e| e.split_once("fatal: ").map_or(e.clone(), |(_, why)| why.to_string()))? == "true\n\n" {
                return Ok(repo);
            }
            why = "its settings place the files elsewhere, or say that there are none".to_string();
        }
        Err(why)
    }

    fn command(&self) -> Command {
        reading(&self.root)
    }

    fn run_bytes(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        let out = self
            .command()
            .args(args)
            .output()
            .map_err(|e| format!("cannot run git: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "git {}: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(out.stdout)
    }

    fn run(&self, args: &[&str]) -> Result<String, String> {
        Ok(String::from_utf8_lossy(&self.run_bytes(args)?).into_owned())
    }

    /// What Git answers to this input.
    fn ask(&self, args: &[&str], input: String) -> Result<Output, String> {
        let mut child = self
            .command()
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot run git: {e}"))?;
        let mut stdin = child.stdin.take().expect("piped");
        let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
        let out = child.wait_with_output().map_err(|e| format!("git {}: {e}", args.join(" ")))?;
        // Where Git stopped before it took all of it in, its answer lacks some.
        let _ = writer.join();
        Ok(out)
    }

    /// The commit that a revision names.
    pub fn rev_parse(&self, rev: &str) -> Result<String, String> {
        Ok(self.run(&["rev-parse", "--verify", &format!("{rev}^{{commit}}")])?.trim().to_string())
    }

    pub fn exists(&self, rev: &str) -> bool {
        self.rev_parse(rev).is_ok()
    }

    pub fn merge_base(&self, a: &str, b: &str) -> Result<String, String> {
        Ok(self.run(&["merge-base", a, b])?.trim().to_string())
    }

    /// The branch checked out, if HEAD names one.
    pub fn branch(&self) -> Option<String> {
        let name = self.run(&["symbolic-ref", "--quiet", "--short", "HEAD"]).ok()?;
        Some(name.trim().to_string()).filter(|n| !n.is_empty())
    }

    /// The address of the repository that this one was cloned from, as its
    /// settings have it. Git asks nobody for that.
    pub fn origin(&self) -> Option<String> {
        let url = self.run(&["config", "--get", "remote.origin.url"]).ok()?;
        Some(url.trim().to_string()).filter(|u| !u.is_empty())
    }

    /// How many commits a range such as `a..b` holds. Without the end of the
    /// revisions, here and in `commits`, Git would look for a file of that name
    /// where it finds no such revision.
    pub fn count(&self, range: &str) -> Result<usize, String> {
        let n = self.run(&["rev-list", "--count", range, "--"])?;
        n.trim().parse().map_err(|e| format!("git rev-list --count {range}: {e}"))
    }

    /// The files of the working copy that Git does not ignore, tracked or not,
    /// relative to the root. A name that leads out of it is left out. Git says
    /// which are tracked, and which of the others it ignores, but goes through
    /// no directory for it: it would look into every repository on its way,
    /// and one that somebody prepared could lead it to another machine.
    pub fn working_files(&self) -> Result<Vec<String>, String> {
        // Windows takes a name in any case for the same file.
        let same = |path: &str| if cfg!(windows) { path.to_lowercase() } else { path.to_string() };
        let mut plain = HashMap::new();
        let mut files = BTreeSet::new();
        let (mut tracked, mut entered) = (HashSet::new(), HashSet::new());
        let mut dirs = vec![String::new()];
        for entry in split_nul(&self.run_bytes(&["ls-files", "--stage", "-z"])?) {
            // `<mode> <identifier> <stage>`, a tab, and the path.
            let Some((about, path)) = entry.split_once('\t') else { continue };
            if !names::lies_in(&self.root, path, &mut plain) {
                continue;
            }
            for (at, _) in path.match_indices('/') {
                if entered.insert(same(&path[..at])) {
                    dirs.push(path[..at].to_string());
                }
            }
            // A submodule is a directory of another repository.
            if about.starts_with("160000 ") {
                entered.insert(same(path));
            } else {
                tracked.insert(same(path));
                files.insert(path.to_string());
            }
        }
        while !dirs.is_empty() {
            let mut found = Vec::new();
            for dir in dirs.drain(..) {
                for entry in std::fs::read_dir(self.root.join(&dir)).into_iter().flatten().flatten() {
                    let (Ok(kind), name) = (entry.file_type(), entry.file_name()) else { continue };
                    let path = format!("{}{}", under(&dir), name.to_string_lossy());
                    let known = if kind.is_dir() { &entered } else { &tracked };
                    if name.eq_ignore_ascii_case(".git") || known.contains(&same(&path)) {
                        continue;
                    }
                    // A directory with a `.git` belongs to a repository of its
                    // own. What is neither file, link nor directory is no file
                    // to Git either.
                    if kind.is_dir() && entry.path().join(".git").symlink_metadata().is_err() {
                        found.push((path, true));
                    } else if kind.is_file() || kind.is_symlink() {
                        found.push((path, false));
                    }
                }
            }
            let ignored = self.ignored(&found)?;
            for (path, is_dir) in found.into_iter().filter(|(path, _)| !ignored.contains(path)) {
                if is_dir {
                    dirs.push(path);
                } else if names::lies_in(&self.root, &path, &mut plain) {
                    files.insert(path);
                }
            }
        }
        Ok(files.into_iter().collect())
    }

    /// Those of these files and directories that Git ignores.
    fn ignored(&self, paths: &[(String, bool)]) -> Result<HashSet<String>, String> {
        if paths.is_empty() {
            return Ok(HashSet::new());
        }
        // Behind `./`, a colon at the start of a name is no sign to Git.
        let out = self.ask(
            &["check-ignore", "-z", "--stdin"],
            paths.iter().map(|(path, _)| format!("./{path}\0")).collect(),
        )?;
        // It ends with 1 where it ignores none of them.
        if !matches!(out.status.code(), Some(0 | 1)) {
            return Err(format!("git check-ignore: {}", String::from_utf8_lossy(&out.stderr).trim()));
        }
        Ok(split_nul(&out.stdout).iter().filter_map(|path| Some(path.strip_prefix("./")?.to_string())).collect())
    }

    /// The files of a revision: the identifier of each one's content, by its
    /// path from the root. A submodule is none.
    pub fn tree(&self, rev: &str) -> Result<BTreeMap<String, String>, String> {
        let entries = split_nul(&self.run_bytes(&["ls-tree", "-r", "-z", rev]).map_err(|e| self.failed(e))?);
        // `<mode> <type> <identifier>`, a tab, and the path.
        let file = |entry: &String| {
            let (about, path) = entry.split_once('\t')?;
            let (_, id) = about.split_once(" blob ")?;
            Some((path.to_string(), id.to_string()))
        };
        Ok(entries.iter().filter_map(file).collect())
    }

    /// The contents with these identifiers, in their order, read in one run
    /// of `git cat-file --batch`.
    pub fn contents<S: AsRef<str>>(&self, ids: &[S]) -> Result<Vec<Vec<u8>>, String> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let out = self.ask(&["cat-file", "--batch"], ids.iter().map(|id| format!("{}\n", id.as_ref())).collect())?;
        let mut rest = out.stdout.as_slice();
        let mut found = Vec::with_capacity(ids.len());
        for id in ids.iter().map(AsRef::as_ref) {
            let Some((content, after)) = answered(rest) else {
                let said = String::from_utf8_lossy(&out.stderr);
                let why = said.lines().last().map(|line| format!(": {line}")).unwrap_or_default();
                return Err(self.failed(format!("git cat-file: the object {id} is missing{why}")));
            };
            found.push(content.to_vec());
            rest = after;
        }
        Ok(found)
    }

    /// The files of a revision whose paths start with `prefix`, with their
    /// contents.
    pub fn files_at(&self, rev: &str, prefix: &str) -> Result<BTreeMap<String, Vec<u8>>, String> {
        let tree = self.tree(rev)?;
        let (paths, ids): (Vec<String>, Vec<String>) = tree.into_iter().filter(|(p, _)| p.starts_with(prefix)).unzip();
        Ok(paths.into_iter().zip(self.contents(&ids)?).collect())
    }

    /// The files under `dir` at a revision, relative to `dir`, with their
    /// text.
    pub fn dir_at(&self, rev: &str, dir: &str) -> Result<BTreeMap<String, String>, String> {
        let prefix = under(dir);
        let files = self.files_at(rev, &prefix)?;
        Ok(files
            .into_iter()
            .map(|(p, b)| (p[prefix.len()..].to_string(), String::from_utf8_lossy(&b).into_owned()))
            .collect())
    }

    /// The first parents of the main line up to `rev` that changed one of
    /// these files and directories, or anything where the root is one of them,
    /// oldest first (FDS-INTEROP.MAINLINE-02, step 3).
    pub fn first_parent_log<S: AsRef<str>>(&self, rev: &str, paths: &[S]) -> Result<Vec<Commit>, String> {
        let paths = paths.iter().map(|path| or_all(path.as_ref()));
        self.log(&["--first-parent", "--reverse", rev, "--"].into_iter().chain(paths).collect::<Vec<_>>())
    }

    /// The commits of a range, newest first.
    pub fn commits(&self, range: &str) -> Result<Vec<Commit>, String> {
        self.log(&[range, "--"])
    }

    /// The commits that `git rev-list` gives for these arguments.
    fn log(&self, args: &[&str]) -> Result<Vec<Commit>, String> {
        // Each field ends with a NUL, which no commit holds.
        const FIELDS: [&str; 4] = [
            // The names of files are no patterns.
            "--literal-pathspecs",
            "rev-list",
            "--encoding=UTF-8",
            "--format=%H%x00%P%x00%an%x00%ae%x00%cI%x00%B%x00",
        ];
        let out = self.run(&[&FIELDS[..], args].concat()).map_err(|e| self.failed(e))?;
        let fields: Vec<&str> = out.split('\0').collect();
        Ok(fields
            .chunks_exact(6)
            .map(|f| Commit {
                // After the line that `git rev-list` puts before each commit.
                id: f[0].rsplit('\n').next().unwrap_or_default().to_string(),
                parent: f[1].split_whitespace().next().map(str::to_string),
                author: f[2].to_string(),
                email: f[3].to_string(),
                time: f[4].to_string(),
                message: f[5].trim().to_string(),
            })
            .collect())
    }

    /// The files under `dir` whose contents differ between `base` and `head`,
    /// or the working copy when `head` is `None`, renames found, by their
    /// paths. They are compared here. Git would look for their attributes in
    /// the working copy, even between two revisions, and through a link that
    /// stands there in the place of a directory.
    pub fn changes(&self, base: &str, head: Option<&str>, dir: &str) -> Result<Vec<Change>, String> {
        let prefix = under(dir);
        match head {
            Some(head) => self.changes_between(base, head, &prefix),
            None => self.changes_here(base, &prefix),
        }
    }

    /// As `changes`, from one revision to another, as Git finds them. Files
    /// with the same identifier hold the same, so only those that are gone or
    /// new are read.
    fn changes_between(&self, base: &str, head: &str, prefix: &str) -> Result<Vec<Change>, String> {
        let (mut gone, mut come) = (self.tree(base)?, self.tree(head)?);
        let mut altered = Vec::new();
        gone.retain(|path, id| {
            let now = come.remove(path);
            if now.as_ref().is_some_and(|now| now != id) && path.starts_with(prefix) {
                altered.push(path.clone());
            }
            now.is_none()
        });
        let read = |files: BTreeMap<String, String>| {
            let (paths, ids): (Vec<_>, Vec<_>) = files.into_iter().filter(|(p, _)| p.starts_with(prefix)).unzip();
            Ok::<_, String>(paths.into_iter().zip(self.contents(&ids)?.into_iter().map(unified)).collect())
        };
        Ok(told(altered, read(gone)?, read(come)?))
    }

    /// As `changes`, up to the files as they stand, and as Git finds them once
    /// all of them are committed. Its own comparison passes them through the
    /// filters that the settings of the repository name, so they are compared
    /// here, whichever way their lines end.
    fn changes_here(&self, base: &str, prefix: &str) -> Result<Vec<Change>, String> {
        let mut gone: BTreeMap<String, Vec<u8>> =
            self.files_at(base, prefix)?.into_iter().map(|(p, text)| (p, unified(text))).collect();
        let (mut altered, mut come) = (Vec::new(), BTreeMap::new());
        for path in self.working_files()?.into_iter().filter(|p| p.starts_with(prefix)) {
            let file = self.root.join(&path);
            // Git lists one that is deleted too.
            if !file.is_file() {
                continue;
            }
            let now = unified(std::fs::read(&file).map_err(|e| format!("{path}: {e}"))?);
            match gone.remove(&path) {
                Some(before) if before == now => {}
                Some(_) => altered.push(path),
                None => {
                    come.insert(path, now);
                }
            }
        }
        Ok(told(altered, gone, come))
    }

    /// An error of Git's, with what to do about it where the clone is a
    /// partial one, for which Git would have fetched what it lacks.
    fn failed(&self, error: String) -> String {
        const PARTIAL: &str = r"^(extensions\.partialclone|remote\..*\.(promisor|partialclonefilter))$";
        match self.run(&["config", "--get-regexp", PARTIAL]) {
            Ok(_) => format!(
                "{error}. This clone is a partial one, and reqman lets Git fetch nothing: if you made the clone \
                 yourself, `git fetch --refetch --no-filter` brings all that it lacks"
            ),
            Err(_) => error,
        }
    }
}

/// What the paths of the files under `dir` start with.
fn under(dir: &str) -> String {
    match dir.trim_end_matches('/') {
        "" | "." => String::new(),
        dir => format!("{dir}/"),
    }
}

/// A directory as Git takes one, which has no name for the root.
fn or_all(dir: &str) -> &str {
    if dir.is_empty() { "." } else { dir }
}

/// The content at the start of what `git cat-file --batch` answers, and the
/// rest: a line that ends with its size, the content, and a line end. There is
/// none where Git lacks the object, or stopped.
fn answered(rest: &[u8]) -> Option<(&[u8], &[u8])> {
    let line = rest.iter().position(|&b| b == b'\n')?;
    let size: usize = std::str::from_utf8(&rest[..line]).ok()?.rsplit(' ').next()?.parse().ok()?;
    let content = rest.get(line + 1..)?.get(..size)?;
    Some((content, rest.get(line + 1 + size + 1..)?))
}

/// A text whose lines end with `\n` alone.
fn unified(text: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let mut rest = text.into_iter().peekable();
    while let Some(b) = rest.next() {
        if b != b'\r' || rest.peek() != Some(&b'\n') {
            out.push(b);
        }
    }
    out
}

/// The changes by their paths, from the files that are altered, and from those
/// that are gone and new, some of which are the same under another path.
fn told(altered: Vec<String>, mut gone: BTreeMap<String, Vec<u8>>, mut come: BTreeMap<String, Vec<u8>>) -> Vec<Change> {
    let plain = |status: char| move |path: String| Change { status, path, old_path: None };
    let mut out: Vec<Change> = altered.into_iter().map(plain('M')).collect();
    for (old, new) in renames(&gone, &come) {
        gone.remove(&old);
        come.remove(&new);
        out.push(Change { status: 'R', path: new, old_path: Some(old) });
    }
    out.extend(gone.into_keys().map(plain('D')));
    out.extend(come.into_keys().map(plain('A')));
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

/// The files that go on under another path, as (old, new), as Git finds them:
/// pairs that hold the same for half of the longer one or more, counted by
/// lines, and by pieces of 64 bytes of a long one. The pairs most alike come
/// first, but before them those that keep their name and three quarters.
fn renames(gone: &BTreeMap<String, Vec<u8>>, come: &BTreeMap<String, Vec<u8>>) -> Vec<(String, String)> {
    /// The pieces of a text, each with the bytes that it takes in all.
    fn pieces(text: &[u8]) -> HashMap<&[u8], usize> {
        let mut out = HashMap::new();
        for piece in text.split_inclusive(|&b| b == b'\n').flat_map(|line| line.chunks(64)) {
            *out.entry(piece).or_default() += piece.len();
        }
        out
    }
    fn name(path: &str) -> Option<&str> {
        path.rsplit('/').next()
    }
    let (gone, come): (Vec<_>, Vec<_>) = (gone.iter().collect(), come.iter().collect());
    let mut holders: HashMap<&[u8], Vec<(usize, usize)>> = HashMap::new();
    for (i, (_, text)) in gone.iter().enumerate() {
        pieces(text).into_iter().for_each(|(piece, n)| holders.entry(piece).or_default().push((i, n)));
    }
    let mut pairs = Vec::new();
    for (j, (new, text)) in come.iter().enumerate() {
        let mut shared = vec![0; gone.len()];
        for (piece, n) in pieces(text) {
            holders.get(piece).into_iter().flatten().for_each(|&(i, m)| shared[i] += n.min(m));
        }
        for (i, same) in shared.into_iter().enumerate() {
            let (old, before) = gone[i];
            let longer = before.len().max(text.len());
            if same > 0 && 2 * same >= longer {
                let renamed = name(old) != name(new);
                pairs.push((renamed || 4 * same < 3 * longer, Reverse(same * 60_000 / longer), renamed, i, j));
            }
        }
    }
    pairs.sort();
    let (mut left, mut right) = (vec![true; gone.len()], vec![true; come.len()]);
    pairs.retain(|&(.., i, j)| left[i] && right[j] && {
        (left[i], right[j]) = (false, false);
        true
    });
    pairs.into_iter().map(|(.., i, j)| (gone[i].0.clone(), come[j].0.clone())).collect()
}

fn split_nul(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coauthor_trailers() {
        let m = "Fix it\n\nCo-Authored-By: An Agent 1.0 <agent@example.org>\nco-authored-by: Bob <bob@example.org>";
        let c = coauthors(m);
        assert_eq!(c.len(), 2);
        assert_eq!(c[0], ("An Agent 1.0".to_string(), "agent@example.org".to_string()));
    }
}

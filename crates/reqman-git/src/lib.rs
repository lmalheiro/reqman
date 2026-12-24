//! Reading a repository: revisions, trees, files, and the first parents of
//! the main line (SDS-ARCH.CRATES-02). This release runs the `git` program
//! rather than linking a library of its own, and finds it, as the other
//! programs that reqman runs, with `programs`.

// IMP-GIT.MAINLINE-01: satisfy FDS-INTEROP.MAINLINE-02 partial: steps 3 and 4 on the first parents of the main line, read through the git program; the service, its index and step 1's submission are left for later

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub mod programs;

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
    /// The repository that holds `start`.
    pub fn discover(start: &Path) -> Result<Repo, String> {
        let out = programs::command("git")
            .arg("-C")
            .arg(start)
            .args(["rev-parse", "--show-toplevel"])
            .output()
            .map_err(|e| format!("cannot run git: {e}"))?;
        if !out.status.success() {
            return Err(format!("{} is not in a git repository", start.display()));
        }
        let root = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok(Repo {
            root: PathBuf::from(root),
        })
    }

    fn command(&self) -> Command {
        let mut c = programs::command("git");
        c.arg("-C").arg(&self.root);
        c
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

    /// The commit that a revision names.
    pub fn rev_parse(&self, rev: &str) -> Result<String, String> {
        Ok(self.run(&["rev-parse", "--verify", &format!("{rev}^{{commit}}")])?.trim().to_string())
    }

    pub fn exists(&self, rev: &str) -> bool {
        self.rev_parse(rev).is_ok()
    }

    /// The commit's time, in ISO 8601.
    pub fn commit_time(&self, rev: &str) -> Result<String, String> {
        Ok(self.run(&["show", "-s", "--format=%cI", rev])?.trim().to_string())
    }

    pub fn merge_base(&self, a: &str, b: &str) -> Result<String, String> {
        Ok(self.run(&["merge-base", a, b])?.trim().to_string())
    }

    /// The branch checked out, if HEAD names one.
    pub fn branch(&self) -> Option<String> {
        let name = self.run(&["symbolic-ref", "--quiet", "--short", "HEAD"]).ok()?;
        Some(name.trim().to_string()).filter(|n| !n.is_empty())
    }

    /// How many commits a range such as `a..b` holds.
    pub fn count(&self, range: &str) -> Result<usize, String> {
        let n = self.run(&["rev-list", "--count", range])?;
        n.trim().parse().map_err(|e| format!("git rev-list --count {range}: {e}"))
    }

    /// The files of the working copy that git does not ignore, tracked or
    /// not, relative to the root.
    pub fn working_files(&self) -> Result<Vec<String>, String> {
        let mut files = split_nul(&self.run_bytes(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"])?);
        files.sort();
        files.dedup();
        Ok(files)
    }

    /// The files of a revision, relative to the root.
    pub fn tree_files(&self, rev: &str) -> Result<Vec<String>, String> {
        Ok(split_nul(&self.run_bytes(&["ls-tree", "-r", "-z", "--name-only", rev])?))
    }

    /// The content of files at a revision, read in one run of
    /// `git cat-file --batch`.
    pub fn read_at(&self, rev: &str, paths: &[String]) -> Result<BTreeMap<String, Vec<u8>>, String> {
        let mut child = self
            .command()
            .args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot run git: {e}"))?;
        let mut input = String::new();
        for p in paths {
            input.push_str(&format!("{rev}:{p}\n"));
        }
        let mut stdin = child.stdin.take().expect("piped");
        let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
        let out = child.wait_with_output().map_err(|e| format!("git cat-file: {e}"))?;
        writer
            .join()
            .map_err(|_| "git cat-file: the writer failed".to_string())?
            .map_err(|e| format!("git cat-file: {e}"))?;
        let data = out.stdout;
        let mut result = BTreeMap::new();
        let mut i = 0;
        for p in paths {
            let Some(nl) = data[i..].iter().position(|&b| b == b'\n') else {
                break;
            };
            let header = String::from_utf8_lossy(&data[i..i + nl]).to_string();
            i += nl + 1;
            if header.ends_with(" missing") {
                continue;
            }
            let size: usize = header
                .rsplit(' ')
                .next()
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| format!("git cat-file: an unexpected header `{header}`"))?;
            result.insert(p.clone(), data[i..i + size].to_vec());
            i += size + 1;
        }
        Ok(result)
    }

    /// The files under `dir` at a revision, relative to `dir`, with their
    /// text.
    pub fn dir_at(&self, rev: &str, dir: &str) -> Result<BTreeMap<String, String>, String> {
        let prefix = if dir.is_empty() || dir == "." {
            String::new()
        } else {
            format!("{}/", dir.trim_end_matches('/'))
        };
        let files: Vec<String> = self
            .tree_files(rev)?
            .into_iter()
            .filter(|f| f.starts_with(&prefix))
            .collect();
        let blobs = self.read_at(rev, &files)?;
        Ok(blobs
            .into_iter()
            .map(|(p, b)| (p[prefix.len()..].to_string(), String::from_utf8_lossy(&b).into_owned()))
            .collect())
    }

    /// The first parents of the main line up to `rev` that changed `dir`,
    /// oldest first (FDS-INTEROP.MAINLINE-02, step 2).
    pub fn first_parent_log(&self, rev: &str, dir: &str) -> Result<Vec<Commit>, String> {
        let out = self.run(&[
            "log",
            "--first-parent",
            "--reverse",
            "--format=%H%x1f%P%x1f%an%x1f%ae%x1f%cI%x1f%B%x1e",
            rev,
            "--",
            dir,
        ])?;
        Ok(out
            .split('\u{1e}')
            .filter(|r| !r.trim().is_empty())
            .filter_map(|r| {
                let f: Vec<&str> = r.trim_start_matches('\n').splitn(6, '\u{1f}').collect();
                if f.len() < 6 {
                    return None;
                }
                Some(Commit {
                    id: f[0].to_string(),
                    parent: f[1].split_whitespace().next().map(str::to_string),
                    author: f[2].to_string(),
                    email: f[3].to_string(),
                    time: f[4].to_string(),
                    message: f[5].trim().to_string(),
                })
            })
            .collect())
    }

    /// The commits of a range, newest first.
    pub fn commits(&self, range: &str) -> Result<Vec<Commit>, String> {
        let out = self.run(&["log", "--format=%H%x1f%P%x1f%an%x1f%ae%x1f%cI%x1f%B%x1e", range])?;
        Ok(out
            .split('\u{1e}')
            .filter(|r| !r.trim().is_empty())
            .filter_map(|r| {
                let f: Vec<&str> = r.trim_start_matches('\n').splitn(6, '\u{1f}').collect();
                (f.len() == 6).then(|| Commit {
                    id: f[0].to_string(),
                    parent: f[1].split_whitespace().next().map(str::to_string),
                    author: f[2].to_string(),
                    email: f[3].to_string(),
                    time: f[4].to_string(),
                    message: f[5].trim().to_string(),
                })
            })
            .collect())
    }

    /// The files under `dir` that differ between `base` and `head`, or the
    /// working copy when `head` is `None`, renames found.
    pub fn changes(&self, base: &str, head: Option<&str>, dir: &str) -> Result<Vec<Change>, String> {
        let mut args = vec!["diff", "--name-status", "-z", "-M", base];
        if let Some(h) = head {
            args.push(h);
        }
        args.push("--");
        args.push(dir);
        let raw = self.run_bytes(&args)?;
        let fields = split_nul(&raw);
        let mut out = Vec::new();
        let mut i = 0;
        while i < fields.len() {
            let status = fields[i].chars().next().unwrap_or('M');
            if status == 'R' || status == 'C' {
                if i + 2 >= fields.len() {
                    break;
                }
                out.push(Change {
                    status,
                    old_path: Some(fields[i + 1].clone()),
                    path: fields[i + 2].clone(),
                });
                i += 3;
            } else {
                if i + 1 >= fields.len() {
                    break;
                }
                out.push(Change {
                    status,
                    path: fields[i + 1].clone(),
                    old_path: None,
                });
                i += 2;
            }
        }
        if head.is_none() {
            let untracked = split_nul(&self.run_bytes(&["ls-files", "-z", "--others", "--exclude-standard", "--", dir])?);
            for p in untracked {
                out.push(Change {
                    status: 'A',
                    path: p,
                    old_path: None,
                });
            }
        }
        Ok(out)
    }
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

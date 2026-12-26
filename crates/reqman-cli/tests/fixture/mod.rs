//! A project of its own in a temporary directory, in which the tests run
//! reqman's commands as somebody would.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Fixture {
    pub dir: tempfile::TempDir,
}

/// What a command answered.
pub struct Out {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Fixture {
    /// An empty directory.
    pub fn empty() -> Fixture {
        Fixture::empty_in(&std::env::temp_dir())
    }

    pub fn empty_in(above: &Path) -> Fixture {
        Fixture { dir: tempfile::tempdir_in(above).expect("a temporary directory") }
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }

    pub fn write(&self, rel: &str, text: &str) {
        let p = self.path(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    pub fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.path(rel)).unwrap()
    }

    /// Replaces `from` by `to` in a file of the fixture.
    pub fn edit(&self, rel: &str, from: &str, to: &str) {
        let text = self.read(rel);
        assert!(text.contains(from), "{rel} holds no `{from}`");
        self.write(rel, &text.replacen(from, to, 1));
    }

    pub fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(self.dir.path())
            .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Ann Author")
            .env("GIT_AUTHOR_EMAIL", "ann@example.org")
            .env("GIT_COMMITTER_NAME", "Ann Author")
            .env("GIT_COMMITTER_EMAIL", "ann@example.org")
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    pub fn commit_all(&self, message: &str, coauthor: Option<&str>) {
        self.git(&["add", "-A"]);
        let message = match coauthor {
            Some(c) => format!("{message}\n\nCo-Authored-By: {c}"),
            None => message.to_string(),
        };
        self.git(&["commit", "-q", "-m", &message]);
    }

    pub fn reqman(&self, args: &[&str]) -> Out {
        self.reqman_from(self.dir.path(), args)
    }

    /// Runs reqman as if it started in a directory: from there it finds the
    /// specification, and the files that `args` name. It starts in another one.
    pub fn reqman_from(&self, dir: &Path, args: &[&str]) -> Out {
        let elsewhere = tempfile::tempdir().unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_reqman"))
            .current_dir(elsewhere.path())
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("reqman runs");
        Out {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }
}

#[track_caller]
pub fn assert_has(out: &Out, needle: &str) {
    assert!(out.stdout.contains(needle), "expected `{needle}` in:\n{}\n{}", out.stdout, out.stderr);
}

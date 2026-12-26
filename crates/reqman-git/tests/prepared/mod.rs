//! Repositories as somebody could hand them over, in an archive: with settings
//! and hooks that name programs for Git to start. Here each program notes its
//! name once it runs. The tests of the clients take this module too.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// Git as anybody would run it, without the settings of whoever runs the
/// tests, and whatever the defaults of its version are.
pub fn git(dir: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=Ann Author", "-c", "user.email=ann@example.org"])
        .args(["-c", "protocol.file.allow=always", "-c", "safe.bareRepository=all"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::null())
        .output()
        .expect("git runs")
}

/// What Git says, where it must succeed.
pub fn said(dir: &Path, args: &[&str]) -> String {
    let out = git(dir, args);
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

/// Makes a link, unless the system refuses that, as Windows does without a
/// right for it. Wine says that it made one, and makes none.
pub fn link(to: impl AsRef<Path>, at: &Path) -> bool {
    let to = to.as_ref();
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(to, at);
    #[cfg(windows)]
    let made = if at.parent().unwrap().join(to).is_dir() {
        std::os::windows::fs::symlink_dir(to, at)
    } else {
        std::os::windows::fs::symlink_file(to, at)
    };
    made.is_ok() && at.is_symlink()
}

/// The programs that settings name.
pub struct Programs {
    dir: tempfile::TempDir,
}

impl Programs {
    pub fn new() -> Programs {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("ran")).unwrap();
        Programs { dir }
    }

    /// A program that notes its name, and does what `then` says; its path, as
    /// a setting takes it.
    pub fn named(&self, name: &str, then: &str) -> String {
        let at = |p: PathBuf| p.display().to_string().replace('\\', "/");
        let ran = at(self.dir.path().join("ran").join(name));
        let program = self.dir.path().join(name);
        std::fs::write(&program, format!("#!/bin/sh\n: > '{ran}'\n{then}\n")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        at(program)
    }

    /// Those that ran since it was asked last.
    pub fn ran(&self) -> Vec<String> {
        let notes = std::fs::read_dir(self.dir.path().join("ran")).unwrap().map(|e| e.unwrap().path());
        let mut out: Vec<String> = notes
            .map(|note| {
                std::fs::remove_file(&note).unwrap();
                note.file_name().unwrap().to_string_lossy().into_owned()
            })
            .collect();
        out.sort();
        out
    }
}

/// Adds to the settings of the repository at `root`.
pub fn set(root: &Path, settings: &str) {
    let file = root.join(".git/config");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(file, format!("{text}\n{settings}")).unwrap();
}

/// Names a program wherever Git looks for one as it reads a repository, or
/// compares it with the files. The commit checked out gets a signature, and
/// the files another time than the index has.
pub fn prepare(root: &Path, programs: &Programs) {
    let commit = said(root, &["cat-file", "commit", "HEAD"]);
    let (head, message) = commit.split_once("\n\n").unwrap();
    let signature = "gpgsig -----BEGIN PGP SIGNATURE-----\n \n iQ==\n =AAAA\n -----END PGP SIGNATURE-----";
    let file = programs.dir.path().join("signed");
    std::fs::write(&file, format!("{head}\n{signature}\n\n{message}\n")).unwrap();
    let signed = said(root, &["hash-object", "-t", "commit", "-w", &file.display().to_string()]);
    said(root, &["update-ref", "HEAD", &signed]);
    for path in said(root, &["ls-files"]).lines() {
        let text = std::fs::read(root.join(path)).unwrap();
        std::fs::write(root.join(path), text).unwrap();
    }

    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    for hook in ["post-index-change", "reference-transaction", "pre-commit", "post-commit", "fsmonitor-watchman"] {
        std::fs::copy(programs.named(&format!("hook-{hook}"), ""), hooks.join(hook)).unwrap();
    }
    std::fs::create_dir_all(root.join(".git/info")).unwrap();
    std::fs::write(root.join(".git/info/attributes"), "* filter=its diff=its\n").unwrap();
    let p = |name: &str, then: &str| programs.named(name, then);
    let settings = [
        format!("[core]\n\tfsmonitor = {}\n\tpager = {}", p("fsmonitor", "printf '\\0'"), p("pager", "cat")),
        "[log]\n\tshowSignature = true".to_string(),
        format!("[gpg]\n\tprogram = {}", p("gpg", "false")),
        format!(
            "[filter \"its\"]\n\tclean = {}\n\tsmudge = {}\n\trequired = true",
            p("clean", "cat"),
            p("smudge", "cat")
        ),
        format!("[diff]\n\texternal = {}", p("diff-external", "")),
        format!("[diff \"its\"]\n\tcommand = {}\n\ttextconv = {}", p("diff-command", ""), p("textconv", "cat \"$1\"")),
        // Hooks of the settings themselves, as Git takes them from 2.54.
        format!("[hook \"its\"]\n\tcommand = {}", p("hook-of-settings", "")),
        "\tevent = post-index-change\n\tevent = reference-transaction\n\tevent = pre-commit".to_string(),
    ];
    set(root, &(settings.join("\n") + "\n"));
}

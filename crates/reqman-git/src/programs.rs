//! The programs that reqman runs, Git first among them: its installation's
//! own copy where there is one, the system's otherwise (FDS-ARCH.PROGRAMS-02).
//!
//! The installer for Windows holds the programs under its own directory. A
//! Debian package holds none, since the system's archive brings them, and a
//! build of reqman's sources has no installation: the system's are used.

// IMP-GIT.PROGRAMS-01: satisfy FDS-ARCH.PROGRAMS-02 partial: steps 1 to 3 and the failures: where each program is looked for, and the PATH that it starts with

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The directories of programs that an installation may hold, relative to
/// its own directory.
pub const CARRIED: &[&str] = &[
    "tex/bin/windows",
    "tex/bin/x86_64-linux",
    "tex/bin/aarch64-linux",
    "poppler/bin",
    "python",
    "graphviz/bin",
    "git/cmd",
];

/// The directories of programs of reqman's installation that exist.
pub fn installed() -> &'static [PathBuf] {
    static FOUND: OnceLock<Vec<PathBuf>> = OnceLock::new();
    FOUND.get_or_init(|| {
        let exe = std::env::current_exe().and_then(dunce::canonicalize);
        exe.ok().and_then(|e| Some(e.parent()?.to_path_buf())).map(|d| carried(&d)).unwrap_or_default()
    })
}

/// The directories of programs that an installation beside an executable's
/// directory holds: in that directory itself, or under `lib/reqman` beside
/// it, as on Linux.
pub fn carried(exe_dir: &Path) -> Vec<PathBuf> {
    let homes = [exe_dir.to_path_buf(), exe_dir.join("../lib/reqman")];
    homes.iter().flat_map(|home| CARRIED.iter().map(move |d| home.join(d))).filter(|d| d.is_dir()).collect()
}

/// Where a program is: in the installation, else on the system's `PATH`.
pub fn find(name: &str) -> Option<PathBuf> {
    find_in(name, installed(), std::env::var_os("PATH").as_deref())
}

/// Where a program is: in one of `dirs`, else in a directory of `path`.
pub fn find_in(name: &str, dirs: &[PathBuf], path: Option<&OsStr>) -> Option<PathBuf> {
    let listed = absolute(path);
    let names = names(name);
    dirs.iter().chain(&listed).flat_map(|d| names.iter().map(move |n| d.join(n))).find(|p| runs(p))
}

/// The directories of a `PATH` that it names absolutely. One that it names
/// relatively, such as `.`, lies in whatever directory reqman works in, such
/// as a specification's repository, whose programs reqman never starts.
fn absolute(path: Option<&OsStr>) -> Vec<PathBuf> {
    path.map(|p| std::env::split_paths(p).filter(|d| d.is_absolute()).collect()).unwrap_or_default()
}

/// The names that a program goes by on this system.
fn names(name: &str) -> Vec<String> {
    let mut out = vec![name.to_string()];
    if cfg!(windows) {
        // An embeddable Python is `python`, whatever its version.
        let plain = if name == "python3" { "python" } else { name };
        out = vec![format!("{plain}.exe"), format!("{name}.exe"), name.to_string()];
        out.dedup();
    }
    out
}

/// Whether a file is a program that can be started.
fn runs(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else { return false };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

/// The `PATH` for a program that reqman starts: the installation's
/// directories, then the system's.
pub fn path() -> OsString {
    path_with(installed(), std::env::var_os("PATH").as_deref())
}

pub fn path_with(dirs: &[PathBuf], path: Option<&OsStr>) -> OsString {
    std::env::join_paths(dirs.iter().chain(&absolute(path))).unwrap_or_default()
}

/// A command that starts a program as `find` finds it, with the `PATH` of
/// `path`. A program that neither holds keeps its name, and is looked for
/// on that `PATH` alone, so that starting it fails as it would have.
pub fn command(name: &str) -> Command {
    let mut c = Command::new(find(name).map_or_else(|| OsString::from(name), PathBuf::into_os_string));
    c.env("PATH", path());
    // The desktop client has no console that the program could share: Windows
    // would open one for it, in a window over the client's.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program that does nothing, under `name` in `dir`.
    fn program(dir: &Path, name: &str) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let file = dir.join(names(name).remove(0));
        std::fs::write(&file, "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        file
    }

    // IMP-TEST.PROGRAMS-01: satisfy TC-ARCH.PROGRAMS-02 partial: steps 1 to 3
    #[test]
    fn the_installation_comes_before_the_system() {
        let root = tempfile_dir();
        let exe = root.join("reqman");
        let carried_git = program(&exe.join("git/cmd"), "git");
        let system = root.join("usr/bin");
        let system_git = program(&system, "git");
        let path = std::env::join_paths([&system]).unwrap();

        let dirs = carried(&exe);
        assert_eq!(dirs, vec![exe.join("git/cmd")]);
        assert_eq!(find_in("git", &dirs, Some(&path)), Some(carried_git));
        // Without an installation, the system's.
        assert_eq!(find_in("git", &[], Some(&path)), Some(system_git));
        assert_eq!(find_in("pdflatex", &dirs, Some(&path)), None);

        // What a program starts in turn comes from the installation first.
        let given: Vec<PathBuf> = std::env::split_paths(&path_with(&dirs, Some(&path))).collect();
        assert_eq!(given, vec![exe.join("git/cmd"), system]);

        // As on Linux, under lib/reqman beside the directory of programs.
        let bin = root.join("opt/bin");
        let tex = program(&root.join("opt/lib/reqman/tex/bin/x86_64-linux"), "pdflatex");
        std::fs::create_dir_all(&bin).unwrap();
        let dirs = carried(&bin);
        assert_eq!(dirs.len(), 1);
        let found = find_in("pdflatex", &dirs, None).map(|p| dunce::canonicalize(p).unwrap());
        assert_eq!(found, Some(dunce::canonicalize(&tex).unwrap()));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_relative_directory_of_the_path_holds_no_program() {
        let root = tempfile_dir();
        let path = std::env::join_paths([root.clone(), ".".into(), "bin".into(), PathBuf::new()]).unwrap();
        assert_eq!(absolute(Some(&path)), vec![root.clone()]);
        let given: Vec<PathBuf> = std::env::split_paths(&path_with(&[], Some(&path))).collect();
        assert_eq!(given, vec![root.clone()]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_file_that_cannot_run_is_no_program() {
        let root = tempfile_dir();
        std::fs::write(root.join("git"), "").unwrap();
        let path = std::env::join_paths([&root]).unwrap();
        assert_eq!(find_in("git", &[], Some(&path)), None);
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// A directory of its own for a test, as this crate has no dependency
    /// that makes one.
    fn tempfile_dir() -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("reqman-programs-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}

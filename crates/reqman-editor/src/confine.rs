//! Holds a program to the files that it needs, with the system's help.
//!
//! The LaTeX of a specification is a program of whoever wrote it. LaTeX's own
//! settings keep it from writing elsewhere, and leave ways to read any file of
//! the machine: pdfTeX's `\pdfobj file` puts one into the PDF, and so into the
//! picture made of that, and since TeX Live 2026 even `\input` takes one. Where
//! the system can, it therefore closes everything else to the program. On
//! Linux that is Landlock, from version 5.13 on. It binds one thread, and what
//! that thread starts. Windows has nothing of the kind here yet, so there the
//! user answers for what LaTeX draws (`consent`).

// IMP-EDITOR.CONFINE-01: satisfy REQ-INTEROP.SANDBOX-01 partial: on Linux, the files, and the network as far as the kernel holds it; on other systems LaTeX's own settings alone keep it from writing elsewhere and from running programs, and a shared editor draws nothing

use std::path::PathBuf;

/// What a program may open.
#[derive(Clone, Debug, Default)]
pub struct Reach {
    /// The directories and files of the programs, to read and to run.
    pub programs: Vec<PathBuf>,
    /// Those that it may only read.
    pub read: Vec<PathBuf>,
    /// Those that it may also write.
    pub write: Vec<PathBuf>,
}

/// Does something, such as to start a program and wait for it, within a
/// reach. Where the system cannot hold it there, it does nothing, and says
/// why.
#[cfg(target_os = "linux")]
pub fn within<T: Send>(reach: &Reach, f: impl FnOnce() -> T + Send) -> Result<T, String> {
    let bound = || -> Result<T, String> {
        bind(reach)?;
        Ok(f())
    };
    // The thread stays bound for good, so it is one of its own.
    std::thread::scope(|s| match std::thread::Builder::new().spawn_scoped(s, bound) {
        Ok(thread) => thread.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
        Err(e) => Err(format!("no thread for it: {e}")),
    })
}

#[cfg(target_os = "linux")]
fn bind(reach: &Reach) -> Result<(), String> {
    use landlock::{
        ABI, Access, AccessFs, AccessNet, Ruleset, RulesetAttr, RulesetCreatedAttr, RulesetStatus, Scope,
        path_beneath_rules,
    };
    // An older kernel holds the program to what it knows of these.
    const KNOWN: ABI = ABI::V10;
    let run = AccessFs::from_read(KNOWN);
    let read = run & !AccessFs::Execute;
    let write = AccessFs::from_all(KNOWN) & !AccessFs::Execute;
    let status = Ruleset::default()
        .handle_access(AccessFs::from_all(KNOWN))
        .and_then(|r| r.handle_access(AccessNet::from_all(KNOWN)))
        .and_then(|r| r.scope(Scope::from_all(KNOWN)))
        .and_then(|r| r.create())
        // What does not exist is left out.
        .and_then(|r| r.add_rules(path_beneath_rules(&reach.programs, run)))
        .and_then(|r| r.add_rules(path_beneath_rules(&reach.read, read)))
        .and_then(|r| r.add_rules(path_beneath_rules(&reach.write, write)))
        .and_then(|r| r.restrict_self())
        .map_err(|e| format!("Landlock: {e}"))?;
    match status.ruleset {
        RulesetStatus::NotEnforced => Err("this kernel has no Landlock, or it is switched off".to_string()),
        _ => Ok(()),
    }
}

#[cfg(not(target_os = "linux"))]
pub fn within<T: Send>(_: &Reach, _: impl FnOnce() -> T + Send) -> Result<T, String> {
    Err("reqman knows how to hold LaTeX to its files on Linux only".to_string())
}

/// Whether the system can hold a program to a reach, or why it cannot.
pub fn holds() -> Result<(), String> {
    within(&Reach { programs: vec!["/".into()], ..Reach::default() }, || ())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::fs;
    use std::process::{Command, Stdio};

    #[test]
    fn a_program_opens_what_it_is_given_and_nothing_else() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        for name in ["own", "given", "other"] {
            fs::create_dir(at(name)).unwrap();
            fs::write(at(name).join("text"), name).unwrap();
        }
        let system = ["/usr", "/bin", "/lib", "/lib64", "/etc/ld.so.cache", "/nix/store"].map(PathBuf::from).to_vec();
        let reach = Reach { programs: system, read: vec![at("given")], write: vec![at("own"), "/dev/null".into()] };
        let shell = |script: &str| {
            let mut c = Command::new("sh");
            c.args(["-c", script]).current_dir(at("own")).stdin(Stdio::null()).stderr(Stdio::null());
            within(&reach, || c.output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()))
        };
        let said = |script: &str| shell(script).unwrap().unwrap();
        if let Err(why) = shell("true") {
            return eprintln!("Not checked: {why}");
        }
        assert_eq!(said("cat text ../given/text ../other/text"), "owngiven");
        assert_eq!(said("for d in . ../given ../other; do (echo x > $d/made) && echo $d; done"), ".\n");
        assert!(at("own").join("made").exists() && !at("given").join("made").exists());
        // This thread is as free as before.
        assert_eq!(fs::read_to_string(at("other").join("text")).unwrap(), "other");
        fs::write(at("other").join("made"), "").unwrap();
    }
}

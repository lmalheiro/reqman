//! Reading a repository that somebody else prepared: none of the programs that
//! its settings and its hooks name starts. Each test first has Git, run as
//! anybody would, start the programs, which shows that they can.

// IMP-TEST.GITREAD-01: satisfy TC-INTEROP.GITREAD-02 partial: steps 1 to 3 on the reading itself, and the last repository of step 7; the clients' tests open such a repository
// IMP-TEST.ELSEWHERE-04: satisfy TC-INTEROP.ELSEWHERE-01 partial: step 4 for one name of another machine, on each system; names.rs has the others

use reqman_git::Repo;
use std::path::{Path, PathBuf};

mod prepared;
use prepared::{Programs, git, prepare, said, set};

/// A repository whose main line is a commit behind the one checked out, and
/// whose files have gone on from that.
fn repository(dir: &Path) -> PathBuf {
    let root = dunce::canonicalize(dir).unwrap().join("spec");
    std::fs::create_dir_all(root.join("docs")).unwrap();
    let write = |path: &str, text: &str| std::fs::write(root.join(path), text).unwrap();
    said(&root, &["init", "-q", "-b", "main"]);
    write("docs/a.md", "one\ntwo\n");
    write("docs/b.md", "alpha\nbeta\ngamma\n");
    said(&root, &["add", "-A"]);
    said(&root, &["commit", "-qm", "First"]);
    said(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    write("docs/a.md", "one\ntwo\nthree\n");
    said(&root, &["commit", "-qam", "Second"]);
    root
}

/// Calls everything that reads the repository around `start`, as far as it can
/// be read.
fn read_all(start: &Path) -> Result<(), String> {
    const MAIN: &str = "refs/remotes/origin/main";
    let repo = Repo::discover(start)?;
    let range = format!("{MAIN}..HEAD");
    let _ = (repo.exists(MAIN), repo.exists("nothing"), repo.rev_parse("HEAD"), repo.branch(), repo.origin());
    let _ = (repo.merge_base("HEAD", MAIN), repo.count(&range), repo.working_files());
    let _ = (repo.tree(MAIN), repo.files_at("HEAD", ""), repo.files_at(MAIN, "docs/"), repo.dir_at(MAIN, "docs"));
    let _ = (repo.first_parent_log("HEAD", &["docs"]), repo.commits(&range));
    let _ = (repo.changes(MAIN, Some("HEAD"), "docs"), repo.changes(MAIN, None, "docs"), repo.changes(MAIN, None, ""));
    Ok(())
}

#[test]
fn no_program_that_its_settings_or_hooks_name_starts() {
    let dir = tempfile::tempdir().unwrap();
    let root = repository(dir.path());
    let programs = Programs::new();
    prepare(&root, &programs);

    git(&root, &["log", "-1"]);
    git(&root, &["status"]);
    git(&root, &["diff", "refs/remotes/origin/main"]);
    let ran = programs.ran();
    for name in ["gpg", "fsmonitor", "clean", "diff-command", "hook-post-index-change"] {
        assert!(ran.iter().any(|r| r == name), "Git starts {name}, which the settings name: {ran:?}");
    }
    // The files another time than the index has, once more.
    std::fs::write(root.join("docs/a.md"), "one\ntwo\nthree\n").unwrap();

    read_all(&root.join("docs")).unwrap();
    assert_eq!(programs.ran(), [""; 0]);
}

#[test]
fn a_partial_clone_fetches_nothing() {
    // The ways for a clone to name the program that fetches what it lacks.
    type Settings = fn(&Programs) -> String;
    let ways: [(&str, Settings); 5] = [
        ("upload-pack", |p| format!("\turl = .\n\tuploadpack = {}\n", p.named("upload-pack", "false"))),
        ("ssh", |p| format!("\turl = ssh://host.invalid/x\n[core]\n\tsshCommand = {}\n", p.named("ssh", "false"))),
        ("ext", |p| format!("\turl = ext::{} x\n[protocol \"ext\"]\n\tallow = always\n", p.named("ext", "false"))),
        // A helper for a transport of its own, which an alias stands for.
        ("alias", |p| {
            let alias = p.named("alias", "false");
            format!("\turl = x\n\tvcs = its\n[alias]\n\tremote-its = !{alias}\n[protocol]\n\tallow = always\n")
        }),
        // One that no alias stands for, until Git corrects its name.
        ("corrected", |p| {
            let alias = p.named("corrected", "false");
            let correct = "[help]\n\tautocorrect = immediate\n[protocol]\n\tallow = always\n";
            format!("\turl = x\n\tvcs = no such\n[alias]\n\tremote-no-such = !{alias}\n{correct}")
        }),
    ];
    for (name, settings) in ways {
        for lost in ["docs/b.md", "docs", ""] {
            let dir = tempfile::tempdir().unwrap();
            let root = repository(dir.path());
            let programs = Programs::new();
            let remote = "[remote \"origin\"]\n\tpromisor = true\n\tpartialclonefilter = blob:none\n";
            let format = "[core]\n\trepositoryformatversion = 1\n[extensions]\n\tpartialClone = origin\n";
            set(&root, &format!("{format}{remote}{}", settings(&programs)));
            // The earlier commit lacks a file, a directory or its whole tree.
            let object = said(&root, &["rev-parse", &format!("refs/remotes/origin/main:{lost}")]);
            let file = root.join(".git/objects").join(&object[..2]).join(&object[2..]);
            // Git keeps its objects from being written to, and Windows such a
            // file from being removed.
            let mut writable = std::fs::metadata(&file).unwrap().permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            writable.set_readonly(false);
            std::fs::set_permissions(&file, writable).unwrap();
            std::fs::remove_file(&file).unwrap();

            git(&root, &["cat-file", "-p", &object]);
            assert_eq!(programs.ran(), [name], "Git starts the program that the settings name, without {lost:?}");

            read_all(&root).unwrap();
            assert_eq!(programs.ran(), [""; 0], "{name}, without {lost:?}");
            let refused = Repo::discover(&root).unwrap().dir_at("refs/remotes/origin/main", "docs").unwrap_err();
            assert!(refused.contains("`git fetch --refetch --no-filter`"), "{name}, without {lost:?}: {refused}");
        }
    }
}

#[test]
fn a_directory_laid_out_as_a_repository_is_none() {
    // As a clone can bring it: no path of its holds `.git`.
    let dir = tempfile::tempdir().unwrap();
    let root = repository(dir.path());
    let programs = Programs::new();
    let bare = root.join("docs");
    said(&root, &["init", "-q", "--bare", "docs"]);
    let settings = format!("[core]\n\tbare = false\n\tworktree = .\n\tfsmonitor = {}\n", programs.named("fsmonitor", ""));
    std::fs::write(bare.join("config"), format!("[core]\n\trepositoryformatversion = 0\n{settings}")).unwrap();
    git(&bare, &["ls-files", "--others"]);
    assert_eq!(programs.ran(), ["fsmonitor"], "Git takes the directory for a repository");

    assert_eq!(Repo::discover(&bare).unwrap().root, root);
    read_all(&bare).unwrap();
    assert_eq!(programs.ran(), [""; 0]);

    // Nor is one that has a `.git` which is no repository.
    let alone = dunce::canonicalize(dir.path()).unwrap().join("alone");
    std::fs::rename(&bare, &alone).unwrap();
    std::fs::create_dir(alone.join(".git")).unwrap();
    git(&alone, &["ls-files", "--others"]);
    assert_eq!(programs.ran(), ["fsmonitor"]);
    Repo::discover(&alone).unwrap_err();
    assert_eq!(programs.ran(), [""; 0]);
}

#[test]
fn another_repository_in_the_project_is_not_looked_into() {
    // An archive can bring one, and a clone cannot.
    let dir = tempfile::tempdir().unwrap();
    let root = repository(dir.path());
    let another = root.join("docs/another");
    for part in ["objects", "refs"] {
        std::fs::create_dir_all(another.join(".git").join(part)).unwrap();
    }
    std::fs::write(another.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(another.join("c.md"), "one\n").unwrap();
    // It says where the rest of it lies, which can be on another machine. Git
    // reads that, and gives up where nothing is said.
    std::fs::write(another.join(".git/commondir"), "").unwrap();
    let others = git(&root, &["ls-files", "--others"]);
    assert!(!others.status.success(), "Git looks into it: {}", String::from_utf8_lossy(&others.stdout));

    read_all(&root).unwrap();
    assert_eq!(Repo::discover(&root).unwrap().working_files().unwrap(), ["docs/a.md", "docs/b.md"]);
}

#[test]
fn a_repository_that_names_another_machine_is_not_read_on_windows() {
    let dir = tempfile::tempdir().unwrap();
    let root = repository(dir.path());
    set(&root, "[core]\n\texcludesFile = //host.invalid/share/x\n");
    let found = Repo::discover(&root.join("docs")).map(|repo| repo.root);
    if cfg!(windows) {
        let why = "its setting core.excludesfile names a file on another machine: //host.invalid/share/x";
        assert_eq!(found, Err(why.to_string()));
    } else {
        // Elsewhere, it is the name of a file of this machine, and there is
        // none.
        assert_eq!(found, Ok(root.clone()));
        read_all(&root).unwrap();
    }
}

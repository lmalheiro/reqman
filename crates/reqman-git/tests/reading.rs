//! Reading ordinary repositories: which one holds a directory, the files and
//! the commits of a revision, and the files that differ from it.

// IMP-TEST.GITREAD-02: satisfy TC-INTEROP.GITREAD-01 partial: steps 4 and 5, and step 6 on a clone of a small repository

use reqman_git::{Change, Repo};
use std::path::{Path, PathBuf};

mod prepared;
use prepared::{said, set};

/// A repository with one commit, whose files are these.
fn repository(root: &Path, files: &[(&str, &str)]) -> Repo {
    std::fs::create_dir_all(root).unwrap();
    said(root, &["init", "-q", "-b", "main"]);
    files.iter().for_each(|(path, text)| write(root, path, text));
    commit(root, "First");
    Repo::discover(root).unwrap()
}

fn write(root: &Path, path: &str, text: impl AsRef<[u8]>) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn commit(root: &Path, message: &str) {
    said(root, &["add", "-A"]);
    said(root, &["commit", "-q", "-m", message]);
}

/// A temporary directory, by its real path.
fn temporary() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dunce::canonicalize(dir.path()).unwrap();
    (dir, path)
}

#[test]
fn a_repository_is_found_from_a_directory_of_its_work_tree() {
    let (_dir, at) = temporary();
    let root = at.join("plain");
    let repo = repository(&root, &[("docs/deep/a.md", "one\n")]);
    assert_eq!(repo.root, root);
    let found = |start: &Path| Repo::discover(start).map(|r| r.root);
    assert_eq!(found(&root.join("docs/deep")), Ok(root.clone()));

    // A linked work tree, also of a repository that has no other, a submodule,
    // and a repository kept elsewhere.
    said(&root, &["worktree", "add", "-q", "../linked"]);
    assert_eq!(found(&at.join("linked/docs")), Ok(at.join("linked")));
    said(&at, &["clone", "-q", "--bare", "plain", "plain.git"]);
    said(&at.join("plain.git"), &["worktree", "add", "-q", "../alone"]);
    assert_eq!(found(&at.join("alone/docs")), Ok(at.join("alone")));
    // The submodule is laid out as by `git submodule add`, a script that hangs
    // in Wine.
    let outer = repository(&at.join("outer"), &[("b.md", "two\n")]).root;
    std::fs::create_dir(outer.join(".git/modules")).unwrap();
    said(&outer, &["clone", "-q", "--separate-git-dir=.git/modules/within", "../plain", "within"]);
    said(&outer.join("within"), &["config", "core.worktree", "../../../within"]);
    assert_eq!(found(&outer.join("within/docs")), Ok(outer.join("within")));
    std::fs::create_dir(at.join("apart")).unwrap();
    said(&at.join("apart"), &["init", "-q", "--separate-git-dir=../kept"]);
    assert_eq!(found(&at.join("apart")), Ok(at.join("apart")));

    // A directory `.git` that holds nothing is not one, and the repository
    // around it is found.
    std::fs::create_dir_all(root.join("empty/.git")).unwrap();
    assert_eq!(found(&root.join("empty")), Ok(root.clone()));
    // What Git says of one that it cannot read, in whichever language.
    write(&root, "broken/.git", "nothing of Git's\n");
    let why = found(&root.join("broken")).unwrap_err();
    assert!(!why.is_empty() && !why.contains("is not in a git repository") && !why.contains("fatal: "), "{why}");

    // None holds the files that its settings place elsewhere, nor does one
    // without a work tree.
    std::fs::create_dir(at.join("none")).unwrap();
    let none = format!("{} is not in a git repository", at.join("none").display());
    assert_eq!(found(&at.join("none")), Err(none));
    for (name, settings) in [("above", "worktree = ../.."), ("elsewhere", "worktree = ../../plain"), ("bare", "bare = true")] {
        let root = at.join(name);
        repository(&root, &[("a.md", "one\n")]);
        set(&root, &format!("[core]\n\t{settings}\n"));
        let why = found(&root).unwrap_err();
        assert!(why.starts_with("its settings place the files elsewhere"), "{name}: {why}");
    }
}

#[test]
fn the_files_of_a_revision_are_read_whole() {
    let (_dir, root) = temporary();
    let repo = repository(
        &root,
        &[("docs/é ñ.md", "accents\n"), ("docs/empty.md", ""), ("docs/no end", "last line"), ("src/x.rs", "fn x() {}\r\n")],
    );
    write(&root, "docs/bytes", [0u8, 255, b'\n', 0]);
    // A submodule that is not checked out.
    std::fs::create_dir(root.join("docs/module")).unwrap();
    let module = format!("160000,{},docs/module", repo.rev_parse("HEAD").unwrap());
    said(&root, &["update-index", "--add", "--cacheinfo", &module]);
    commit(&root, "Second");
    assert!(said(&root, &["ls-tree", "HEAD", "docs/module"]).starts_with("160000 commit "));

    let files = repo.files_at("HEAD", "docs/").unwrap();
    let texts: Vec<(&str, &[u8])> = files.iter().map(|(p, b)| (p.as_str(), b.as_slice())).collect();
    // The submodule is no file.
    let expected: [(&str, &[u8]); 4] = [
        ("docs/bytes", &[0, 255, b'\n', 0]),
        ("docs/empty.md", b""),
        ("docs/no end", b"last line"),
        ("docs/é ñ.md", "accents\n".as_bytes()),
    ];
    assert_eq!(texts, expected);
    let under = repo.dir_at("HEAD", "docs").unwrap();
    assert_eq!(under.keys().collect::<Vec<_>>(), ["bytes", "empty.md", "no end", "é ñ.md"]);
    assert_eq!(repo.dir_at("HEAD", "").unwrap().len(), 5);
    assert_eq!(repo.dir_at("HEAD~1", "docs").unwrap().len(), 3);
    assert!(repo.dir_at("nothing", "docs").unwrap_err().starts_with("git ls-tree"));

    // A name may hold a line end, where the system has such names.
    #[cfg(unix)]
    {
        write(&root, "odd/a\nHEAD:src/x.rs", "its own\n");
        write(&root, "odd/b", "another\n");
        commit(&root, "Third");
        let odd = repo.dir_at("HEAD", "odd").unwrap();
        assert_eq!(odd["a\nHEAD:src/x.rs"], "its own\n");
        assert_eq!(odd["b"], "another\n");
    }
}

#[test]
fn commits_are_read_as_they_were_written() {
    let (_dir, at) = temporary();
    let repo = repository(&at, &[("spec/a.md", "one\n")]);
    let first = repo.rev_parse("HEAD").unwrap();
    write(&at, "src/x.rs", "fn x() {}\n");
    commit(&at, "Beside the specification");
    write(&at, "spec/a.md", "two\n");
    // Characters that a program could take for its own separators.
    let message = "Alter it\n\nA body\u{1e}with\u{1f}marks.\n\nCo-Authored-By: An Agent <agent@example.org>";
    commit(&at, message);
    // A commit in another encoding, read by one who has asked for that.
    write(&at, "spec/a.md", "three\n");
    std::fs::write(at.join("message"), b"Ren\xe9 alters it\n").unwrap();
    said(&at, &["add", "spec"]);
    said(&at, &["-c", "i18n.commitEncoding=ISO-8859-1", "commit", "-q", "-F", "message"]);
    std::fs::remove_file(at.join("message")).unwrap();
    set(&at, "[i18n]\n\tlogOutputEncoding = ISO-8859-1\n");

    let log = repo.first_parent_log("HEAD", "spec").unwrap();
    let said: Vec<&str> = log.iter().map(|c| c.message.as_str()).collect();
    assert_eq!(said, ["First", message, "René alters it"]);
    assert_eq!((log[0].id.as_str(), log[0].parent.as_deref()), (first.as_str(), None));
    assert_eq!((log[1].author.as_str(), log[1].email.as_str()), ("Ann Author", "ann@example.org"));
    assert_eq!(log[1].coauthors(), [("An Agent".to_string(), "agent@example.org".to_string())]);
    assert!(log[1].time.len() >= "2026-12-25T10:00:00Z".len() && log[1].time.contains('T'), "{}", log[1].time);
    assert_eq!(log[2].id, repo.rev_parse("HEAD").unwrap());
    // A specification may be at the root, and then every commit is its own.
    assert_eq!(repo.first_parent_log("HEAD", "").unwrap().len(), 4);
    // The newest first, of a range.
    let range = repo.commits(&format!("{first}..HEAD")).unwrap();
    assert_eq!(range.iter().map(|c| &c.message[..5]).collect::<Vec<_>>(), ["René"; 1].iter().chain(&["Alter", "Besid"]).copied().collect::<Vec<_>>());
    assert_eq!(repo.count(&format!("{first}..HEAD")), Ok(3));
}

#[test]
fn the_working_copy_differs_as_it_does_once_committed() {
    let (_dir, at) = temporary();
    let page = |name: &str| (1..20).map(|i| format!("line {i} of {name}\n")).collect::<String>();
    let names: Vec<String> = ('a'..='l').map(|c| format!("spec/{c}.md")).collect();
    let mut files: Vec<(&str, String)> = names.iter().map(|n| (n.as_str(), page(n))).collect();
    files.push((".gitignore", "*.log\n".to_string()));
    files.push(("src/x.rs", "fn x() {}\n".to_string()));
    let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
    let repo = repository(&at, &files);
    let base = repo.rev_parse("HEAD").unwrap();
    let base = base.as_str();
    assert_eq!(repo.changes(base, None, "spec").unwrap(), []);

    // Altered, by one line and by nothing but how its lines end.
    write(&at, "spec/a.md", page("spec/a.md").replace("line 3 ", "line three "));
    write(&at, "spec/b.md", page("spec/b.md").replace('\n', "\r\n"));
    // Renamed: as it is, with some lines altered, with too many, and to
    // another directory, where two are as much alike.
    let rename = |from: &str, to: &str, text: String| {
        std::fs::remove_file(at.join(from)).unwrap();
        write(&at, to, text);
    };
    rename("spec/c.md", "spec/c2.md", page("spec/c.md"));
    rename("spec/d.md", "spec/d2.md", page("spec/d.md").replace("line 1 ", "row 1 "));
    rename("spec/e.md", "spec/e2.md", page("spec/e.md").replace("line ", "row "));
    rename("spec/f.md", "spec/moved/f.md", page("spec/f.md"));
    write(&at, "spec/moved/f2.md", page("spec/f.md"));
    // Staged, deleted, added, ignored, and outside of the directory.
    said(&at, &["mv", "spec/g.md", "spec/g2.md"]);
    std::fs::remove_file(at.join("spec/h.md")).unwrap();
    said(&at, &["rm", "-q", "spec/i.md"]);
    write(&at, "spec/new.md", "Something else altogether.\n");
    write(&at, "spec/run.log", "ignored\n");
    write(&at, "spec/empty.md", "");
    write(&at, "src/x.rs", "fn y() {}\n");
    said(&at, &["add", "spec/new.md"]);

    let here = repo.changes(base, None, "spec").unwrap();
    let all = repo.changes(base, None, "").unwrap();
    // As where Git writes the ends of lines for Windows.
    set(&at, "[core]\n\tautocrlf = input\n");
    commit(&at, "Second");
    let sorted = |mut changes: Vec<Change>| {
        changes.sort_by(|a, b| a.path.cmp(&b.path));
        changes
    };
    assert_eq!(here, sorted(repo.changes(base, Some("HEAD"), "spec").unwrap()));
    assert_eq!(all, sorted(repo.changes(base, Some("HEAD"), "").unwrap()));
    let told: Vec<String> = here
        .iter()
        .map(|c| format!("{}{}{}", c.status, c.old_path.as_deref().map(|p| format!(" {p}")).unwrap_or_default(), format_args!(" {}", c.path)))
        .collect();
    let expected = [
        "M spec/a.md", "R spec/c.md spec/c2.md", "R spec/d.md spec/d2.md", "D spec/e.md", "A spec/e2.md", "A spec/empty.md",
        "R spec/g.md spec/g2.md", "D spec/h.md", "D spec/i.md", "R spec/f.md spec/moved/f.md", "A spec/moved/f2.md", "A spec/new.md",
    ];
    assert_eq!(told, expected);
    assert_eq!(all.len(), here.len() + 1);
}

#[test]
fn a_partial_clone_says_what_it_lacks() {
    let (_dir, at) = temporary();
    let origin = repository(&at.join("origin"), &[("spec/a.md", "one\n"), ("spec/b.md", "two\n")]);
    set(&origin.root, "[uploadpack]\n\tallowFilter = true\n\tallowAnySHA1InWant = true\n");
    write(&origin.root, "spec/a.md", "three\n");
    commit(&origin.root, "Second");
    for (name, filter) in [("files", "blob:none"), ("trees", "tree:0")] {
        let from = format!("file://{}{}", if cfg!(windows) { "/" } else { "" }, origin.root.display()).replace('\\', "/");
        said(&at, &["clone", "-q", &format!("--filter={filter}"), &from, name]);
        let repo = Repo::discover(&at.join(name)).unwrap();
        // What is checked out is there.
        assert_eq!(repo.dir_at("HEAD", "spec").unwrap()["a.md"], "three\n");
        assert_eq!(repo.changes("HEAD", None, "spec").unwrap(), []);
        let why = repo.dir_at("HEAD~1", "spec").unwrap_err();
        assert!(why.contains("This clone is a partial one") && why.contains("`git fetch --refetch --no-filter`"), "{why}");
        // What it says to do brings the rest.
        said(&repo.root, &["fetch", "-q", "--refetch", "--no-filter"]);
        assert_eq!(repo.dir_at("HEAD~1", "spec").unwrap()["a.md"], "one\n");
    }
}

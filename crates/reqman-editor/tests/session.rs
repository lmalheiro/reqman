//! The editor's work on LaTeX sources, in a small repository of its own.

// IMP-TEST.EDITCHECK-01: satisfy TC-EDIT.VALIDATE-02 partial: steps 1 and 2, on what the editor's local server answers; the page itself has no automatic test yet
// IMP-TEST.INPLACE-01: satisfy TC-EDIT.INPLACE-03 partial: steps 2 to 4 and 6 to 8 on two small specifications, each laid out in its own way; step 5 for some constructs, without LaTeX's word on them
// IMP-TEST.KEEP-01: satisfy TC-EDIT.KEEP-01 partial: steps 3 to 5; step 6 is in shared.rs, and steps 1 and 2, in the browser, have no automatic test yet
// IMP-TEST.PLACED-01: satisfy TC-EDIT.PLACE-01 partial: steps 1, 2, 5 and 6, on what the session answers and writes
// IMP-TEST.PROPOSE-01: satisfy TC-EDIT.PROPOSE-02 partial: step 5, in three tests; steps 1, 3, 4 and 6 are in starts.rs of reqman-ui, and the message of step 2 has no automatic test yet
// IMP-TEST.INVOLVED-01: satisfy TC-CHECK.INVOLVED-01 partial: step 2, on a small specification; step 1 is in the tests of reqman-core
// IMP-TEST.NOTICE-01: satisfy TC-INTEROP.NOTICE-01 partial: steps 1 and 3 to 5, on what the session says; step 2 is in the browser
// IMP-TEST.PDF-01: satisfy TC-VIEW.PDF-02 partial: steps 1 to 5, on what the session says; the requests of steps 1 to 3 are in server.rs, step 6 is in shared.rs, and step 7, in the browser, has no automatic test yet
// IMP-TEST.RENAMED-01: satisfy TC-EDIT.RENAMES-02 partial: steps 1 to 4, and the refusals of step 6, on what the session answers and writes
// IMP-TEST.RENAMEFLOW-01: satisfy TC-EDIT.RENAME-01 partial: steps 1, 2 and 5 to 7, on what the session answers and writes; step 3 is in route.rs of reqman-ui, and step 4 and the page itself have no automatic test yet
// IMP-TEST.CHANGEBASEEDIT-01: satisfy TC-VIEW.CHANGEBASE-01 partial: steps 1, 2, 4 and 5, on what the session finds; step 3 with a local main line for the origin's, and the page's words are in marks.rs of reqman-ui
// IMP-TEST.EXTERNALSEDIT-01: satisfy TC-INTEROP.EXTERNALS-01 partial: steps 1 to 4, on what the session answers and writes; the page itself has no automatic test yet
// IMP-TEST.NOREPO-01: satisfy TC-ARCH.NOREPO-02 partial: steps 1 to 4, on what the session answers and writes; that the page offers no edit is in index.rs of reqman-ui
// IMP-TEST.GITREADEDIT-01: satisfy TC-INTEROP.GITREAD-02 partial: steps 1 and 6, on what the session does and says
// IMP-TEST.WINDOWED-01: satisfy TC-EDIT.SWITCH-02 partial: step 7, the list of the desktop client reaches neither a browser nor somebody signed in
// IMP-TEST.ELSEWHERE-05: satisfy TC-INTEROP.ELSEWHERE-01 partial: steps 1 to 3 in the editor, as it opens a project and while it has one open; the PDF as a file is in server.rs

mod common;
#[path = "../../reqman-git/tests/prepared/mod.rs"]
mod prepared;

use common::{DESIGNS, Fixture, MAIN, NEEDS};
use reqman_api::{self as api, Change, Field, PdfState, Place, Severity};
use reqman_editor::session::{NO_REPOSITORY, Session};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Edits an artifact and saves it.
fn edit(s: &mut Session, key: &str, f: impl FnOnce(&mut api::Draft)) -> api::Saved {
    let doc = s.document(key).unwrap();
    let mut draft = doc.draft;
    f(&mut draft);
    s.save(&api::Save { draft, stamp: doc.stamp }).unwrap_or_else(|e| panic!("{}", e.message))
}

fn artifact<'a>(spec: &'a api::Spec, key: &str) -> &'a api::Artifact {
    spec.artifacts.iter().find(|a| a.key == key).unwrap_or_else(|| panic!("no {key}"))
}

#[test]
fn the_index_holds_the_specification() {
    let f = Fixture::new();
    let s = f.open();
    let spec = s.spec();
    assert_eq!(spec.main, "doc/main.tex");
    assert_eq!(spec.title, "Fixture Specification");
    assert!(spec.base.as_ref().unwrap().label().starts_with("main at "));
    let keys: Vec<&str> = spec.artifacts.iter().map(|a| a.key.as_str()).collect();
    assert_eq!(keys, ["NEED-STORE.KEEP", "NEED-FIND.WORD", "DES-STORE.FILE", "CHK-STORE.FILE"]);
    let sections: Vec<(&str, usize, bool)> =
        spec.sections.iter().map(|s| (s.title.as_str(), s.depth, s.prose)).collect();
    assert_eq!(
        sections,
        [
            ("Needs", 1, false),
            ("Storage", 2, true),
            ("Search", 2, false),
            ("Empty", 2, true),
            ("Designs", 1, false),
            ("Store", 2, false),
        ]
    );
    let need = artifact(&spec, "NEED-STORE.KEEP");
    assert_eq!((need.file.as_str(), need.line, need.domain.as_str()), ("doc/needs.tex", 6, "STORE"));
    assert_eq!(need.text, "The tool shall keep 100 % of the things it is given.");
    assert_eq!(need.obligations.iter().map(|o| o.met).collect::<Vec<_>>(), [false, true]);
    assert_eq!(need.change, Change::None);
    let design = artifact(&spec, "DES-STORE.FILE");
    assert_eq!(design.citations, 1);
    assert!(design.obligations.iter().all(|o| o.met), "the marker and the test case meet them");
    let unmet = &need.problems[0];
    assert_eq!(
        (unmet.rule.as_str(), unmet.severity, unmet.field),
        ("coverage.unmet", Severity::Open, Field::Obligation(0))
    );
}

#[test]
fn the_list_of_the_window_goes_to_its_own_user_alone() {
    let f = Fixture::new();
    let mut s = f.open();
    assert_eq!(s.spec().desktop, None, "a browser is offered nothing of the window");
    let window =
        api::Desktop { recent: vec![api::Recent { title: "Another".into(), path: "/elsewhere/docs/main.tex".into() }] };
    s.in_window(window.clone());
    assert_eq!(s.spec().desktop, Some(window));
    s.work_for(Some(api::User { name: "ana".into(), role: "author".into(), writes: true }));
    assert_eq!(s.spec().desktop, None, "somebody signed in learns nothing of the machine's files");
}

#[test]
fn a_save_that_changes_nothing_offers_no_undo() {
    let f = Fixture::new();
    let mut s = f.open();
    assert!(edit(&mut s, "NEED-STORE.KEEP", |d| d.status = "accepted".into()).undoable);
    // The space at the end of a text says nothing.
    let saved = edit(&mut s, "NEED-FIND.WORD", |d| d.body.push_str(" \n"));
    assert_eq!((saved.key.as_deref(), saved.undoable), (Some("NEED-FIND.WORD"), false));
    assert_eq!(saved.message, "NEED-FIND.WORD-01 is as the files have it already.");
    assert_eq!(saved.spec.undo.as_deref(), Some("the edit of NEED-STORE.KEEP-01"));
}

#[test]
fn a_status_changes_nothing_but_itself_and_undoing_gives_the_bytes_back() {
    let f = Fixture::new();
    let mut s = f.open();
    let saved = edit(&mut s, "NEED-STORE.KEEP", |d| d.status = "accepted".into());
    assert_eq!(saved.message, "Saved NEED-STORE.KEEP-01.");
    assert_eq!(f.read("doc/needs.tex"), NEEDS.replacen("[draft]", "[accepted]", 1));
    assert_eq!(artifact(&saved.spec, "NEED-STORE.KEEP").change, Change::Edited);
    assert_eq!(f.read("doc/designs.tex"), DESIGNS);
    let undone = s.step_back(false).unwrap();
    assert_eq!(undone.message, "Undid the edit of NEED-STORE.KEEP-01.");
    assert_eq!(undone.key.as_deref(), Some("NEED-STORE.KEEP"));
    assert_eq!(f.read("doc/needs.tex"), NEEDS);
    assert_eq!(undone.spec.undo, None);
    s.step_back(true).unwrap();
    assert_eq!(f.read("doc/needs.tex"), NEEDS.replacen("[draft]", "[accepted]", 1));
    assert!(s.step_back(true).is_err());
}

#[test]
fn an_input_that_leads_out_stops_the_reading() {
    let f = Fixture::new();
    let mut s = f.open();
    for name in ["../../outside", "/outside/of/it", "//host.invalid/share/outside"] {
        f.write("doc/main.tex", &MAIN.replace("{designs}", &format!("{{{name}}}")));
        let input = format!("doc/main.tex:15: \\input{{{name}}}");
        let why = format!("{input} leads out of the project's directory, where reqman opens nothing");
        assert_eq!(Session::open(f.path(), None).err(), Some(why.clone()));
        // Where the project is open already, what was read before stays.
        assert!(s.refresh());
        assert_eq!((s.trouble(), s.spec().artifacts.len()), (Some(why.as_str()), 4));
    }
    // One beside the main file's directory is in the project.
    f.write("designs.tex", DESIGNS);
    f.write("doc/main.tex", &MAIN.replace("{designs}", "{../designs}"));
    assert!(s.refresh());
    assert_eq!(s.trouble(), None);
    assert_eq!(artifact(&s.spec(), "DES-STORE.FILE").file, "designs.tex");
    edit(&mut s, "DES-STORE.FILE", |d| d.status = "accepted".into());
    assert_eq!(f.read("designs.tex"), DESIGNS.replacen("[draft]", "[accepted]", 1));
}

#[test]
fn a_link_is_followed_within_the_project_alone() {
    let f = Fixture::new();
    // What the user has elsewhere: code, a document, settings and a source.
    let own = tempfile::tempdir().unwrap();
    let elsewhere = |name: &str, text: &str| {
        std::fs::write(own.path().join(name), text).unwrap();
        own.path().join(name)
    };
    let link = |to: &Path, name: &str| {
        let _ = std::fs::remove_file(f.path().join(name));
        prepared::link(to, &f.path().join(name))
    };
    if !link(&elsewhere("x.rs", "// IMPL-OTHER-01: satisfy DES-STORE.FILE-01 another project's\n"), "src/x.rs") {
        return;
    }
    link(&elsewhere("x.pdf", "%PDF-1.7\n1 0 obj\nstartxref\n9\n%%EOF\n"), "doc/main.pdf");
    let mut s = f.open();
    let citations = |s: &Session| artifact(&s.spec(), "DES-STORE.FILE").citations;
    assert_eq!((citations(&s), s.now().pdf), (1, None), "the project's own marker, and no document");

    // One that stays in the project is another name of the file.
    std::fs::rename(f.path().join("doc/needs.tex"), f.path().join("doc/kept.tex")).unwrap();
    link(Path::new("kept.tex"), "doc/needs.tex");
    assert_eq!((s.reload(), s.trouble()), (false, None));
    edit(&mut s, "NEED-STORE.KEEP", |d| d.status = "accepted".into());
    assert_eq!(f.read("doc/kept.tex"), NEEDS.replacen("[draft]", "[accepted]", 1));
    assert!(f.path().join("doc/needs.tex").is_symlink());

    // A source that leads out while the project is open, and its settings.
    let there = elsewhere("needs.tex", NEEDS);
    link(&there, "doc/needs.tex");
    assert!(s.refresh());
    let why = |name: &str| Some(format!("{name} leads out of the project's directory, where reqman opens nothing"));
    let taken_in = why("doc/main.tex:12: \\input{needs}: doc/needs.tex");
    assert_eq!((s.trouble().map(String::from), Session::open(f.path(), None).err()), (taken_in.clone(), taken_in));
    let doc = s.document("NEED-STORE.KEEP").unwrap();
    s.save(&api::Save { draft: api::Draft { status: "draft".into(), ..doc.draft }, stamp: doc.stamp }).unwrap_err();
    assert_eq!(std::fs::read_to_string(&there).unwrap(), NEEDS, "nothing is written there");
    link(Path::new("kept.tex"), "doc/needs.tex");
    link(&elsewhere("reqman.toml", "[project]\n"), "reqman.toml");
    assert_eq!(Session::open(f.path(), None).err(), why("reqman.toml"));

    // In no repository, the same.
    let f = Fixture::bare();
    prepared::link(own.path().join("x.rs"), &f.path().join("src/x.rs"));
    prepared::link(own.path(), &f.path().join("all"));
    prepared::link("lib.rs", &f.path().join("src/near.rs"));
    assert_eq!(citations(&f.open()), 2, "the project's own marker, by both of its names");
}

#[test]
fn a_save_writes_through_no_link_that_a_project_holds() {
    let f = Fixture::new();
    let own = tempfile::tempdir().unwrap();
    let file = own.path().join("of-the-user");
    std::fs::write(&file, "theirs\n").unwrap();
    // Where the editor once wrote a new text, before it took the place of the
    // earlier one.
    if !prepared::link(&file, &f.path().join("doc/.needs.tex.reqman")) {
        return;
    }
    let mut s = f.open();
    edit(&mut s, "NEED-STORE.KEEP", |d| d.status = "accepted".into());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "theirs\n", "the user's file outside the project");
    assert!(f.path().join("doc/needs.tex").symlink_metadata().unwrap().is_file(), "the source is a file as before");
    assert_eq!(f.read("doc/needs.tex"), NEEDS.replacen("[draft]", "[accepted]", 1));
}

#[test]
fn the_last_hundred_edits_can_be_undone() {
    let f = Fixture::new();
    let mut s = f.open();
    for i in 0..101 {
        edit(&mut s, "NEED-STORE.KEEP", |d| d.status = if i % 2 == 0 { "accepted" } else { "draft" }.into());
    }
    for _ in 0..100 {
        s.step_back(false).unwrap();
    }
    assert_eq!(s.step_back(false).unwrap_err().message, "nothing to undo");
    assert_eq!(f.read("doc/needs.tex"), NEEDS.replacen("[draft]", "[accepted]", 1), "the first edit stays");
    // What is redone is kept to be undone in its turn.
    for _ in 0..100 {
        s.step_back(true).unwrap();
    }
    assert!(s.step_back(true).is_err());
    assert_eq!(s.spec().undo.as_deref(), Some("the edit of NEED-STORE.KEEP-01"));
}

#[test]
fn an_edit_is_made_again_until_another_one_is_saved() {
    let f = Fixture::new();
    let mut s = f.open();
    edit(&mut s, "NEED-FIND.WORD", |d| d.status = "accepted".into());
    edit(&mut s, "NEED-STORE.KEEP", |d| d.title = api::Words::plain("Keep every thing"));
    let written = (f.read("doc/needs.tex"), f.read("doc/designs.tex"));
    s.step_back(false).unwrap();
    assert_eq!(f.read("doc/designs.tex"), DESIGNS);
    assert_eq!(s.spec().redo.as_deref(), Some("the edit that made NEED-STORE.KEEP-02"));
    s.step_back(true).unwrap();
    assert_eq!((f.read("doc/needs.tex"), f.read("doc/designs.tex")), written);
    s.step_back(false).unwrap();
    edit(&mut s, "NEED-FIND.WORD", |d| d.status = "proposed".into());
    assert_eq!(s.spec().redo, None);
    assert_eq!(s.step_back(true).unwrap_err().message, "nothing to redo");
}

#[test]
fn lines_that_end_as_on_windows_go_on_ending_so() {
    // Git for Windows checks out so what the repository holds with `\n`.
    let crlf = |text: &str| text.replace('\n', "\r\n");
    let f = Fixture::new();
    let row = "DES-STORE.FILE-01,NEED-FIND.WORD-01,trace,,By hand\n";
    f.write("doc/main-externals.csv", &format!("Source_ID,Target_ID,Rel_Type,URL,Display\n{row}"));
    f.git(&["add", "-A"]);
    f.git(&["commit", "-qm", "A row"]);
    let files = ["doc/main.tex", "doc/needs.tex", "doc/designs.tex", "doc/main-externals.csv"];
    files.iter().for_each(|file| f.write(file, &crlf(&f.read(file))));
    let mut s = f.open();
    assert!(s.spec().artifacts.iter().all(|a| a.change == Change::None), "the base holds the same words");
    // The new version goes into the other file, and a new name into the rows.
    edit(&mut s, "NEED-STORE.KEEP", |d| {
        assert_eq!(d.body, "The tool shall keep 100\\,\\% of the\nthings it is given.");
        d.body.push_str("\n\nA second\nparagraph.");
    });
    let renamed = |text: &str| {
        crlf(&text.replace("STORE.KEEP-01}", "STORE.KEEP-02}").replace("{USE-STORE.KEEP-02}", "{USE-STORE.KEEP-01}"))
    };
    let longer = NEEDS.replacen("things it is given.\n", "things it is given.\n\nA second\nparagraph.\n", 1);
    assert_eq!((f.read("doc/needs.tex"), f.read("doc/designs.tex")), (renamed(&longer), renamed(DESIGNS)));
    edit(&mut s, "NEED-FIND.WORD", |d| d.subid = "FIND.THING".into());
    let rows = f.read("doc/main-externals.csv");
    assert!(rows.ends_with("Display\r\nDES-STORE.FILE-01,NEED-FIND.THING-01,trace,,By hand\r\n"), "{rows:?}");
    // Undoing gives the bytes back, and another program's work stops it as ever.
    s.step_back(false).unwrap();
    s.step_back(false).unwrap();
    assert_eq!((f.read("doc/needs.tex"), f.read("doc/designs.tex")), (crlf(NEEDS), crlf(DESIGNS)));
    s.step_back(true).unwrap();
    f.write("doc/designs.tex", &format!("{}% From another program.\r\n", f.read("doc/designs.tex")));
    assert!(s.step_back(false).unwrap_err().message.starts_with("doc/designs.tex changed on the disk meanwhile"));
}

#[test]
fn a_file_that_mixes_its_line_ends_keeps_each() {
    let f = Fixture::new();
    let mixed = NEEDS.replacen(".\n", ".\r\n", 2);
    f.write("doc/needs.tex", &mixed);
    let mut s = f.open();
    edit(&mut s, "NEED-FIND.WORD", |d| d.status = "accepted".into());
    let (before, after) = mixed.split_once("NEED-FIND.WORD-01}[draft]").unwrap();
    assert_eq!(f.read("doc/needs.tex"), format!("{before}NEED-FIND.WORD-01}}[accepted]{after}"));
    s.step_back(false).unwrap();
    assert_eq!(f.read("doc/needs.tex"), mixed);
}

#[test]
fn an_edit_of_a_file_that_changed_since_is_not_undone() {
    let f = Fixture::new();
    let mut s = f.open();
    // Its new version changes the references to it in the other file.
    edit(&mut s, "NEED-STORE.KEEP", |d| d.title = api::Words::plain("Keep every thing"));
    f.write("doc/designs.tex", &format!("{}% From another program.\n", f.read("doc/designs.tex")));
    let now = (f.read("doc/needs.tex"), f.read("doc/designs.tex"));
    let refused = s.step_back(false).unwrap_err();
    assert_eq!(refused.message, "doc/designs.tex changed on the disk meanwhile, so this edit can no longer be undone");
    assert_eq!((f.read("doc/needs.tex"), f.read("doc/designs.tex")), now);
}

#[test]
fn an_alteration_takes_the_next_version_once_and_references_follow() {
    let f = Fixture::new();
    let mut s = f.open();
    let doc = s.document("NEED-STORE.KEEP").unwrap();
    let mut draft = doc.draft.clone();
    draft.body = draft.body.replace("things it is given", "things someone gives it");
    let checked = s.check(&draft).unwrap();
    assert_eq!(checked.id, "NEED-STORE.KEEP-02");
    assert_eq!((checked.references, checked.files), (3, 2));
    assert!(checked.html.unwrap().contains("things someone gives it"));
    assert_eq!(f.read("doc/needs.tex"), NEEDS, "a check writes nothing");

    let saved = s.save(&api::Save { draft, stamp: doc.stamp }).unwrap();
    assert_eq!(
        saved.message,
        "Saved NEED-STORE.KEEP-02, which was NEED-STORE.KEEP-01. 3 references in 2 files follow."
    );
    assert_eq!(
        f.read("doc/needs.tex"),
        NEEDS
            .replace("NEED-STORE.KEEP-01", "NEED-STORE.KEEP-02")
            .replace("things it is given", "things someone gives it")
    );
    assert_eq!(f.read("doc/designs.tex"), DESIGNS.replace("NEED-STORE.KEEP-01", "NEED-STORE.KEEP-02"));
    // The design cites it and has to be looked at, but says what it said.
    let design = artifact(&saved.spec, "DES-STORE.FILE");
    assert_eq!((design.id.as_str(), design.change), ("DES-STORE.FILE-01", Change::None));
    assert_eq!(design.affected_by, ["NEED-STORE.KEEP-02 changed"]);
    assert_eq!(artifact(&saved.spec, "NEED-STORE.KEEP").change, Change::Altered);
    let doc = s.document("NEED-STORE.KEEP").unwrap();
    let difference = doc.difference.unwrap();
    assert_eq!(difference.from, "NEED-STORE.KEEP-01");
    assert!(difference.html.contains("<del>") && difference.html.contains("<ins>"), "{}", difference.html);

    // A second alteration stays at version 02, and an undone one goes back.
    let saved = edit(&mut s, "NEED-STORE.KEEP", |d| d.title = api::Words::plain("Keep all things"));
    assert_eq!(saved.message, "Saved NEED-STORE.KEEP-02.");
    edit(&mut s, "NEED-STORE.KEEP", |d| {
        d.title = api::Words::plain("Keep things");
        d.body = "The tool shall keep 100\\,\\% of the\nthings it is given.".into();
    });
    assert_eq!(f.read("doc/needs.tex"), NEEDS);
    assert_eq!(f.read("doc/designs.tex"), DESIGNS);
}

#[test]
fn versions_count_from_the_main_line_whatever_its_name() {
    let f = Fixture::new();
    let versions = |expected: &str, base: &str| {
        let mut s = f.open();
        let id = |s: &mut Session, word: &str| {
            let saved = edit(s, "NEED-FIND.WORD", |d| d.body.push_str(word));
            artifact(&saved.spec, "NEED-FIND.WORD").id.clone()
        };
        let first = id(&mut s, " Fast.");
        f.git(&["commit", "-q", "-a", "-m", "Alter it"]);
        // Altered again before the branch is merged: the same version still.
        assert_eq!([first, id(&mut s, " Faster.")], [expected, expected]);
        assert!(s.spec().base.is_some_and(|b| b.label().starts_with(base)), "{:?}", s.spec().base);
        f.git(&["commit", "-q", "-a", "-m", "Alter it again"]);
    };
    f.git(&["branch", "-m", "master"]);
    f.git(&["switch", "-q", "-c", "work"]);
    versions("NEED-FIND.WORD-02", "master at ");

    // The project's file names it.
    f.write(
        "reqman.toml",
        "[project]\nid = \"01\"\nname = \"T\"\nformat = 1\nreqman = \"0.1.0\"\nmain-branch = \"trunk\"\n",
    );
    f.git(&["branch", "trunk"]);
    versions("NEED-FIND.WORD-03", "trunk at ");
}

#[test]
fn the_page_is_told_what_is_compared_with_what() {
    let f = Fixture::new();
    let mut s = f.open();
    let base = |s: &Session| s.spec().base.expect("a base");
    let start = base(&s);
    let said = |b: &api::Base| (b.line.clone(), b.branch.clone(), b.ahead, b.behind);
    assert_eq!(said(&start), (Some("main".into()), Some("main".into()), 0, 0));
    assert_eq!(start.at, start.head, "on the main line, the base is the commit checked out");

    f.git(&["switch", "-q", "-c", "work"]);
    f.git(&["commit", "-q", "--allow-empty", "-m", "Work"]);
    let before = s.revision();
    assert!(s.refresh() && s.revision() > before, "a commit alone is news");
    let work = base(&s);
    assert_eq!(said(&work), (Some("main".into()), Some("work".into()), 1, 0));
    assert_eq!(work.at, start.at);
    assert_ne!(work.head, start.head);

    f.git(&["switch", "-q", "main"]);
    f.git(&["commit", "-q", "--allow-empty", "-m", "Elsewhere"]);
    f.git(&["switch", "-q", "work"]);
    assert!(s.refresh());
    assert_eq!((base(&s).at, said(&base(&s))), (start.at.clone(), (Some("main".into()), Some("work".into()), 1, 1)));

    f.git(&["switch", "-q", "--detach"]);
    assert!(s.refresh());
    assert_eq!((base(&s).branch, base(&s).head), (None, work.head.clone()));

    std::fs::remove_dir_all(f.path().join(".git")).unwrap();
    assert_eq!(f.open().spec().base, None, "nothing to compare with");
}

#[test]
fn a_specification_opens_from_wherever_it_is_named() {
    let f = Fixture::new();
    let main = dunce::canonicalize(f.path().join("doc/main.tex")).unwrap();
    let names = |start: &std::path::Path, main: Option<&str>| {
        let s = Session::open(start, main.map(std::path::Path::new)).unwrap();
        (s.main_path(), s.spec().base.is_some(), s.others().to_vec())
    };
    let alone = (main.clone(), true, vec![]);
    assert_eq!(names(f.path(), None), alone);
    assert_eq!(names(&f.path().join("src"), None), alone);
    assert_eq!(names(&f.path().join("src"), Some("../doc/main.tex")), alone);
    assert_eq!(names(std::path::Path::new("/"), Some(main.to_str().unwrap())), alone);

    // From a directory that holds its repository, and another specification.
    let above = tempfile::tempdir().unwrap();
    let repository = above.path().join("a");
    common::copy(f.path(), &repository);
    let other = above.path().join("b/deeper/main.tex");
    std::fs::create_dir_all(other.parent().unwrap()).unwrap();
    std::fs::write(&other, common::MAIN).unwrap();
    let main = dunce::canonicalize(repository.join("doc/main.tex")).unwrap();
    assert_eq!(names(above.path(), None), (main, true, vec![dunce::canonicalize(&other).unwrap()]));
    // One that is in no repository has no earlier state to count from.
    std::fs::write(other.with_file_name("needs.tex"), NEEDS).unwrap();
    std::fs::write(other.with_file_name("designs.tex"), DESIGNS).unwrap();
    let (found, based, _) = names(&above.path().join("b"), None);
    assert_eq!((found, based), (dunce::canonicalize(&other).unwrap(), false));
}

#[test]
fn the_documents_hold_no_citations_in_code() {
    // The main file's directory holds only documents. At the root they stand
    // beside the code.
    for dir in ["doc/", ""] {
        let f = Fixture::new();
        if dir.is_empty() {
            for (file, text) in [("main.tex", common::MAIN), ("needs.tex", NEEDS), ("designs.tex", DESIGNS)] {
                std::fs::remove_file(f.path().join("doc").join(file)).unwrap();
                f.write(file, &text.replace("\\begin{document}", "\\reqmanoutdir{out}\n\\begin{document}"));
            }
        }
        std::fs::create_dir_all(f.path().join(dir).join("out")).unwrap();
        for file in ["out/main-links.csv", "main-requirements.json", "main.aux", "package.sty", "draft.tex"] {
            f.write(&format!("{dir}{file}"), "NEED-FIND.WORD-01 NEED-GONE-01\n");
        }
        f.write("main.py", "# NEED-FIND.WORD-01\n");
        let s = f.open();
        assert_eq!(s.main(), format!("{dir}main.tex"));
        let cited = s.document("NEED-FIND.WORD").unwrap().citations;
        let files: Vec<_> = cited.iter().map(|c| c.file.as_str()).collect();
        assert!(files.contains(&"main.py"), "{files:?}");
        assert!(files.iter().all(|f| *f == "main.py" || f.starts_with("src/")), "{files:?}");
        assert!(s.spec().problems.iter().all(|p| p.rule != "code.unknown-citation"), "{:?}", s.spec().problems);
    }
}

/// The rules that a specification breaches, apart from those of writing and
/// coverage.
fn breached(spec: &api::Spec) -> Vec<&str> {
    let all = spec.artifacts.iter().flat_map(|a| &a.problems).chain(&spec.problems);
    all.map(|p| p.rule.as_str()).filter(|r| !r.starts_with("coverage.") && !r.starts_with("writing.")).collect()
}

#[test]
fn the_rules_are_those_that_the_project_sets() {
    let f = Fixture::new();
    f.write("doc/notes.md", "See NEED-GONE-01.\n");
    f.write("doc/designs.tex", &DESIGNS.replace("\\satisfy{NEED", "\\verify{NEED"));
    assert_eq!(breached(&f.open().spec()), ["structure.roles"]);
    // The file says what the project sets, and nothing else.
    for set in
        ["[rules.override.\"structure.roles\"]\non = false\n", "[rules.roles.verify]\ndesign = [\"requirement\"]\n"]
    {
        f.write("reqman.toml", set);
        assert_eq!(breached(&f.open().spec()), [""; 0], "{set}");
    }
    // It sets the rest too, and a directory may hold it.
    std::fs::remove_file(f.path().join("reqman.toml")).unwrap();
    f.write(
        "doc/reqman.toml",
        "[project]\nid = \"01\"\nname = \"T\"\nformat = 1\nreqman = \"0.1.0\"\nmain-branch = \"main\"\n\n\
         [rules]\ndefaults = \"0.1.0\"\ntitle-limit = 4\nvague-terms = []\nescape-clauses = []\n\n\
         [rules.roles.verify]\ndesign = [\"requirement\"]\n",
    );
    let spec = f.open().spec();
    assert_eq!((breached(&spec), spec.title_limit), (vec![], 4));
    // A mistake in that file is told, and not passed over.
    f.write("doc/reqman.toml", "[rules.roles.verify]\ndesign = [\"requirements\"]\n");
    let refused = Session::open(f.path(), None).err().unwrap();
    assert!(refused.starts_with("doc/reqman.toml: line 2, “design = [\"requirements\"]”: "), "{refused}");
}

#[test]
fn the_project_file_gives_a_type_the_role_that_its_declaration_does_not_tell() {
    let f = Fixture::new();
    let main = common::MAIN.replace("{Design: how it works.}", "{How it works.}");
    assert_ne!(main, common::MAIN);
    f.write("doc/main.tex", &main);
    // Without a role of its own, the type is one of requirements, which
    // satisfy nothing.
    assert_eq!(breached(&f.open().spec()), ["structure.roles"]);
    f.write("reqman.toml", "[[type]]\nprefix = \"DES\"\nrole = \"design\"\n");
    let mut s = f.open();
    assert_eq!(breached(&s.spec()), [""; 0]);
    let des = s.spec().types.into_iter().find(|t| t.prefix == "DES").unwrap();
    assert_eq!((des.role.as_str(), des.stereotype.as_str()), ("design", "functionalRequirement"));
    // A type that nothing declares is told, and stops nothing.
    f.write(
        "reqman.toml",
        "[[type]]\nprefix = \"DES\"\nrole = \"design\"\n\n[[type]]\nprefix = \"DSE\"\nrole = \"design\"\n",
    );
    assert!(s.refresh());
    let spec = s.spec();
    assert_eq!((spec.trouble.as_deref(), breached(&spec)), (None, vec!["format.schema"]));
    let told = spec.problems.iter().find(|p| p.rule == "format.schema").unwrap();
    assert_eq!(told.place, "reqman.toml");
    assert!(
        told.message.contains("Gives a role to the type DSE, which doc/main.tex does not declare"),
        "{}",
        told.message
    );
}

#[test]
fn a_change_of_the_project_file_is_followed() {
    let f = Fixture::new();
    f.write("doc/designs.tex", &DESIGNS.replace("\\satisfy{NEED", "\\verify{NEED"));
    let mut s = f.open();
    assert_eq!((breached(&s.spec()), s.refresh()), (vec!["structure.roles"], false));
    let before = s.revision();

    f.write("reqman.toml", "[rules.roles.verify]\ndesign = [\"requirement\"]\n");
    assert!(s.refresh() && s.revision() > before);
    assert_eq!((breached(&s.spec()), s.refresh()), (vec![], false));

    // A mistake leaves the last rules that could be read, and names its line.
    f.write("reqman.toml", "[rules.roles.verify]\ndesigns = [\"requirement\"]\n");
    assert!(s.refresh());
    let told = s.spec().trouble.unwrap();
    assert!(told.starts_with("reqman.toml: line 2, “designs = "), "{told}");
    assert_eq!((breached(&s.spec()), s.refresh()), (vec![], false));
    std::fs::remove_file(f.path().join("reqman.toml")).unwrap();
    assert!(s.refresh());
    assert_eq!((s.spec().trouble, breached(&s.spec())), (None, vec!["structure.roles"]));

    // One that comes to stand elsewhere is found when all is read again.
    f.write("doc/reqman.toml", "[rules.roles.verify]\ndesigns = []\n");
    assert!(s.reload() && s.trouble().is_some_and(|t| t.starts_with("doc/reqman.toml: ")));
    f.write("doc/reqman.toml", "[rules.roles.verify]\ndesign = [\"requirement\"]\n");
    assert!(s.refresh());
    assert_eq!((s.spec().trouble, breached(&s.spec())), (None, vec![]));
}

#[test]
fn a_long_line_is_written_as_long_as_the_sources_keep_theirs() {
    let f = Fixture::new();
    let mut s = f.open();
    let long = "The tool shall find things by any word that their names, their descriptions or their labels hold.";
    let folded = "The tool shall find things by any word that their names, their descriptions or\ntheir labels hold.\n";
    edit(&mut s, "NEED-FIND.WORD", |d| d.body = long.into());
    let written = f.read("doc/needs.tex");
    assert!(written.contains(folded), "{written}");
    // To LaTeX the two say the same, so the same text in one line is no edit.
    let again = edit(&mut s, "NEED-FIND.WORD", |d| d.body = long.into());
    assert_eq!(artifact(&again.spec, "NEED-FIND.WORD").id, "NEED-FIND.WORD-02");
    assert_eq!(f.read("doc/needs.tex"), written);
}

#[test]
fn a_specification_laid_out_in_another_way_keeps_its_layout() {
    // Indented, the obligations first, with the package's own diagrams.
    let needs = r"\section{Storage}

\begin{requirement}{NEED-STORE.KEEP-01}[draft][stakeholderRequirement]{Keep things}

  \localreqdiagram*{need1}{\reqid}{\reqdesc}

  The tool keeps 100\,\% of the
  things it is given, as appropriate.

  \reqdiaglink{overview}{\textit{View the overview.}}

  \reqexpect{refine}{USE-STORE.KEEP-01}{Show someone keeping a thing.}
  \reqcover{satisfy}{DES}
\end{requirement}
";
    let designs = r"\section{Store}

\begin{requirement}{DES-STORE.FILE-01}[draft][functionalRequirement]{One file}

  \localreqdiagram*{des1}{\reqid}{\reqdesc}

  The store is a file (\reqref{NEED-STORE.KEEP-01}).

  \reqcover{satisfy}{IMPL}
  \reqcover{verify}{CHK}

  \satisfy{NEED-STORE.KEEP-01}
\end{requirement}
";
    let f = Fixture::new();
    f.write("doc/needs.tex", needs);
    f.write("doc/designs.tex", designs);
    f.git(&["commit", "-q", "-a", "-m", "Lay it out in another way"]);
    let mut s = f.open();
    let spec = s.spec();
    let need = artifact(&spec, "NEED-STORE.KEEP");
    assert_eq!(need.text, "The tool keeps 100 % of the things it is given, as appropriate.");
    let body = s.document("NEED-STORE.KEEP").unwrap().draft.body;
    assert!(body.contains("\n\nThe tool keeps 100\\,\\% of the\nthings it is given"), "{body}");
    // What is wrong with the statement is marked on it, not on the diagram.
    let marked = |rule: &str| {
        let (from, to) = need.problems.iter().find(|p| p.rule == rule).unwrap().span.unwrap();
        &body[from..to]
    };
    assert!(marked("writing.shall").starts_with("The tool keeps"), "{}", marked("writing.shall"));
    assert_eq!(marked("writing.escape"), "as appropriate");

    // An edit changes its lines, and an added artifact looks like the others.
    edit(&mut s, "DES-STORE.FILE", |d| d.status = "accepted".into());
    assert_eq!(f.read("doc/designs.tex"), designs.replace("[draft]", "[accepted]"));
    let use_case = api::Draft {
        prefix: "USE".into(),
        subid: "STORE.KEEP".into(),
        title: api::Words::plain("Someone keeps a thing"),
        status: "draft".into(),
        stereotype: "useCase".into(),
        body: "Someone keeps a thing:\n\\begin{itemize}\n  \\item it is there.\n\\end{itemize}".into(),
        relationships: vec![api::Link { kind: "refine".into(), to: String::new(), id: "NEED-STORE.KEEP-01".into() }],
        obligations: vec![api::DraftObligation {
            kind: "verify".into(),
            target: "CHK".into(),
            of_type: true,
            note: Default::default(),
        }],
        place: Some(Place::After("NEED-STORE.KEEP".into())),
        ..Default::default()
    };
    s.save(&api::Save { draft: use_case, stamp: String::new() }).unwrap();
    let added = r"
\begin{requirement}{USE-STORE.KEEP-01}[draft][useCase]{Someone keeps a thing}
  Someone keeps a thing:
  \begin{itemize}
    \item it is there.
  \end{itemize}

  \reqcover{verify}{CHK}

  \refine{NEED-STORE.KEEP-01}
\end{requirement}
";
    assert_eq!(f.read("doc/needs.tex"), format!("{needs}{added}"));
    s.step_back(false).unwrap();
    s.step_back(false).unwrap();
    assert_eq!((f.read("doc/needs.tex").as_str(), f.read("doc/designs.tex").as_str()), (needs, designs));
}

#[test]
fn code_that_cites_an_earlier_version_is_named_before_the_save() {
    let f = Fixture::new();
    let mut s = f.open();
    let mut draft = s.document("DES-STORE.FILE").unwrap().draft;
    draft.body.push_str("\n\nIt is written at once.");
    let checked = s.check(&draft).unwrap();
    assert_eq!(checked.id, "DES-STORE.FILE-02");
    let code: Vec<(&str, &str)> = checked.elsewhere.iter().map(|p| (p.rule.as_str(), p.place.as_str())).collect();
    assert_eq!(code, [("code.stale-citation", "src/lib.rs:1")]);
    // The marker no longer satisfies it, at this version.
    assert!(checked.problems.iter().any(|p| p.new && p.rule == "coverage.unmet" && p.field == Field::Obligation(0)));
    assert!(checked.saves());
    let saved = edit(&mut s, "DES-STORE.FILE", |d| d.body = draft.body.clone());
    assert_eq!(saved.spec.problems.iter().filter(|p| p.rule == "code.stale-citation").count(), 1);
    assert_eq!(
        f.read("src/lib.rs").lines().next(),
        Some("// IMPL-STORE-01: satisfy DES-STORE.FILE-01 the file"),
        "the code is not the editor's"
    );
}

#[test]
fn problems_lie_at_the_field_or_the_passage_they_concern() {
    let f = Fixture::new();
    let s = f.open();
    let mut draft = s.document("NEED-FIND.WORD").unwrap().draft;
    draft.title = api::Words::plain("A title that takes more room than a card of the graph has");
    draft.body = "The tool shall find things as\nappropriate, see \\reqref{DES-STORE.GONE-01}.".into();
    draft.relationships = vec![
        api::Link { kind: "satisfy".into(), to: String::new(), id: "NEED-STORE.KEEP-01".into() },
        api::Link { kind: "deriveReqt".into(), to: String::new(), id: "NEED-STORE.KEEP-02".into() },
    ];
    draft.obligations.push(api::DraftObligation {
        kind: "refine".into(),
        target: "USE".into(),
        of_type: true,
        note: Default::default(),
    });
    let checked = s.check(&draft).unwrap();
    let at = |rule: &str| -> Vec<(Field, Option<(usize, usize)>)> {
        checked.problems.iter().filter(|p| p.rule == rule).map(|p| (p.field, p.span)).collect()
    };
    assert_eq!(at("writing.title-length"), [(Field::Title, None)]);
    assert_eq!(at("structure.roles"), [(Field::Relationship(0), None)]);
    let here = |words: &str| draft.body.find(words).map(|p| (p, p + words.len()));
    assert_eq!(at("model.dangling"), [(Field::Body, here("DES-STORE.GONE-01")), (Field::Relationship(1), None)]);
    assert_eq!(at("coverage.unmet"), [(Field::Obligation(1), None), (Field::Obligation(0), None)]);
    assert!(at("writing.escape").contains(&(Field::Body, here("as\nappropriate"))), "{:?}", checked.problems);
    let new: Vec<&str> = checked.problems.iter().filter(|p| !p.new).map(|p| p.rule.as_str()).collect();
    assert_eq!(new, ["coverage.unmet"], "only the obligation that was there before");
    assert!(checked.saves());

    // The form shows the blanks before the text too, and counts them.
    let passages = |body: String| -> Vec<String> {
        let checked = s.check(&api::Draft { body: body.clone(), ..draft.clone() }).unwrap();
        checked.problems.iter().filter_map(|p| p.span).map(|(a, b)| body[a..b].to_string()).collect()
    };
    assert_eq!(passages(format!("\n \n{}", draft.body)), passages(draft.body.clone()));
}

#[test]
fn a_problem_names_every_part_of_it_and_says_where_that_is() {
    let f = Fixture::new();
    let links = "The tool shall find things.\n\n\\deriveReqt{NEED-STORE.KEEP-01}\n\\satisfy{NEED-STORE.KEEP-01}\n\
                 \\copies{NEED-STORE.KEEP-01}";
    let needs = NEEDS.replace("The tool shall find things.", links);
    f.write("doc/needs.tex", &needs.replace("Nothing here yet.", "See \\reqref{DES-STORE.GONE-01}."));
    f.write("src/more.rs", "\n// As DES-STORE.LOST-01 says.\n");
    f.git(&["add", "-A"]);
    f.git(&["commit", "-q", "-m", "More"]);
    let s = f.open();
    let spec = s.spec();
    let need = artifact(&spec, "NEED-FIND.WORD");
    let about = |rule: &str| need.problems.iter().find(|p| p.rule == rule).unwrap();

    // A relationship's problem is at its place among the artifact's.
    let roles = about("structure.roles");
    assert_eq!(roles.field, Field::Relationship(1));
    assert_eq!((need.links[1].kind.as_str(), need.links[1].to.as_str()), ("satisfy", "NEED-STORE.KEEP"));
    assert_eq!(
        roles.message,
        "Satisfies NEED-STORE.KEEP-01, a requirement: a requirement can derive from, refine or trace to one, not satisfy it"
    );
    let copy = about("structure.copy-differs");
    assert_eq!((copy.field, copy.spot.clone()), (Field::Relationship(2), api::Spot::Here));
    assert_eq!(copy.message, "The copy differs from its master NEED-STORE.KEEP-01");
    assert!(
        copy.difference.starts_with("<del>Keep</del><ins>Find</ins> things\n\nThe tool shall "),
        "{}",
        copy.difference
    );

    // What lies on no artifact says where it does.
    let elsewhere = |rule: &str| {
        let p = spec.problems.iter().find(|p| p.rule == rule).unwrap_or_else(|| panic!("{rule}: {:?}", spec.problems));
        (p.place.as_str(), p.spot.clone(), p.message.contains("DES-STORE."))
    };
    assert_eq!(
        elsewhere("model.dangling"),
        ("The section “Empty”", api::Spot::Section("needs.empty".to_string()), true)
    );
    assert_eq!(
        elsewhere("code.unknown-citation"),
        ("src/more.rs:2", api::Spot::File("src/more.rs".to_string(), Some(2)), true)
    );
}

#[test]
fn a_version_that_was_left_is_raised_without_another_change() {
    let f = Fixture::new();
    let altered = NEEDS.replace("things it is given", "things someone gives it");
    f.write("doc/needs.tex", &altered);
    let mut s = f.open();
    let left = |spec: &api::Spec| -> Vec<(Field, String)> {
        let problems = artifact(spec, "NEED-STORE.KEEP").problems.iter().filter(|p| p.rule == "history.version");
        problems.map(|p| (p.field, p.message.clone())).collect()
    };
    let (field, message) = left(&s.spec()).remove(0);
    assert_eq!(field, Field::Identifier);
    assert!(message.contains("NEED-STORE.KEEP-01") && message.contains("NEED-STORE.KEEP-02"), "{message}");

    let doc = s.document("NEED-STORE.KEEP").unwrap();
    let checked = s.check(&doc.draft).unwrap();
    assert_eq!((checked.id.as_str(), checked.references, checked.settled), ("NEED-STORE.KEEP-02", 3, 1));
    let saved = s.save(&api::Save { draft: doc.draft, stamp: doc.stamp }).unwrap();
    assert_eq!(left(&saved.spec), []);
    assert_eq!(f.read("doc/needs.tex"), altered.replace("NEED-STORE.KEEP-01", "NEED-STORE.KEEP-02"));
    assert_eq!(f.read("doc/designs.tex"), DESIGNS.replace("NEED-STORE.KEEP-01", "NEED-STORE.KEEP-02"));
}

#[test]
fn what_an_edit_breaks_through_other_artifacts_names_them() {
    let f = Fixture::new();
    let mut s = f.open();
    let link = |kind: &str, id: &str| api::Link { kind: kind.into(), to: String::new(), id: id.into() };
    let fast = api::Draft {
        prefix: "NEED".into(),
        subid: "FIND.FAST".into(),
        title: api::Words::plain("Find things at once"),
        status: "draft".into(),
        stereotype: "stakeholderRequirement".into(),
        body: "The tool shall find things within 1 s.".into(),
        place: Some(Place::After("NEED-FIND.WORD".into())),
        ..Default::default()
    };
    s.save(&api::Save { draft: fast, stamp: String::new() }).unwrap();

    // The only relationship of the artifact that it points at.
    edit(&mut s, "DES-STORE.FILE", |d| d.relationships.push(link("satisfy", "NEED-FIND.FAST-01")));
    let mut draft = s.document("DES-STORE.FILE").unwrap().draft;
    draft.relationships.pop();
    let checked = s.check(&draft).unwrap();
    let others: Vec<(&str, &str)> = checked.elsewhere.iter().map(|p| (p.rule.as_str(), p.place.as_str())).collect();
    assert_eq!(others, [("structure.orphan", "NEED-FIND.FAST-01")]);

    // A cycle through two others.
    edit(&mut s, "NEED-FIND.WORD", |d| d.relationships.push(link("deriveReqt", "NEED-STORE.KEEP-01")));
    edit(&mut s, "NEED-FIND.FAST", |d| d.relationships.push(link("deriveReqt", "NEED-FIND.WORD-01")));
    let mut draft = s.document("NEED-STORE.KEEP").unwrap().draft;
    draft.relationships.push(link("deriveReqt", "NEED-FIND.FAST-01"));
    let checked = s.check(&draft).unwrap();
    let cycle = checked.problems.iter().find(|p| p.rule == "structure.cycle").unwrap();
    assert_eq!((cycle.field, cycle.new, cycle.severity), (Field::Relationship(0), true, Severity::Blocking));
    assert!(
        cycle.message.ends_with(": NEED-STORE.KEEP-01 → NEED-FIND.FAST-01 → NEED-FIND.WORD-01 → NEED-STORE.KEEP-01"),
        "{}",
        cycle.message
    );
}

#[test]
fn what_would_break_the_document_is_not_written() {
    let f = Fixture::new();
    let mut s = f.open();
    let doc = s.document("NEED-FIND.WORD").unwrap();
    let broken = |change: &dyn Fn(&mut api::Draft)| {
        let mut draft = doc.draft.clone();
        change(&mut draft);
        draft
    };
    let cases: Vec<(api::Draft, Field)> = vec![
        (broken(&|d| d.body.push_str(" \\textbf{open")), Field::Body),
        (broken(&|d| d.body.push_str("\n\\end{requirement}")), Field::Body),
        (broken(&|d| d.title = api::Words::plain(" ")), Field::Title),
        (broken(&|d| d.title = api::Words { text: "5% of \\emph{it}".into(), latex: true }), Field::Title),
        (
            broken(&|d| d.relationships.push(api::Link { kind: "refine".into(), ..Default::default() })),
            Field::Relationship(0),
        ),
        // What no text of the form may bring into the source.
        (
            broken(&|d| {
                d.stereotype =
                    "need]{Find}x\\end{requirement}\\input{other}\\begin{requirement}{NEED-A.B-01}[draft][need".into()
            }),
            Field::Whole,
        ),
        (broken(&|d| d.stereotype = "wish".into()), Field::Whole),
        (broken(&|d| d.status = "draft][need]{Find}\\input{other}".into()), Field::Status),
        (
            broken(&|d| {
                d.obligations.push(api::DraftObligation {
                    kind: "satisfy}{DES}\\input{other}\\reqcover{satisfy".into(),
                    target: "DES".into(),
                    of_type: true,
                    ..Default::default()
                })
            }),
            Field::Obligation(1),
        ),
        (
            broken(&|d| {
                d.obligations.push(api::DraftObligation {
                    kind: "satisfy".into(),
                    target: "DES}\\input{other}\\reqcover{satisfy}{DES".into(),
                    of_type: true,
                    ..Default::default()
                })
            }),
            Field::Obligation(1),
        ),
        (broken(&|d| d.subid = "STORE.KEEP".into()), Field::Identifier),
    ];
    for (draft, field) in cases {
        let checked = s.check(&draft).unwrap();
        assert!(!checked.saves());
        assert!(
            checked.problems.iter().any(|p| p.severity == Severity::Error && p.field == field),
            "{field:?}: {:?}",
            checked.problems
        );
        assert!(s.save(&api::Save { draft, stamp: doc.stamp.clone() }).is_err());
    }
    assert_eq!(f.read("doc/needs.tex"), NEEDS);
}

#[test]
fn no_text_adds_anything_to_the_page_around_it() {
    let f = Fixture::new();
    let mut s = f.open();
    let doc = s.document("NEED-FIND.WORD").unwrap();
    let within = [
        "@",
        "` @",
        "``@''",
        "\\texttt{@}",
        "\\emph{a @}",
        "\\url{@}",
        "\\href{@}{words}",
        "\\href{https://example.org}{@}",
        "\\footnote{@}",
        "\\cite{@}",
        "\\ref{@} \\autoref{@}",
        "\\hyperref[@]{@}",
        "\\reqref{@}",
        "\\srcref{@}{@}{@}",
        "\\textcolor{@}{@}",
        "$@$ \\[@\\] \\begin{equation}@\\end{equation}",
        "\\begin{tabular}{l}@ & @\\\\ @\\end{tabular}",
        "\\begin{itemize}\\item[@] @\\end{itemize}",
        "\\begin{description}\\item[@] @\\end{description}",
        "\\begin{figure}\\includegraphics{@}\\caption{@}\\label{@}\\end{figure} \\ref{@}",
        "\\begin{figure}\\begin{tikzpicture}@\\end{tikzpicture}\\end{figure}",
        "\\begin{quote}@\\end{quote} \\begin{center}@\\end{center}",
        "\\unheard{@}[@] \\begin{unheard}@\\end{unheard}",
    ];
    let hostile = [
        "<img src=x onerror=alert(1)>",
        "img src=x onerror=alert(1)",
        "x\" onerror=\"alert(1)",
        "x' onerror='alert(1)",
        "</code></pre></p><script>alert(1)</script>",
        "javascript:alert(1)",
        "[a](javascript:alert(1))",
        "![a](x \"b\" onerror=alert(1))",
        "a](javascript:alert(1)) [b",
    ];
    for text in within.iter().flat_map(|w| hostile.iter().map(move |h| w.replace('@', h))) {
        let mut draft = doc.draft.clone();
        draft.body = format!("{text} {}", doc.draft.body);
        let checked = s.check(&draft).unwrap();
        for tag in checked.html.iter().flat_map(|h| h.split('<').skip(1)) {
            let tag = tag.split('>').next().unwrap_or_default();
            // Between the quoted values stand the names.
            let names = tag.split('"').step_by(2).collect::<String>();
            let (name, attributes) = names.trim_start_matches('/').split_once(' ').unwrap_or((&names, ""));
            assert!(!["img", "script"].contains(&name) && !attributes.contains("onerror"), "{text}: <{tag}>");
            assert!(!tag.contains("href=\"javascript"), "{text}: <{tag}>");
        }
    }
    // Nor does what changed, which is shown apart.
    edit(&mut s, "NEED-FIND.WORD", |d| d.body = format!("{} {}", hostile[0], hostile[4]));
    let shown = s.document("NEED-FIND.WORD").unwrap();
    let difference = shown.difference.unwrap().html;
    assert!(difference.contains("&lt;script&gt;") && !difference.contains("<script") && !difference.contains("<img"));
}

#[test]
fn what_the_source_holds_already_stops_no_edit() {
    let f = Fixture::new();
    let held = NEEDS.replace("The tool shall find things.", "The tool shall find a_b, \\citep{c_d, e}.");
    f.write("doc/needs.tex", &held);
    let mut s = f.open();
    let doc = s.document("NEED-FIND.WORD").unwrap();
    let latex = |draft: &api::Draft| -> Vec<(Severity, bool)> {
        let checked = s.check(draft).unwrap();
        checked.problems.iter().filter(|p| p.message.starts_with("Write `")).map(|p| (p.severity, p.new)).collect()
    };
    assert_eq!(latex(&doc.draft), [(Severity::Breach, false), (Severity::Breach, false)]);
    let mut draft = doc.draft.clone();
    draft.body.insert_str(0, "Wherever it is, ");
    assert_eq!(latex(&draft), [(Severity::Breach, false), (Severity::Breach, false)]);
    draft.body.push_str(" And f_g.");
    assert_eq!(latex(&draft), [(Severity::Error, true)]);
    edit(&mut s, "NEED-FIND.WORD", |d| d.status = "accepted".into());
    assert_eq!(f.read("doc/needs.tex").matches("a_b").count(), 1);

    // Nor do its other parts: a stereotype, a kind and a type that the
    // specification does not declare.
    let held = NEEDS.replace("[draft][stakeholderRequirement]{Find things}", "[draft][wish]{Find things}");
    assert_ne!(held, NEEDS);
    f.write(
        "doc/needs.tex",
        &held.replace("\\reqcover{satisfy}{DES}", "\\reqcover{fulfil}{DES}\n\\reqcover{satisfy}{XYZ}"),
    );
    assert!(s.refresh());
    edit(&mut s, "NEED-FIND.WORD", |d| d.body.push_str(" And more."));
    edit(&mut s, "NEED-FIND.WORD", |d| d.body.push_str(" And yet more."));

    // The form marks no passage of a note: the message says which it is.
    let mut draft = s.document("NEED-STORE.KEEP").unwrap().draft;
    draft.obligations[0].note = api::Words { text: "Show the len_max, kept.".into(), latex: true };
    let checked = s.check(&draft).unwrap();
    let note = checked.problems.iter().find(|p| p.field == Field::Obligation(0) && p.severity == Severity::Error);
    assert_eq!(note.unwrap().message, "Write `\\_`: alone, `_` breaks the document, as in “len_max”");
}

#[test]
fn characters_that_latex_lacks_are_named_where_they_stand() {
    let f = Fixture::new();
    let s = f.open();
    let mut draft = s.document("NEED-STORE.KEEP").unwrap().draft;
    draft.title = api::Words::plain("Keep “notes” ✓");
    draft.body.push_str(" It takes ≤ 5 µs.");
    draft.obligations[0].note = api::Words::plain("a → b ✗");
    let checked = s.check(&draft).unwrap();
    let found = |field: Field| {
        let here = checked.problems.iter().filter(|p| p.field == field && p.message.starts_with("LaTeX does not know"));
        here.map(|p| (p.severity, p.span)).collect::<Vec<_>>()
    };
    let at = draft.body.encode_utf16().position(|u| u == '≤' as u16).unwrap();
    assert_eq!(found(Field::Title), [(Severity::Breach, None)]);
    assert_eq!(found(Field::Body), [(Severity::Breach, Some((at, at + 1)))]);
    assert_eq!(found(Field::Obligation(0)), [(Severity::Breach, None)]);
    // The project may have taught LaTeX more characters.
    assert!(checked.saves());

    draft.body.push_str(" \\emhp{Here} \\begin{poem}a\\end{poem}");
    let checked = s.check(&draft).unwrap();
    let units: Vec<u16> = draft.body.encode_utf16().collect();
    let unknown = checked.problems.iter().filter(|p| p.message.starts_with("reqman does not know"));
    let passages: Vec<String> =
        unknown.filter_map(|p| p.span).map(|(a, b)| String::from_utf16_lossy(&units[a..b])).collect();
    assert_eq!(passages, ["\\emhp", "{poem}"]);
}

#[test]
fn plain_words_are_written_as_latex() {
    let f = Fixture::new();
    let mut s = f.open();
    edit(&mut s, "NEED-STORE.KEEP", |d| {
        d.title = api::Words::plain("R&D: ≥ 5 % of ~/a_b^2");
        d.obligations[0].note = api::Words::plain("50 % #1");
    });
    let text = f.read("doc/needs.tex");
    assert!(text.contains("{R\\&D: $\\geq$ 5 \\% of \\textasciitilde{}/a\\_b\\textasciicircum{}2}"), "{text}");
    assert!(text.contains("{50 \\% \\#1}"), "{text}");
    assert_eq!(s.document("NEED-STORE.KEEP").unwrap().draft.title, api::Words::plain("R&D: ≥ 5 % of ~/a_b^2"));
    assert_eq!(artifact(&s.spec(), "NEED-STORE.KEEP").title, "R&D: ≥ 5 % of ~/a_b^2");
}

#[test]
fn an_artifact_is_added_renamed_and_deleted() {
    let f = Fixture::new();
    let mut s = f.open();
    let mut draft = api::Draft {
        prefix: "USE".into(),
        subid: "STORE.KEEP".into(),
        title: api::Words::plain("Someone keeps a thing"),
        status: "draft".into(),
        stereotype: "useCase".into(),
        body: "Someone keeps a thing.".into(),
        relationships: vec![api::Link { kind: "refine".into(), to: String::new(), id: "NEED-STORE.KEEP-01".into() }],
        obligations: vec![api::DraftObligation {
            kind: "verify".into(),
            target: "CHK".into(),
            of_type: true,
            note: Default::default(),
        }],
        place: Some(Place::After("NEED-STORE.KEEP".into())),
        ..Default::default()
    };
    for outside in ["store keep", "STORE-KEEP", "STORE.", ""] {
        let checked = s.check(&api::Draft { subid: outside.into(), ..draft.clone() }).unwrap();
        let refused = checked.problems.iter().find(|p| p.severity == Severity::Error).unwrap();
        assert_eq!(refused.field, Field::Identifier, "{outside:?}: {}", refused.message);
    }
    let checked = s.check(&draft).unwrap();
    assert_eq!((checked.id.as_str(), checked.settled), ("USE-STORE.KEEP-01", 1), "it meets the need's obligation");
    let saved = s.save(&api::Save { draft: draft.clone(), stamp: String::new() }).unwrap();
    assert_eq!((saved.message.as_str(), saved.key.as_deref()), ("Added USE-STORE.KEEP-01.", Some("USE-STORE.KEEP")));
    let added = "\\begin{requirement}{USE-STORE.KEEP-01}[draft][useCase]{Someone keeps a thing}\n\
                 Someone keeps a thing.\n\n\\refine{NEED-STORE.KEEP-01}\n\\reqcover{verify}{CHK}\n\\end{requirement}\n\n";
    assert_eq!(
        f.read("doc/needs.tex"),
        NEEDS.replace("% ---- what comes next", &format!("{added}% ---- what comes next"))
    );
    assert_eq!(artifact(&saved.spec, "USE-STORE.KEEP").change, Change::New);
    assert!(s.save(&api::Save { draft: draft.clone(), stamp: String::new() }).is_err(), "a second one of that name");

    // It takes another name; references follow. The main line never knew
    // the first one, so nothing keeps it.
    let saved = edit(&mut s, "USE-STORE.KEEP", |d| d.subid = "STORE.PUT".into());
    assert_eq!(saved.key.as_deref(), Some("USE-STORE.PUT"));
    let text = f.read("doc/needs.tex");
    assert!(text.contains("\\reqexpect{refine}{USE-STORE.PUT-01}") && !text.contains("USE-STORE.KEEP"), "{text}");
    assert_eq!(artifact(&saved.spec, "USE-STORE.PUT").formerly, Vec::<String>::new());

    // It goes, unless something still refers to it.
    let stamp = s.document("NEED-STORE.KEEP").unwrap().stamp;
    let refused = s.delete(&api::Delete { key: "NEED-STORE.KEEP".into(), stamp }).unwrap_err();
    assert!(
        refused.message.contains("USE-STORE.PUT-01") && refused.message.contains("deprecated"),
        "{}",
        refused.message
    );
    let stamp = s.document("USE-STORE.PUT").unwrap().stamp;
    let deleted = s.delete(&api::Delete { key: "USE-STORE.PUT".into(), stamp }).unwrap();
    assert_eq!((deleted.message.as_str(), deleted.key), ("Deleted USE-STORE.PUT-01.", None));
    for _ in 0..3 {
        s.step_back(false).unwrap();
    }
    assert_eq!(f.read("doc/needs.tex"), NEEDS);

    // Into a section that holds none yet.
    draft.place = Some(Place::In("needs.empty".into()));
    s.save(&api::Save { draft: draft.clone(), stamp: String::new() }).unwrap();
    assert!(f.read("doc/needs.tex").starts_with(NEEDS.trim_end()));
    assert_eq!(artifact(&s.spec(), "USE-STORE.KEEP").section, "needs.empty");
    // Into a chapter whose sections are in a file of their own: before them.
    draft.place = Some(Place::In("needs".into()));
    draft.subid = "STORE.OTHER".into();
    s.save(&api::Save { draft: draft.clone(), stamp: String::new() }).unwrap();
    let text = f.read("doc/needs.tex");
    assert!(text.starts_with("% The needs.\n\n\\begin{requirement}{USE-STORE.OTHER-01}"), "{text}");
    assert_eq!(artifact(&s.spec(), "USE-STORE.OTHER").section, "needs");
    assert_eq!(f.read("doc/main.tex"), common::MAIN);

    // Without a place, or at one that is gone, the form says so.
    draft.subid = "STORE.THIRD".into();
    for (place, says) in [
        (None, "Choose the section that it goes to"),
        (Some(Place::In("needs.gone".into())), "The document no longer holds the section needs.gone"),
        (Some(Place::Before("NEED-GONE.X".into())), "The specification no longer holds NEED-GONE.X"),
    ] {
        draft.place = place;
        let checked = s.check(&draft).unwrap();
        let found: Vec<(Field, &str)> = checked.problems.iter().map(|p| (p.field, p.message.as_str())).collect();
        assert_eq!(found, [(Field::Place, says)]);
        assert!(checked.html.is_some(), "its text reads the same all the while");
        assert!(s.save(&api::Save { draft: draft.clone(), stamp: String::new() }).is_err());
    }
}

#[test]
fn a_renamed_artifact_keeps_its_version_and_its_earlier_key() {
    let f = Fixture::new();
    let mut s = f.open();
    let before = breached(&s.spec()).len();
    // An obligation that nothing met is neither brought in nor settled by a new name.
    let mut unmet = s.document("NEED-FIND.WORD").unwrap().draft;
    unmet.subid = "FIND.TERM".into();
    let checked = s.check(&unmet).unwrap();
    let found: Vec<(&str, bool)> = checked.problems.iter().map(|p| (p.rule.as_str(), p.new)).collect();
    assert_eq!((found, checked.elsewhere.len(), checked.settled), (vec![("coverage.unmet", false)], 0, 0));

    let doc = s.document("NEED-STORE.KEEP").unwrap();
    let mut draft = doc.draft.clone();
    draft.subid = "STORE.HOLD".into();
    let checked = s.check(&draft).unwrap();
    assert_eq!(checked.id, "NEED-STORE.HOLD-01", "a new name is no new version");
    assert_eq!((checked.references, checked.files), (3, 2));
    assert!(checked.saves(), "{:?}", checked.problems);
    let saved = s.save(&api::Save { draft, stamp: doc.stamp }).unwrap();
    assert_eq!(
        saved.message,
        "Saved NEED-STORE.HOLD-01, which was NEED-STORE.KEEP-01. 3 references in 2 files follow."
    );
    let renamed = NEEDS
        .replace("NEED-STORE.KEEP-01", "NEED-STORE.HOLD-01")
        .replace("{Keep things}\n", "{Keep things}\n% formerly NEED-STORE.KEEP\n");
    assert_eq!(f.read("doc/needs.tex"), renamed);
    assert_eq!(f.read("doc/designs.tex"), DESIGNS.replace("NEED-STORE.KEEP-01", "NEED-STORE.HOLD-01"));

    // A rename alters neither the artifact nor those that refer to it.
    let need = artifact(&saved.spec, "NEED-STORE.HOLD");
    assert_eq!((need.change, need.formerly.clone()), (Change::Edited, vec!["NEED-STORE.KEEP".to_string()]));
    for key in ["DES-STORE.FILE", "CHK-STORE.FILE", "NEED-FIND.WORD"] {
        let other = artifact(&saved.spec, key);
        assert_eq!((other.change, other.affected_by.len()), (Change::None, 0), "{key}");
    }
    assert!(s.document("NEED-STORE.HOLD").unwrap().difference.is_none());
    assert_eq!(breached(&saved.spec).len(), before, "{:?}", breached(&saved.spec));

    // The earlier key stays the artifact's.
    for new in [false, true] {
        let mut draft = s.document("NEED-FIND.WORD").unwrap().draft;
        draft.subid = "STORE.KEEP".into();
        if new {
            draft.key = None;
            draft.place = Some(Place::After("NEED-FIND.WORD".into()));
        }
        let checked = s.check(&draft).unwrap();
        let refused: Vec<(Field, &str)> = checked
            .problems
            .iter()
            .filter(|p| p.severity == Severity::Error)
            .map(|p| (p.field, p.message.as_str()))
            .collect();
        assert_eq!(
            refused,
            [(Field::Identifier, "NEED-STORE.KEEP is a former key of NEED-STORE.HOLD-01, and stays its own")],
            "a new one: {new}"
        );
    }

    // An alteration after it takes the next version, once.
    let saved = edit(&mut s, "NEED-STORE.HOLD", |d| d.title = api::Words::plain("Hold things"));
    assert_eq!(
        saved.message,
        "Saved NEED-STORE.HOLD-02, which was NEED-STORE.HOLD-01. 3 references in 2 files follow."
    );
    assert_eq!(artifact(&saved.spec, "NEED-STORE.HOLD").change, Change::Altered);
    assert_eq!(artifact(&saved.spec, "DES-STORE.FILE").affected_by, ["NEED-STORE.HOLD-02 changed"]);
    assert_eq!(s.document("NEED-STORE.HOLD").unwrap().difference.unwrap().from, "NEED-STORE.KEEP-01");
    let saved = edit(&mut s, "NEED-STORE.HOLD", |d| d.body.push_str(" Always."));
    assert_eq!(saved.message, "Saved NEED-STORE.HOLD-02.");

    // The earlier name and words give the bytes back, and so does undoing.
    edit(&mut s, "NEED-STORE.HOLD", |d| {
        d.subid = "STORE.KEEP".into();
        d.title = api::Words::plain("Keep things");
        d.body = "The tool shall keep 100\\,\\% of the\nthings it is given.".into();
    });
    assert_eq!(f.read("doc/needs.tex"), NEEDS);
    assert_eq!(f.read("doc/designs.tex"), DESIGNS);
    s.step_back(false).unwrap();
    s.step_back(false).unwrap();
    s.step_back(false).unwrap();
    assert_eq!(f.read("doc/needs.tex"), renamed);
    s.step_back(false).unwrap();
    assert_eq!(f.read("doc/needs.tex"), NEEDS);
    assert_eq!(f.read("doc/designs.tex"), DESIGNS);
}

const EXTERNALS: &str = "Source_ID,Target_ID,Rel_Type,URL,Display\n\
IMPL-REMOTE-01,DES-STORE.FILE-01,satisfy,file:///elsewhere/store.c,store.c of another repository\n\
NEED-STORE.KEEP-01,STD9111,trace,https://www.rfc-editor.org/rfc/rfc9111.html,\"STD 9111, on caches\"\n";

#[test]
fn the_file_of_external_links_is_shown_checked_and_follows_the_edits() {
    let f = Fixture::new();
    // The code that satisfies the design lies in another repository.
    f.write("src/lib.rs", "pub fn keep() {}\n");
    f.write("doc/main-externals.csv", &format!("{EXTERNALS}NEED-FIND.WORD-01,DES-STORE.FILE-01,implements,,\n"));
    f.git(&["add", "-A"]);
    f.git(&["commit", "-q", "-m", "Elsewhere"]);
    let mut s = f.open();
    let spec = s.spec();
    let unmet = |spec: &api::Spec, key: &str| -> Vec<String> {
        let a = artifact(spec, key);
        a.problems.iter().filter(|p| p.rule == "coverage.unmet").map(|p| p.message.clone()).collect()
    };
    assert_eq!(unmet(&spec, "DES-STORE.FILE"), Vec::<String>::new(), "the first row meets the obligation");
    let wrong: Vec<_> = spec.problems.iter().filter(|p| p.rule == "format.schema").collect();
    assert_eq!(wrong.len(), 1, "{:?}", spec.problems);
    assert_eq!(
        (wrong[0].place.as_str(), wrong[0].spot.clone(), wrong[0].message.as_str()),
        (
            "doc/main-externals.csv:4",
            api::Spot::File("doc/main-externals.csv".to_string(), Some(4)),
            "The external link `NEED-FIND.WORD-01` implements `DES-STORE.FILE-01`: the model has no such kind of relationship"
        )
    );

    // Each artifact shows its rows, and only an address on the web is a link.
    let row = |kind: &str, other: &str, address: Option<&str>, line: u32| api::External {
        kind: kind.to_string(),
        other: other.to_string(),
        address: address.map(str::to_string),
        file: "doc/main-externals.csv".to_string(),
        line,
    };
    assert_eq!(
        s.document("DES-STORE.FILE").unwrap().externals,
        [
            row("satisfied by", "store.c of another repository", None, 2),
            row("implements", "NEED-FIND.WORD-01", None, 4)
        ]
    );
    assert_eq!(
        s.document("NEED-STORE.KEEP").unwrap().externals,
        [row("traces to", "STD 9111, on caches", Some("https://www.rfc-editor.org/rfc/rfc9111.html"), 3)]
    );

    // A rename takes the rows along, at the versions that they name.
    f.write("doc/main-externals.csv", EXTERNALS);
    assert!(s.reload());
    let saved = edit(&mut s, "DES-STORE.FILE", |d| d.subid = "STORE.DISK".into());
    assert_eq!(saved.message, "Saved DES-STORE.DISK-01, which was DES-STORE.FILE-01. 2 references in 2 files follow.");
    let renamed = EXTERNALS.replace("DES-STORE.FILE-01", "DES-STORE.DISK-01");
    assert_eq!(f.read("doc/main-externals.csv"), renamed);
    assert_eq!(unmet(&saved.spec, "DES-STORE.DISK"), Vec::<String>::new());

    // A new version of the design leaves the row that leads to it behind, and
    // a new version of the need takes the row that leads from it along.
    let saved = edit(&mut s, "DES-STORE.DISK", |d| d.title = api::Words::plain("One file on disk"));
    assert_eq!(f.read("doc/main-externals.csv"), renamed, "{}", saved.message);
    let stale: Vec<_> = saved.spec.problems.iter().filter(|p| p.rule == "history.stale-reference").collect();
    assert_eq!(stale.len(), 1, "{:?}", saved.spec.problems);
    assert_eq!(
        (stale[0].place.as_str(), stale[0].message.as_str()),
        (
            "doc/main-externals.csv:2",
            "An external link names DES-STORE.DISK-01, an earlier version; the current one is DES-STORE.DISK-02"
        )
    );
    assert_eq!(unmet(&saved.spec, "DES-STORE.DISK"), ["No IMPL satisfies it"]);
    edit(&mut s, "NEED-STORE.KEEP", |d| d.title = api::Words::plain("Keep all things"));
    assert_eq!(f.read("doc/main-externals.csv"), renamed.replace("NEED-STORE.KEEP-01", "NEED-STORE.KEEP-02"));
}

/// The artifacts of a section, in their order.
fn placed(s: &Session, section: &str) -> Vec<String> {
    let spec = s.spec();
    spec.sections.iter().find(|x| x.name == section).unwrap().artifacts.clone()
}

#[test]
fn an_artifact_moves_and_keeps_its_text_and_its_version() {
    let f = Fixture::new();
    let mut s = f.open();
    let go = |s: &mut Session, key: &str, to: Place| s.arrange(&api::Move { key: key.into(), to });
    let own = "\\begin{requirement}{CHK-STORE.FILE-01}[draft][verify]{The file}\nKeep a thing, and read the file.\n\n\
               \\verify{DES-STORE.FILE-01}\n\\end{requirement}\n";
    let doc = s.document("CHK-STORE.FILE").unwrap();

    // To another file.
    let saved = go(&mut s, "CHK-STORE.FILE", Place::In("needs.search".into())).unwrap();
    assert_eq!(saved.message, "Moved CHK-STORE.FILE-01 to “Search”.");
    assert_eq!((saved.key.as_deref(), saved.undoable), (Some("CHK-STORE.FILE"), true));
    assert_eq!(placed(&s, "needs.search"), ["NEED-FIND.WORD", "CHK-STORE.FILE"]);
    assert_eq!(placed(&s, "designs.store"), ["DES-STORE.FILE"]);
    assert!(f.read("doc/needs.tex").contains(&format!("\\end{{requirement}}\n\n{own}\n\\section{{Empty}}")));
    assert_eq!(f.read("doc/designs.tex"), DESIGNS.replace(&format!("\n{own}"), ""));
    // It is the same artifact: an edit that was open goes on.
    let moved = s.document("CHK-STORE.FILE").unwrap();
    assert_eq!((moved.draft, &moved.stamp), (doc.draft.clone(), &doc.stamp));
    assert_eq!(artifact(&s.spec(), "CHK-STORE.FILE").change, Change::None);

    // Within its section, and before the first of another.
    let saved = go(&mut s, "CHK-STORE.FILE", Place::Before("NEED-FIND.WORD".into())).unwrap();
    assert_eq!(saved.message, "Moved CHK-STORE.FILE-01 within “Search”.");
    assert_eq!(placed(&s, "needs.search"), ["CHK-STORE.FILE", "NEED-FIND.WORD"]);
    go(&mut s, "NEED-FIND.WORD", Place::Before("DES-STORE.FILE".into())).unwrap();
    assert_eq!(placed(&s, "designs.store"), ["NEED-FIND.WORD", "DES-STORE.FILE"]);

    // Where it stands already, nothing is written.
    let text = f.read("doc/designs.tex");
    let saved = go(&mut s, "NEED-FIND.WORD", Place::Before("DES-STORE.FILE".into())).unwrap();
    assert_eq!((saved.message.as_str(), saved.undoable), ("NEED-FIND.WORD-01 stands there already.", false));
    assert_eq!(f.read("doc/designs.tex"), text);

    // To a place, or of an artifact, that is not there.
    for (key, to) in [
        ("NEED-FIND.WORD", Place::After("NEED-GONE.X".into())),
        ("NEED-FIND.WORD", Place::In("gone".into())),
        ("NEED-GONE.X", Place::In("needs.search".into())),
    ] {
        assert!(go(&mut s, key, to).unwrap_err().message.contains("no longer holds"));
    }

    // Taken back, the files have their bytes.
    for _ in 0..3 {
        assert!(s.step_back(false).unwrap().message.starts_with("Undid the move of "));
    }
    assert_eq!((f.read("doc/needs.tex").as_str(), f.read("doc/designs.tex").as_str()), (NEEDS, DESIGNS));
}

#[test]
fn an_artifact_added_again_keeps_counting_its_versions() {
    let f = Fixture::new();
    let mut s = f.open();
    let doc = s.document("CHK-STORE.FILE").unwrap();
    let place = Some(Place::After("DES-STORE.FILE".into()));
    s.delete(&api::Delete { key: "CHK-STORE.FILE".into(), stamp: doc.stamp }).unwrap();
    let same = api::Draft { key: None, place, ..doc.draft };
    let other = api::Draft { body: "Keep a thing, and read the file again.".into(), ..same.clone() };
    let saved = s.save(&api::Save { draft: other, stamp: String::new() }).unwrap();
    assert_eq!(saved.message, "Added CHK-STORE.FILE-02.");
    s.step_back(false).unwrap();
    let saved = s.save(&api::Save { draft: same, stamp: String::new() }).unwrap();
    assert_eq!(saved.message, "Added CHK-STORE.FILE-01.");
    assert_eq!(f.read("doc/designs.tex"), DESIGNS);
}

#[test]
fn changes_made_outside_are_noticed() {
    let f = Fixture::new();
    let mut s = f.open();
    let doc = s.document("NEED-STORE.KEEP").unwrap();
    assert!(!s.refresh());
    // Elsewhere in the file: the draft still applies.
    f.write("doc/needs.tex", &NEEDS.replace("Nothing here yet.", "Still nothing here."));
    assert!(s.refresh());
    let mut draft = doc.draft.clone();
    draft.status = "proposed".into();
    s.save(&api::Save { draft: draft.clone(), stamp: doc.stamp.clone() }).unwrap();
    let text = f.read("doc/needs.tex");
    assert!(text.contains("Still nothing here.") && text.contains("[proposed]"));

    // In the artifact itself: the save is refused, with what is there now.
    f.write("doc/needs.tex", &text.replace("The tool shall keep", "The tool must keep"));
    let refused = s.save(&api::Save { draft: draft.clone(), stamp: doc.stamp }).unwrap_err();
    let current = refused.current.unwrap();
    assert!(current.draft.body.starts_with("The tool must keep"));
    assert!(s.step_back(false).is_err(), "the last edit is no longer the last change");
    s.save(&api::Save { draft, stamp: current.stamp }).unwrap();
    assert!(f.read("doc/needs.tex").contains("The tool shall keep"));

    // A file that cannot be read: what could be read stays in view.
    let text = f.read("doc/needs.tex");
    f.write("doc/needs.tex", &text.replace("\\end{requirement}\n\n% ----", "\n% ----"));
    assert!(s.refresh());
    assert!(s.trouble().is_some());
    assert_eq!(s.spec().artifacts.len(), 4);
    let doc = s.document("DES-STORE.FILE").unwrap();
    assert!(s.save(&api::Save { draft: doc.draft, stamp: doc.stamp }).is_err());
    f.write("doc/needs.tex", &text);
    assert!(s.refresh());
    assert!(s.trouble().is_none());
}

#[test]
fn only_what_says_something_else_is_a_new_revision() {
    let f = Fixture::new();
    let mut s = f.open();
    edit(&mut s, "NEED-FIND.WORD", |d| d.body.push_str(" Fast."));
    let revision = s.revision();
    // Written again with the bytes that it holds, but at another time.
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
    let file = std::fs::File::options().write(true).open(f.path().join("doc/needs.tex")).unwrap();
    file.set_modified(later).unwrap();
    assert!(!s.refresh());
    assert_eq!(s.revision(), revision);
    // The main line takes the edit: nothing differs from it any more.
    assert_eq!(artifact(&s.spec(), "NEED-FIND.WORD").change, Change::Altered);
    f.git(&["commit", "-q", "-a", "-m", "Alter it"]);
    assert!(s.refresh());
    assert_eq!(s.revision(), revision + 1);
    assert_eq!(artifact(&s.spec(), "NEED-FIND.WORD").change, Change::None);
}

#[test]
fn a_pdf_tells_whether_it_is_as_new_as_the_files() {
    let f = Fixture::new();
    let wrote = |path: &str, minutes_ago: u64| {
        let at = SystemTime::now() - Duration::from_secs(60 * minutes_ago);
        std::fs::File::options().write(true).open(f.path().join(path)).unwrap().set_modified(at).unwrap();
        at
    };
    for source in ["doc/main.tex", "doc/needs.tex", "doc/designs.tex"] {
        wrote(source, 30);
    }
    let mut s = f.open();
    let revision = s.revision();
    let state = |s: &Session| s.now().pdf.unwrap().state;
    assert_eq!((s.now().pdf, s.spec().pdf), (None, None));

    // LaTeX writes it from its start to its end.
    for part in ["", "%PD", "%PDF-1.7\n1 0 obj", "%PDF-1.7\n%%EO", "Not one.\n%%EOF\n"] {
        f.write("doc/main.pdf", part);
        assert_eq!(state(&s), PdfState::Unfinished, "{part}");
    }
    f.write("doc/main.pdf", "%PDF-1.7\n1 0 obj\nstartxref\n9\n%%EOF\n");
    let at = wrote("doc/main.pdf", 20).duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let pdf = api::Pdf { name: "main.pdf".into(), built: at, state: PdfState::Current };
    assert_eq!((s.now().pdf, s.spec().pdf), (Some(pdf.clone()), Some(pdf)));

    // What says nothing in it does not make it old.
    f.write("reqman.toml", "[rules]\n");
    f.write("src/lib.rs", "// IMPL-STORE-01: satisfy DES-STORE.FILE-01 the one file\n");
    s.reload();
    assert_eq!(state(&s), PdfState::Current);

    // An edit does, and so does another program.
    edit(&mut s, "NEED-FIND.WORD", |d| d.body.push_str(" Fast."));
    assert_eq!(state(&s), PdfState::Behind);
    wrote("doc/needs.tex", 10);
    wrote("doc/main.pdf", 5);
    s.refresh();
    assert_eq!(state(&s), PdfState::Current);
    wrote("doc/designs.tex", 4);
    s.refresh();
    assert_eq!(state(&s), PdfState::Behind);

    // A build changes nothing else, and neither does its end.
    let revision = (revision, s.revision());
    wrote("doc/main.pdf", 0);
    assert!(!s.refresh() && s.revision() == revision.1, "{revision:?}");
    assert_eq!(state(&s), PdfState::Current);
    std::fs::remove_file(f.path().join("doc/main.pdf")).unwrap();
    assert_eq!(s.now().pdf, None);
}

/// Where no file may be added to a directory, none in it can be replaced. On
/// Windows, it is the file itself that must not be read-only.
#[test]
fn an_edit_of_two_files_is_written_whole_or_not_at_all() {
    let f = Fixture::new();
    f.write("doc/main.tex", &common::MAIN.replace("\\input{designs}", "\\input{parts/designs}"));
    f.write("doc/parts/designs.tex", DESIGNS);
    let place = f.path().join(if cfg!(windows) { "doc/parts/designs.tex" } else { "doc/parts" });
    let open = std::fs::metadata(&place).unwrap().permissions();
    let mut closed = open.clone();
    closed.set_readonly(true);
    std::fs::set_permissions(&place, closed).unwrap();
    let as_root = cfg!(unix) && std::fs::write(f.path().join("doc/parts/any"), "").is_ok();
    let mut s = f.open();
    let doc = s.document("NEED-STORE.KEEP").unwrap();
    let mut draft = doc.draft;
    draft.title = api::Words::plain("Keep every thing");
    let saved = s.save(&api::Save { draft: draft.clone(), stamp: doc.stamp.clone() });
    std::fs::set_permissions(&place, open).unwrap();
    if as_root {
        return eprintln!("Not checked: this user may write everywhere.");
    }
    let refused = saved.unwrap_err();
    assert!(refused.message.contains("doc/parts/designs.tex"), "{}", refused.message);
    assert_eq!((f.read("doc/needs.tex"), f.read("doc/parts/designs.tex")), (NEEDS.to_string(), DESIGNS.to_string()));
    assert!(s.spec().undo.is_none());
    s.save(&api::Save { draft, stamp: doc.stamp }).unwrap();
    assert!(f.read("doc/parts/designs.tex").contains("NEED-STORE.KEEP-02"));
}

#[test]
fn sections_are_read_with_what_they_place() {
    let f = Fixture::new();
    let s = f.open();
    let text = s.section("needs.storage").unwrap();
    assert_eq!(text.title, "Storage");
    assert!(
        text.html
            .contains("<a class=\"artifact\" href=\"#NEED-STORE.KEEP\" title=\"Keep things\">NEED-STORE.KEEP-01</a>"),
        "{}",
        text.html
    );
    assert!(text.html.contains("<a class=\"place artifact\" href=\"#NEED-STORE.KEEP\">"), "{}", text.html);
    assert!(s.section("nowhere").is_err());
}

/// A drawing as an author writes it, with a comment, an empty line and what
/// HTML escapes, and as the editor keeps it.
const DRAWING: &str = "\\begin{figure}
  \\begin{picture}(40,20) % large enough
    \\put(0,0){A < \\reqid}

  \\end{picture}
  \\caption{A thing}
\\end{figure}";
const DRAWN: &str = "\\begin{figure}
  \\begin{picture}(40,20) %
    \\put(0,0){A < \\reqid}

  \\end{picture}
  \\caption{A thing}
\\end{figure}";

/// The HTML that holds it.
fn drawn() -> String {
    format!("<pre class=\"drawing\"><code>{}\n</code></pre>", DRAWN.replace('<', "&lt;"))
}

#[test]
fn drawings_are_found_in_every_text() {
    let f = Fixture::new();
    assert!(!f.open().draws());
    let body = "The tool shall keep 100\\,\\% of the\nthings it is given.";
    f.write(
        "doc/needs.tex",
        &NEEDS.replace(body, &format!("{body}\n\n{DRAWING}")).replace(
            "Nothing here yet.",
            &format!(
                "See:\n{DRAWING}\n\n\\localreqdiagram{{d}}{{NEED-FIND.WORD-01}}{{Find}}\n\n\\localreqdiagrams{{d}}{{NEED-FIND.WORD-01}}{{3}}{{Find}}"
            ),
        ),
    );
    let s = f.open();
    assert!(s.draws());
    let doc = s.document("NEED-STORE.KEEP").unwrap();
    assert!(doc.html.contains(&drawn()), "{}", doc.html);
    let checked = s.check(&doc.draft).unwrap();
    assert_eq!(checked.sketches, [api::Sketch { source: DRAWN.into(), line: 4 }]);
    assert_eq!(checked.html, Some(doc.html));
    // What the toolchain's own macros show comes from the whole document.
    let section = s.section("needs.empty").unwrap().html;
    assert!(section.contains(&drawn()) && section.matches("class=\"drawing\"").count() == 2, "{section}");
    assert!(section.contains("<code class=\"language-latex\">\\localreqdiagrams"), "{section}");

    let document = s.drawn_in(Some("NEED-STORE.KEEP"), DRAWN);
    assert!(document.preamble.ends_with("\\title{Fixture Specification}\n"), "{}", document.preamble);
    assert_eq!(document.project.directory, dunce::canonicalize(f.path()).unwrap().join("doc"));
    assert_eq!(document.names, Some(("NEED-STORE.KEEP-01".into(), "Keep things".into())));
    assert_eq!(document.overview, None);
    for key in [None, Some("NEED-STORE.NONE"), Some("nothing")] {
        assert_eq!(s.drawn_in(key, DRAWN).names, None);
    }
}

#[test]
fn the_domain_overview_is_a_drawing_of_the_whole_specification() {
    let f = Fixture::new();
    let figure = "\\begin{figure}\n\\reqoverviewdiagram\n\\caption{The domains}\n\\end{figure}";
    f.write("doc/needs.tex", &NEEDS.replace("Nothing here yet.", figure));
    let mut s = f.open();
    let html = s.section("needs.empty").unwrap().html;
    assert!(html.contains(&format!("<pre class=\"drawing\"><code>{figure}\n</code></pre>")), "{html}");

    let shown = |s: &Session| -> serde_json::Value {
        serde_json::from_str(s.drawn_in(None, figure).overview.unwrap().json()).unwrap()
    };
    let mut expected = serde_json::json!({
        "artifacts": ["NEED-STORE.KEEP-01", "NEED-FIND.WORD-01", "DES-STORE.FILE-01", "CHK-STORE.FILE-01"],
        "links": [
            ["DES-STORE.FILE-01", "satisfy", "NEED-STORE.KEEP-01"],
            ["CHK-STORE.FILE-01", "verify", "DES-STORE.FILE-01"],
        ],
        "types": ["NEED", "USE", "DES", "CHK", "IMPL"],
        "terminal": ["CHK", "IMPL"],
    });
    assert_eq!(shown(&s), expected);
    // It is the specification as it is now, in the words of the toolchain.
    let conflict = api::Link { kind: "conflictsWith".into(), to: String::new(), id: "NEED-STORE.KEEP-01".into() };
    edit(&mut s, "NEED-FIND.WORD", |d| d.relationships.push(conflict));
    let noted = serde_json::json!(["NEED-FIND.WORD-01", "conflicts with", "NEED-STORE.KEEP-01"]);
    expected["links"].as_array_mut().unwrap().insert(0, noted);
    assert_eq!(shown(&s), expected);
}

#[test]
fn a_domain_s_diagram_gives_its_cards_the_titles_as_written_and_their_coverage() {
    let f = Fixture::new();
    f.write("doc/needs.tex", &NEEDS.replace("{Keep things}", "{Keep \\emph{things}}"));
    let s = f.open();
    let shown = |source: &str| -> serde_json::Value {
        serde_json::from_str(s.drawn_in(None, source).overview.unwrap().json()).unwrap()
    };
    let store = shown("\\reqdomaindiagram[\\linewidth]{STORE}{}");
    assert_eq!((&store["domains"], &store["overview"]), (&serde_json::json!(["STORE"]), &false.into()));
    // The need expects a use case that nothing writes.
    let need = serde_json::json!({
        "title": "Keep \\emph{things}", "status": "draft", "met": false, "stereotype": "stakeholderRequirement",
    });
    assert_eq!(store["cards"]["NEED-STORE.KEEP-01"], need);
    assert_eq!(store["cards"]["CHK-STORE.FILE-01"]["met"], serde_json::Value::Null);
    // With the overview, and a domain named twice.
    let both = shown("\\reqoverviewdiagram\n\\reqdomaindiagram{FIND}{}\\reqdomaindiagram{FIND}{Again}");
    assert_eq!((&both["domains"], &both["overview"]), (&serde_json::json!(["FIND"]), &true.into()));
}

#[test]
fn the_directories_with_packages_are_known() {
    let f = Fixture::new();
    f.write("tex/one/one.sty", "");
    f.write("tex/one/two.cls", "");
    f.write("tex/three.tikz", "");
    f.write("tex/four/notes.txt", "");
    let root = dunce::canonicalize(f.path()).unwrap();
    assert_eq!(f.open().drawn_in(None, "").project.packages, [root.join("tex"), root.join("tex/one")]);
}

#[test]
fn a_draft_that_cannot_be_written_yet_reads_all_the_same() {
    let f = Fixture::new();
    let s = f.open();
    let mut draft = api::Draft {
        prefix: "NEED".into(),
        body: format!("It shall.\n\n{DRAWING}"),
        status: "draft".into(),
        place: Some(Place::In("needs.search".into())),
        ..Default::default()
    };
    let checked = s.check(&draft).unwrap();
    assert!(checked.problems.iter().any(|p| p.field == Field::Title), "{:?}", checked.problems);
    assert!(checked.html.unwrap().contains(&drawn()));
    assert_eq!(checked.sketches.len(), 1);
    // What LaTeX cannot read has no HTML, and its drawings are known still.
    draft.body.push_str("\n\n\\begin{itemize}");
    let checked = s.check(&draft).unwrap();
    assert!(checked.problems.iter().any(|p| p.field == Field::Body), "{:?}", checked.problems);
    assert_eq!((checked.html, checked.sketches.len()), (None, 1));

    let mut draft = s.document("NEED-FIND.WORD").unwrap().draft;
    draft.title.text = String::new();
    draft.body = "It shall find \\emph{each} thing.".into();
    let checked = s.check(&draft).unwrap();
    assert!(checked.html.unwrap().contains("<em>each</em>"));
    assert_eq!(checked.id, "NEED-FIND.WORD-01");
}

#[test]
fn references_to_figures_follow_them_without_a_new_version() {
    let f = Fixture::new();
    let figure = DRAWING.replace("A thing}", "Keeping: step by step}\\label{fig:keep}");
    let needs = NEEDS.replace("things it is given.", &format!("things it is given.\n\n{figure}"));
    f.write("doc/needs.tex", &needs.replace("Nothing here yet.", "As Figure~\\ref{fig:keep} shows."));
    f.write("doc/designs.tex", &DESIGNS.replace("is a file", "is a file, as Figure~\\ref{fig:keep} says"));
    f.git(&["commit", "-q", "-a", "-m", "Draw"]);
    let mut s = f.open();
    assert!(s.section("needs.empty").unwrap().html.contains("Figure <a href=\"#NEED-STORE.KEEP\""));
    let design = s.document("DES-STORE.FILE").unwrap();
    assert!(design.html.contains(">“Keeping”</a> says"), "{}", design.html);
    assert!(design.html.contains("data-source=\"\\begin{figure}\n"), "{}", design.html);
    assert_eq!(
        artifact(&s.spec(), "DES-STORE.FILE").text.split(" says").next(),
        Some("The store is a file, as Figure “Keeping”")
    );

    // Its caption is the need's to change, and alters nothing else.
    let doc = s.document("NEED-STORE.KEEP").unwrap();
    let body = doc.draft.body.replace("Keeping: step by step", "Storing: step by step");
    let saved = s.save(&api::Save { draft: api::Draft { body, ..doc.draft.clone() }, stamp: doc.stamp }).unwrap();
    assert_eq!(artifact(&saved.spec, "NEED-STORE.KEEP").change, Change::Altered);
    assert_eq!(artifact(&saved.spec, "DES-STORE.FILE").change, Change::None);
    assert!(s.document("DES-STORE.FILE").unwrap().html.contains(">“Storing”</a> says"));

    // Without its label, the texts that name it lead nowhere.
    let mut draft = s.document("NEED-STORE.KEEP").unwrap().draft;
    draft.body = draft.body.replace("\\label{fig:keep}", "") + "\n\nSee \\ref{fig:new}.";
    let checked = s.check(&draft).unwrap();
    let said = |p: &api::Problem| (p.place.clone(), p.message.split(':').take(2).collect::<Vec<_>>().join(":"));
    let keep = "Nothing sets the label `fig:keep`".to_string();
    assert_eq!(
        checked.elsewhere.iter().map(said).collect::<Vec<_>>(),
        [("DES-STORE.FILE-01".to_string(), keep.clone()), ("The section “Empty”".to_string(), keep)]
    );
    let here = checked.problems.iter().find(|p| p.message.contains("fig:new")).unwrap();
    assert_eq!((here.place.as_str(), here.field, here.severity), ("", Field::Body, Severity::Breach));
    let (from, to) = here.span.unwrap();
    assert_eq!(&draft.body[from..to], "{fig:new}");
    assert!(checked.saves() && checked.html.unwrap().contains("class=\"missing\""));
    // One that the draft itself sets is known at once.
    draft.body = draft.body.replace("\\caption{Storing", "\\caption{\\label{fig:new}Storing");
    let checked = s.check(&draft).unwrap();
    assert!(checked.html.unwrap().contains(" data-at=\"0\">“Storing”</a>"));
    assert!(!checked.problems.iter().any(|p| p.message.contains("fig:new")), "{:?}", checked.problems);
}

#[test]
fn outside_git_a_specification_is_for_reading_alone() {
    let f = Fixture::bare();
    // Its main file named, the specification's directory is that file's.
    let mut s = Session::open(f.path(), Some(std::path::Path::new("doc/main.tex"))).unwrap();
    let spec = s.spec();
    let advice = format!(" To edit it, open it from a clone of its repository, or run `git init` in `{}`.", spec.root);
    assert_eq!(spec.read_only, Some(format!("{NO_REPOSITORY}{advice}")));
    assert_eq!(spec.main, "main.tex");
    assert_eq!(spec.artifacts.len(), 4);
    assert!(artifact(&spec, "NEED-STORE.KEEP").problems.iter().any(|p| p.rule == "coverage.unmet"));
    assert!(spec.base.is_none());

    // Each edit is refused before anything is written.
    let doc = s.document("NEED-STORE.KEEP").unwrap();
    let mut draft = doc.draft.clone();
    draft.status = "accepted".into();
    fn refused<T>(r: Result<T, api::Refusal>) -> bool {
        r.map(|_| ()).unwrap_err().message.starts_with(NO_REPOSITORY)
    }
    assert!(refused(s.check(&draft)));
    assert!(refused(s.save(&api::Save { draft: draft.clone(), stamp: doc.stamp.clone() })));
    let delete = api::Delete { key: "NEED-STORE.KEEP".into(), stamp: doc.stamp.clone() };
    assert!(refused(s.delete(&delete)));
    let to = Place::In("needs.search".into());
    assert!(refused(s.arrange(&api::Move { key: "NEED-STORE.KEEP".into(), to })));
    assert!(refused(s.step_back(false)));
    assert_eq!((f.read("doc/needs.tex"), f.read("doc/designs.tex")), (NEEDS.to_string(), DESIGNS.to_string()));

    // Where a `.git` lies there that is no repository, nobody is told to make
    // it one, with the settings that it holds. Nor is anybody where it lies
    // between the root and the main file, since Git may stop at it.
    let left = f.path().join("doc/.git");
    std::fs::create_dir(&left).unwrap();
    let git = std::path::Path::new(&spec.root).join(".git");
    for from_above in [false, true] {
        let main = (!from_above).then(|| std::path::Path::new("doc/main.tex"));
        let spec = Session::open(f.path(), main).unwrap().spec();
        assert_eq!(spec.main, if from_above { "doc/main.tex" } else { "main.tex" });
        let why = spec.read_only.unwrap();
        assert!(why.starts_with(NO_REPOSITORY) && !why.contains("git init"), "{why}");
        let (_, said) =
            why.split_once(&format!("`{}` is no repository that reqman can read: ", git.display())).unwrap();
        assert!(!said.is_empty() && !said.contains("is not in a git repository"), "{why}");
    }
    s.work_for(Some(api::User { name: "ana".into(), role: "author".into(), writes: true }));
    let why = s.spec().read_only.unwrap();
    assert!(why.ends_with("a clone of its repository.") && !why.contains(&spec.root), "{why}");
    s.work_for(None);
    std::fs::remove_dir(&left).unwrap();

    // A repository made around it, here above its directory, offers edits
    // without a restart.
    let revision = s.revision();
    f.git(&["init", "-q", "-b", "main"]);
    assert!(s.refresh());
    assert!(s.revision() > revision);
    let spec = s.spec();
    assert_eq!((spec.read_only, spec.main.as_str()), (None, "doc/main.tex"));
    let doc = s.document("NEED-STORE.KEEP").unwrap();
    s.save(&api::Save { draft, stamp: doc.stamp }).unwrap_or_else(|e| panic!("{}", e.message));
    assert!(f.read("doc/needs.tex").contains("{NEED-STORE.KEEP-01}[accepted]"));
}

#[test]
fn a_specification_with_a_prepared_repository_starts_nothing() {
    let f = Fixture::new();
    f.git(&["checkout", "-q", "-b", "work"]);
    f.write("doc/designs.tex", &DESIGNS.replace("Keep a thing, and read", "Keep a thing, then read"));
    f.git(&["commit", "-qam", "Alter the check"]);
    let programs = prepared::Programs::new();
    prepared::prepare(f.path(), &programs);
    prepared::git(f.path(), &["status"]);
    prepared::git(f.path(), &["log", "-1"]);
    let ran = programs.ran();
    assert!(["fsmonitor", "gpg"].iter().all(|name| ran.iter().any(|r| r == name)), "Git starts them: {ran:?}");

    let mut s = f.open();
    let spec = s.spec();
    assert_eq!((spec.read_only, spec.trouble), (None, None));
    assert!(spec.base.unwrap().label().starts_with("main at "));
    edit(&mut s, "NEED-STORE.KEEP", |d| d.body.push_str(" It loses none."));
    s.reload();
    s.step_back(false).unwrap_or_else(|e| panic!("{}", e.message));
    assert_eq!(programs.ran(), [""; 0]);
}

#[test]
fn a_base_that_git_lacks_leaves_a_specification_for_reading() {
    // A partial clone of a branch: Git has the files of the main line only
    // once somebody reads them.
    let f = Fixture::new();
    f.git(&["config", "uploadpack.allowFilter", "true"]);
    f.git(&["config", "uploadpack.allowAnySHA1InWant", "true"]);
    f.git(&["checkout", "-q", "-b", "work"]);
    f.write("doc/needs.tex", &NEEDS.replace("shall find things", "shall find a thing"));
    f.git(&["commit", "-qam", "Alter a need"]);
    let place = tempfile::tempdir().unwrap();
    let clone = place.path().join("clone");
    let from = format!("file://{}{}", if cfg!(windows) { "/" } else { "" }, f.path().display()).replace('\\', "/");
    prepared::said(place.path(), &["clone", "-q", "--filter=blob:none", "-b", "work", &from, "clone"]);

    let mut s = Session::open(&clone, None).unwrap();
    let spec = s.spec();
    assert!(spec.base.is_none() && spec.artifacts.len() == 4);
    let why = spec.read_only.unwrap();
    assert!(
        why.contains("a base that Git cannot read here") && why.contains("`git fetch --refetch --no-filter`"),
        "{why}"
    );
    let doc = s.document("NEED-FIND.WORD").unwrap();
    let save = api::Save { draft: doc.draft, stamp: doc.stamp };
    assert_eq!(s.save(&save).unwrap_err().message, why);

    // Once Git has it, edits are offered without a restart.
    prepared::said(&clone, &["fetch", "-q", "--refetch", "--no-filter"]);
    assert!(s.refresh());
    let spec = s.spec();
    assert_eq!(spec.read_only, None);
    assert!(spec.base.unwrap().label().starts_with("origin/main at "));
    s.save(&save).unwrap_or_else(|e| panic!("{}", e.message));
}

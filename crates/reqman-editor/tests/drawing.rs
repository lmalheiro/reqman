//! Drawings as LaTeX itself draws them. Where a machine has no LaTeX, or no
//! `pdftocairo`, these tests check nothing.

// IMP-TEST.PICTURE-01: satisfy TC-VIEW.PICTURE-03 partial: steps 4 and 5 and the lines of step 3, on small documents; the limit of time and a service's accounts are left for later
// IMP-TEST.PREVIEW-01: satisfy TC-EDIT.PREVIEW-01 partial: step 3 with a macro that nothing defines, and the lines of step 4; step 2 is in drawing.rs of reqman-ui, and step 6 in session.rs beside this file
// IMP-TEST.OWNSTY-01: satisfy TC-ARCH.PROGRAMS-02 partial: step 4, on a small document

mod common;

use common::{Fixture, NEEDS};
use reqman_api::{Drawing, Link, Picture, Save};
use reqman_editor::bench::Project;
use reqman_editor::confine;
use reqman_editor::drawing::{Document, Drawings};
use reqman_editor::session::Session;
use reqman_git::programs;
use std::path::Path;
use std::process::{Command, Stdio};

/// The document that the drawings belong to, or none if this machine cannot
/// draw. Its user answers for it, since not every system holds LaTeX to it.
fn document(preamble: &str) -> Option<(tempfile::TempDir, Document)> {
    for program in ["pdflatex", "pdftocairo"] {
        let runs = Command::new(program).arg("-v").stdout(Stdio::null()).stderr(Stdio::null()).status();
        if runs.is_err() {
            eprintln!("Not checked: {program} is not on this machine.");
            return None;
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let project = Project { directory: dir.path().to_path_buf(), trusted: true, ..Default::default() };
    Some((dir, Document { preamble: preamble.to_string(), project, ..Default::default() }))
}

/// The same for something of a session.
fn drawn_in(s: &Session, key: Option<&str>, source: &str) -> Document {
    s.drawn_in(key, source).trusted(true)
}

fn picture(drawing: Drawing) -> Picture {
    match drawing {
        Drawing::Picture(p) => p,
        other => panic!("{other:?}"),
    }
}

/// A file by its whole path, as TeX reads one: a backslash begins a macro
/// there, and so does the tilde of a short name on Windows.
fn whole(dir: &Path, file: &str) -> String {
    dunce::canonicalize(dir).unwrap().join(file).display().to_string().replace('\\', "/")
}

const PLAIN: &str = "\\documentclass{article}\n";

const FIGURE: &str = "\\begin{figure}[h]
  \\centering
  \\begin{picture}(120,60)
    \\put(10,40){\\mbox{Alpha}}
    \\put(60,10){%
      \\mbox{Beta}}
  \\end{picture}
  \\caption{Two words}
\\end{figure}";

#[test]
fn a_picture_is_as_large_as_the_drawing_and_knows_its_lines() {
    let Some((_dir, document)) = document(PLAIN) else { return };
    let drawings = Drawings::new();
    let p = picture(drawings.draw(&document, FIGURE));
    // The points of TeX, with two more on every side.
    let px = |points: f64| points * 96.0 / 72.27;
    assert!((p.width - px(124.0)).abs() < 1.0 && (p.height - px(64.0)).abs() < 1.0, "{} by {}", p.width, p.height);
    assert!(p.svg.contains("<svg"));
    let lines: Vec<u32> = p.parts.iter().map(|p| p.line).collect();
    assert_eq!(lines, [4, 6], "{:?}", p.parts);
    assert!((p.parts[0].x - px(12.0)).abs() < 1.0, "{:?}", p.parts);
    assert!((p.parts[1].x - px(62.0)).abs() < 1.0, "{:?}", p.parts);
    assert!(p.parts[0].y < p.parts[1].y, "{:?}", p.parts);
    // The same drawing again is the same picture.
    assert_eq!(picture(drawings.draw(&document, FIGURE)), p);
}

#[test]
fn an_error_is_named_where_it_stands() {
    let Some((_dir, mut document)) = document(PLAIN) else { return };
    let drawings = Drawings::new();
    let wrong = FIGURE.replace("Beta", "\\reqid");
    let stopped = Drawing::Stopped { message: "LaTeX does not know `\\reqid`".into(), line: Some(6) };
    assert_eq!(drawings.draw(&document, &wrong), stopped);
    // The artifact gives it a meaning.
    document.names = Some(("ABC-X-01".into(), "A \\emph{title}".into()));
    picture(drawings.draw(&document, &wrong));
    picture(drawings.draw(&document, &FIGURE.replace("Beta", "\\reqdesc")));
}

#[test]
fn what_the_preamble_reads_counts_as_it_is_now() {
    let Some((dir, mut document)) = document(&format!("{PLAIN}\\usepackage{{words}}\n")) else { return };
    let drawings = Drawings::new();
    let source = "\\begin{picture}(120,60)\\put(10,10){\\mbox{\\word}}\\end{picture}";
    let Drawing::Unable(message) = drawings.draw(&document, source) else { panic!("a picture of nothing") };
    assert!(message.starts_with("LaTeX stops in the document's preamble, before the drawing: "), "{message}");
    assert!(message.contains("words.sty"), "{message}");

    // Beside the main file, and then in a directory of packages.
    std::fs::write(dir.path().join("words.sty"), "\\newcommand{\\word}{Alpha}").unwrap();
    document.preamble.push_str("% There now.\n");
    let alpha = picture(drawings.draw(&document, source));
    std::fs::write(dir.path().join("words.sty"), "\\newcommand{\\word}{Gamma rays}").unwrap();
    let gamma = picture(drawings.draw(&document, source));
    assert!(gamma.parts[0].width > 1.5 * alpha.parts[0].width, "{:?} {:?}", alpha.parts, gamma.parts);

    let packages = dir.path().join("packages");
    std::fs::create_dir(&packages).unwrap();
    std::fs::rename(dir.path().join("words.sty"), packages.join("words.sty")).unwrap();
    document.project.packages.push(packages);
    assert_eq!(picture(drawings.draw(&document, source)).parts, gamma.parts);
}

#[test]
fn text_with_accents_is_drawn_in_outlines() {
    let Some((_dir, document)) = document(&format!("{PLAIN}\\usepackage[T1]{{fontenc}}\n")) else { return };
    let source = "\\begin{picture}(90,20)\\put(0,5){\\mbox{D\\'ej\\`a vu}}\\end{picture}";
    // Without better fonts these come as bitmaps, whose thin strokes a
    // browser drops. Every installation of LaTeX holds some that stand in.
    assert!(!picture(Drawings::new().draw(&document, source)).svg.contains("<image"));
}

#[test]
fn nothing_runs_other_programs_or_stays_behind() {
    let Some((dir, document)) = document(PLAIN) else { return };
    let drawings = Drawings::new();
    let made = whole(dir.path(), "made");
    let source = format!("\\begin{{picture}}(9,9)\\immediate\\write18{{echo x>\"{made}\"}}\\end{{picture}}");
    picture(drawings.draw(&document, &source));
    assert!(!Path::new(&made).exists());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    // Without an end LaTeX would go on for ever.
    drawings.stop();
    let endless = "\\begin{picture}(9,9)\\def\\a{\\a}\\a\\end{picture}";
    assert!(matches!(drawings.draw(&document, endless), Drawing::Stopped { line: None, .. }));
}

#[test]
fn a_drawing_reads_and_writes_only_where_it_may() {
    let Some((dir, mut document)) = document(PLAIN) else { return };
    let drawings = Drawings::new();
    let source = |passage: &str| {
        "\\begin{picture}(90,20)\\put(0,5){\\mbox{Alpha %\nPASSAGE}}\\end{picture}".replace("PASSAGE", passage)
    };
    // Beside the main file, and below.
    document.project.directory = dir.path().join("doc");
    std::fs::create_dir_all(dir.path().join("doc/parts")).unwrap();
    std::fs::write(dir.path().join("doc/parts/word.tex"), "Beta").unwrap();
    std::fs::write(dir.path().join("secret.tex"), "Beta").unwrap();
    let alone = picture(drawings.draw(&document, &source("")));
    let both = picture(drawings.draw(&document, &source("\\input{parts/word}")));
    assert!(both.parts[0].width > 1.5 * alone.parts[0].width, "{:?} {:?}", alone.parts, both.parts);
    // Not above it, by whatever way, and not by an absolute path. The system
    // sees to that where it can. LaTeX's own setting did too, until TeX Live
    // 2026 gave it up: with that one, nothing does on Windows.
    let own = Command::new("kpsewhich").env("openin_any", "p").arg("-safe-in-name=../secret").status();
    let held = confine::holds().is_ok() || own.is_ok_and(|s| !s.success());
    if !held {
        eprintln!("Not checked: here, a drawing may read any file of its user's.");
    }
    let secret = whole(dir.path(), "secret");
    for file in ["../secret", "parts/../../secret", &secret].into_iter().filter(|_| held) {
        let drawing = drawings.draw(&document, &source(&format!("\\input{{{file}}}")));
        assert!(matches!(&drawing, Drawing::Stopped { message, .. } if message.contains("not found")), "{drawing:?}");
        let asked = format!("\\newread\\r\\openin\\r={file} \\ifeof\\r\\else Beta\\fi");
        assert_eq!(picture(drawings.draw(&document, &source(&asked))).parts, alone.parts, "{file}");
    }
    let made = whole(dir.path(), "made.txt");
    for file in ["../made.txt", "parts/../../made.txt", &made] {
        let writes = format!("\\newwrite\\w\\immediate\\openout\\w={file} \\immediate\\write\\w{{x}}");
        let drawing = drawings.draw(&document, &source(&writes));
        assert!(matches!(drawing, Drawing::Stopped { .. }), "{drawing:?}");
        assert!(!Path::new(&made).exists());
    }
}

// IMP-TEST.UNHELD-01: satisfy TC-VIEW.CONSENT-01 partial: of steps 1, 2 and 5 that LaTeX runs at the user's word alone, step 8 on a machine without LaTeX, and of step 9 that nothing asks
#[test]
fn where_nothing_holds_latex_it_runs_at_its_user_s_word_alone() {
    let dir = tempfile::tempdir().unwrap();
    let project = Project { directory: dir.path().to_path_buf(), ..Default::default() };
    let theirs = Document { preamble: PLAIN.to_string(), project, ..Default::default() };
    let source = "\\begin{picture}(90,20)\\put(0,5){\\mbox{Alpha}}\\end{picture}";
    let drawings = Drawings::unheld();
    if programs::find("pdflatex").is_none() {
        // There is nothing to answer for.
        let why = "Drawings need LaTeX: pdflatex is not on this machine.";
        return assert_eq!(drawings.draw(&theirs, source), Drawing::Unable(why.to_string()));
    }
    let asks = |drawing: Drawing| assert!(matches!(drawing, Drawing::Asks(_)), "{drawing:?}");
    asks(drawings.draw(&theirs, source));
    // Nor does LaTeX read a preamble ahead. It would have said what is wrong
    // with this one.
    let wrong = Document { preamble: format!("{PLAIN}\\nothing\n"), ..theirs.clone() };
    drawings.prepare(&wrong);
    asks(drawings.draw(&wrong, source));
    let ran = drawings.draw(&wrong.trusted(true), source);
    assert!(matches!(&ran, Drawing::Unable(why) if why.contains("the document's preamble")), "{ran:?}");

    // The user agrees, and takes that back.
    let Some((_dir, ours)) = document(PLAIN) else { return };
    picture(drawings.draw(&ours, source));
    asks(drawings.draw(&ours.trusted(false), &source.replace("Alpha", "Beta")));

    // This system itself asks where it does not hold LaTeX, and nowhere else.
    let here = Drawings::new().draw(&theirs, source);
    match confine::holds() {
        Ok(()) => drop(picture(here)),
        Err(why) => assert_eq!(here, Drawing::Asks(why)),
    }
}

#[test]
#[cfg(target_os = "linux")]
fn the_system_closes_the_ways_that_latex_leaves_open() {
    let Some((dir, mut document)) = document(PLAIN) else { return };
    if let Err(why) = confine::holds() {
        return eprintln!("Not checked: {why}.");
    }
    let root = dunce::canonicalize(dir.path()).unwrap().join("project");
    let (directory, packages) = (root.join("doc"), vec![root.join("packages")]);
    document.project = Project { root: root.clone(), directory, packages, ..Default::default() };
    for (file, text) in [
        ("../secret", "A key of this user."),
        ("../private/key", "The same."),
        ("doc/.env", "Another one."),
        ("doc/parts/two/.env", "One more, in a directory that shows nothing of it."),
        ("doc/parts/two/.hidden/known", "And this is hidden."),
        ("doc/known", "A file of the document."),
        ("doc/parts/one/known", "Another of its files."),
        ("doc/parts/two/known", "One beside hidden ones."),
        ("packages/known", "A file of its packages."),
        ("common/known", "A file that the document has a link to."),
    ] {
        std::fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
        std::fs::write(root.join(file), text).unwrap();
    }
    // Whoever made the project made its links.
    let private = root.join("../private");
    for (to, name) in [
        (Path::new("../common/known"), "link"),
        (Path::new("../common"), "around"),
        (Path::new("../doc"), "again"),
        (Path::new("../../secret"), "out"),
        (&private, "away"),
        (Path::new("parts/two/.env"), "shown"),
    ] {
        std::os::unix::fs::symlink(to, root.join("doc").join(name)).unwrap();
    }
    let drawings = Drawings::for_others();
    // pdfTeX takes this file into the PDF, whatever `openin_any` says.
    let embeds = |file: &str| {
        let file = root.join(file);
        let source = "\\begin{picture}(9,9)\\immediate\\pdfobj stream file{FILE}\\put(1,1){x}\\end{picture}";
        drawings.draw(&document, &source.replace("FILE", file.to_str().unwrap()))
    };
    for file in ["doc/known", "doc/parts/one/known", "doc/parts/two/known", "packages/known"] {
        picture(embeds(file));
    }
    for file in ["doc/link", "doc/around/known", "doc/again/parts/one/known"] {
        picture(embeds(file));
    }
    for file in ["../secret", "doc/../../secret", "doc/.env", "doc/parts/two/.env", "doc/parts/two/.hidden/known"] {
        let drawing = embeds(file);
        assert!(matches!(drawing, Drawing::Stopped { .. }), "{file}: {drawing:?}");
    }
    for file in ["doc/out", "doc/away/key", "doc/shown"] {
        let drawing = embeds(file);
        assert!(matches!(drawing, Drawing::Stopped { .. }), "{file}: {drawing:?}");
    }
    // LaTeX finds this one, and ends as the system does not let it open it.
    let drawing = drawings.draw(&document, "\\begin{picture}(9,9)\\put(1,1){\\input{out}}\\end{picture}");
    assert!(
        matches!(&drawing, Drawing::Stopped { message, .. } if message.contains("not open `doc/out`")),
        "{drawing:?}"
    );
}

#[test]
fn a_font_without_outlines_is_made_on_the_way() {
    let Some((_dir, document)) = document(PLAIN) else { return };
    let has = |file: &str| Command::new("kpsewhich").arg(file).output().is_ok_and(|o| o.status.success());
    if !has("ecrm1000.tfm") || !has("ecrm1000.mf") {
        return eprintln!("Not checked: this LaTeX lacks the font.");
    }
    // At a size that nobody has it in. LaTeX runs other programs to make it,
    // and would keep it in the user's home.
    let source = "\\begin{picture}(90,40)\\font\\x=ecrm1000 at 23.7pt \\put(0,5){\\mbox{\\x Alpha}}\\end{picture}";
    let drawings = if confine::holds().is_ok() { Drawings::for_others() } else { Drawings::new() };
    let p = picture(drawings.draw(&document, source));
    assert_eq!(p.svg.contains("<image"), !has("sfrm1000.pfb"));
}

#[test]
fn the_project_may_have_files_of_the_same_names() {
    let Some((dir, mut document)) = document(&format!("{PLAIN}\\input{{preamble}}\n")) else { return };
    let source = "\\begin{picture}(90,20)\\put(0,5){\\mbox{\\word}}\\end{picture}";
    for name in ["drawing.tex", "source.tex"] {
        std::fs::write(dir.path().join(name), "Something else.").unwrap();
    }
    std::fs::write(dir.path().join("preamble.tex"), "\\newcommand{\\word}{Alpha}").unwrap();
    let p = picture(Drawings::new().draw(&document, source));
    document.preamble = format!("{PLAIN}\\newcommand{{\\word}}{{Alpha}}\n");
    document.project.directory = dir.path().join("elsewhere");
    assert_eq!(p, picture(Drawings::new().draw(&document, source)));
}

#[test]
fn reqman_brings_its_packages_and_a_specification_may_hold_its_own() {
    let Some((dir, document)) = document(&format!("{PLAIN}\\usepackage{{reqman}}\n")) else { return };
    let plain = "\\begin{picture}(90,20)\\put(0,5){\\mbox{Alpha}}\\end{picture}";
    // The specification holds no reqman.sty: reqman's copy serves.
    let p = picture(Drawings::new().draw(&document, plain));
    assert!(p.svg.contains("<svg"));
    // Its own serves before reqman's.
    std::fs::write(dir.path().join("reqman.sty"), "\\ProvidesPackage{reqman}\n\\newcommand{\\whose}{Ours}\n").unwrap();
    let ours = "\\begin{picture}(90,20)\\put(0,5){\\mbox{\\whose}}\\end{picture}";
    picture(Drawings::new().draw(&document, ours));
}

#[test]
fn the_domain_overview_comes_from_the_toolchain() {
    if document(PLAIN).is_none() {
        return;
    }
    let f = Fixture::new();
    f.write("tools/reqman.sty", include_str!("../../../docs/tools/reqman.sty"));
    let mut s = f.open();
    let drawings = Drawings::new();
    let overview = "\\reqoverviewdiagram";
    // The toolchain needs more of a machine than LaTeX alone.
    let lacks = |why: &str| why.ends_with("which is not on this machine.") || why.contains("the document's preamble");
    let apart = match drawings.draw(&drawn_in(&s, None, overview), overview) {
        Drawing::Unable(why) if lacks(&why) => return eprintln!("Not checked: {why}"),
        drawing => picture(drawing),
    };
    // Boxes in one row, and not the words that stand in for a picture.
    assert!(apart.height > 40.0 && apart.width > 2.0 * apart.height, "{} by {}", apart.width, apart.height);
    // It sticks out of the box that the document has it in, and is whole.
    let placed = format!("\\begin{{figure}}\n\\makebox[1cm][c]{{{overview}}}\n\\caption{{Domains}}\n\\end{{figure}}");
    let whole = picture(drawings.draw(&drawn_in(&s, None, &placed), &placed));
    assert_eq!((whole.width, whole.height), (apart.width, apart.height));

    // A design that satisfies a need of another domain puts its own below that.
    let mut doc = s.document("DES-STORE.FILE").unwrap();
    let link = Link { kind: "satisfy".into(), to: String::new(), id: "NEED-FIND.WORD-01".into() };
    doc.draft.relationships.push(link);
    s.save(&Save { draft: doc.draft, stamp: doc.stamp }).unwrap_or_else(|e| panic!("{}", e.message));
    let joined = picture(drawings.draw(&drawn_in(&s, None, overview), overview));
    assert!(joined.height > 1.5 * apart.height, "{} by {}", joined.width, joined.height);

    // Nothing to show.
    let empty = Fixture::new();
    empty.write("doc/needs.tex", &NEEDS[..NEEDS.find("Everything").unwrap()]);
    empty.write("doc/designs.tex", "");
    let none = drawings.draw(&drawn_in(&empty.open(), None, overview), overview);
    let Drawing::Unable(why) = none else { panic!("{none:?}") };
    assert_eq!(why, "The specification has no artifacts yet, so there is no domain overview.");
}

// IMP-TEST.DOCDOMAINEDIT-01: satisfy TC-VIEW.DOCDOMAIN-01 partial: step 4, on a small specification; steps 1, 2, 3 and 5 are in overview.rs of the editor
#[test]
fn a_domain_comes_from_the_toolchain_without_its_figure() {
    if document(PLAIN).is_none() {
        return;
    }
    let f = Fixture::new();
    f.write("tools/reqman.sty", include_str!("../../../docs/tools/reqman.sty"));
    let s = f.open();
    let drawings = Drawings::new();
    let lacks = |why: &str| why.ends_with("which is not on this machine.") || why.contains("the document's preamble");
    let store = "\\reqdomaindiagram[\\linewidth]{STORE}{The store}";
    let drawn = match drawings.draw(&drawn_in(&s, None, store), store) {
        Drawing::Unable(why) if lacks(&why) => return eprintln!("Not checked: {why}"),
        drawing => picture(drawing),
    };
    // The need, the design and the check side by side, as wide as their
    // cards, which no figure holds to the width of a line.
    assert!(drawn.width > 400.0 && drawn.width > 4.0 * drawn.height, "{} by {}", drawn.width, drawn.height);

    // A domain that no artifact belongs to is said so.
    let none = "\\reqdomaindiagram{NONE}{}";
    let said = picture(drawings.draw(&drawn_in(&s, None, none), none));
    assert!(said.width < drawn.width && said.height < drawn.height, "{} by {}", said.width, said.height);
}

// IMP-TEST.LOCALDRAWN-01: satisfy TC-EDIT.INSERT-01 partial: the local diagram of step 2, starred and not, also where the specification holds the package of an earlier release
#[test]
fn a_local_diagram_shows_its_artifacts_or_what_lies_around_them() {
    if document(PLAIN).is_none() {
        return;
    }
    let now = &include_str!("../../../docs/tools/reqman.sty").replace("\r\n", "\n");
    // Until 0.2.0, the macro set figures alone.
    let from = now.find("  \\ifreqmanfloats\n    \\reqman@partsfigure{max width=#2}").unwrap();
    let to = from + now[from..].find("  \\fi\n").unwrap() + "  \\fi\n".len();
    let earlier = format!("{}  \\reqman@partsfigure{{max width=#2}}{{#3}}{{#5}}%\n{}", &now[..from], &now[to..]);
    let earlier = earlier.replace("\\reqman@partsalone", "\\reqman@another");
    for package in [now, &earlier] {
        let f = Fixture::new();
        f.write("tools/reqman.sty", package);
        let s = f.open();
        let drawings = Drawings::new();
        let draw = |key: Option<&str>, source: &str| match drawings.draw(&drawn_in(&s, key, source), source) {
            Drawing::Unable(why) if why.ends_with("which is not on this machine.") => {
                eprintln!("Not checked: {why}");
                None
            }
            drawing => Some(picture(drawing)),
        };
        // The design with the need above it and the test case below it.
        let Some(around) = draw(Some("DES-STORE.FILE"), "\\localreqdiagram*{des}{\\reqid}{\\reqdesc}") else { return };
        let Some(alone) = draw(None, "\\localreqdiagram{des}{DES-STORE.FILE-01}{Alone}") else { return };
        assert!(around.height > 2.0 * alone.height, "{} and {}", around.height, alone.height);
        // Two of them side by side in a figure, which goes with its caption.
        let both = "\\begin{figure}\\localreqdiagram{both}{DES-STORE.FILE-01; NEED-FIND.WORD-01}{}\\end{figure}";
        let Some(both) = draw(None, both) else { return };
        assert!(both.width > alone.width, "{} and {}", both.width, alone.width);
        // What names no artifact is said so.
        let none = "\\localreqdiagram{none}{DES-STORE.GONE-01}{}";
        match drawings.draw(&drawn_in(&s, None, none), none) {
            Drawing::Unable(why) => assert!(why.contains("none") && why.contains("no artifact"), "{why}"),
            other => panic!("{other:?}"),
        }
    }
}

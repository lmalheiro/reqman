//! Builds of the PDF, on small documents. Where a machine lacks LaTeX, Python
//! with Jinja2, or Graphviz, these tests check nothing.

// IMP-TEST.BUILD-01: satisfy TC-VIEW.BUILDPDF-01 partial: steps 5 to 8, 11 and 12, on small documents; start.rs has steps 1 to 4, on a new specification, server.rs step 10, and shared.rs step 9

mod common;

use common::{Fixture, MAIN, NEEDS, at_work_in};
use reqman_api::{PdfState, Problem, Save, Spot, Stage};
use reqman_editor::bench::Bench;
use reqman_editor::builds::{Builds, Order};
use reqman_editor::session::Session;
use reqman_git::programs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

/// What stands before the end of its document.
fn ending(f: &Fixture, words: &str) {
    f.write("doc/main.tex", &MAIN.replace("\\end{document}", &format!("{words}\n\\end{{document}}")));
}

fn builds() -> (Arc<Bench>, Builds) {
    let bench = Arc::new(Bench::new());
    (bench.clone(), Builds::on(bench))
}

/// What a session orders now. Its user answers for its macros, since not every
/// system holds LaTeX to its files.
fn order(s: &mut Session) -> Order {
    let mut order = s.order(SystemTime::now()).unwrap();
    order.project.trusted = true;
    order
}

/// Follows a build to its end, which comes last of its stages. None where this
/// machine lacks a program for it.
fn follow(builds: &Builds) -> Option<Vec<Stage>> {
    let mut seen: Vec<Stage> = Vec::new();
    loop {
        let build = builds.now().unwrap();
        if seen.last() != Some(&build.stage) {
            seen.push(build.stage.clone());
        }
        match build.stage {
            Stage::Failed(p) if p.message.ends_with("which is not on this machine.") => {
                eprintln!("Not checked: {}", p.message);
                return None;
            }
            _ if !build.runs() => return Some(seen),
            _ => std::thread::sleep(Duration::from_millis(2)),
        }
    }
}

/// How a build of what a fixture holds now ends.
fn build(builds: &Builds, f: &Fixture) -> Option<Stage> {
    builds.begin(order(&mut f.open()));
    follow(builds)?.pop()
}

fn failure(stage: Stage) -> Problem {
    match stage {
        Stage::Failed(problem) => problem,
        other => panic!("{other:?}"),
    }
}

/// The text of the PDF, if this machine has a program that reads it.
fn text(f: &Fixture) -> Option<String> {
    let mut program = programs::command("pdftotext");
    let Ok(out) = program.args(["-layout", "main.pdf", "-"]).current_dir(f.path().join("doc")).output() else {
        eprintln!("Not checked: the text of the PDF");
        return None;
    };
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn holds(text: Option<String>, words: &str) {
    let plain = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.as_ref().is_none_or(|t| plain(t).contains(words)), "{words}: {text:?}");
}

/// What Git finds new or changed.
fn changed(f: &Fixture) -> String {
    let out = programs::command("git").arg("-C").arg(f.path()).args(["status", "--porcelain"]).output().unwrap();
    String::from_utf8(out.stdout).unwrap()
}

/// How many builds have a directory on the bench.
fn at_work(bench: &Bench) -> usize {
    let entries = std::fs::read_dir(bench.path().unwrap()).unwrap();
    entries.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("build-")).count()
}

#[test]
fn a_build_leaves_the_pdf_beside_the_main_file_and_nothing_else() {
    let f = Fixture::new();
    let (bench, builds) = builds();
    let Some(stage) = build(&builds, &f) else { return };
    assert_eq!(stage, Stage::Done(vec![]));
    assert_eq!((changed(&f).as_str(), at_work(&bench)), ("?? doc/main.pdf\n", 1));
    let first = text(&f);
    // With what the toolchain adds.
    for words in ["Everything starts from NEED-STORE.KEEP-01.", "IMPL-STORE-01 (src/lib.rs:1)"] {
        holds(first.clone(), words);
    }
    // The next one starts from what this one read, and takes a single pass.
    builds.begin(order(&mut f.open()));
    let stages = follow(&builds).unwrap();
    assert!(stages.iter().all(|s| !matches!(s, Stage::Pass { number: 2.., .. })), "{stages:?}");
    assert_eq!((stages.last(), at_work(&bench)), (Some(&Stage::Done(vec![])), 1));
    assert_eq!(text(&f), first);

    // A label that nothing sets fails no build.
    f.write("doc/needs.tex", &NEEDS.replace("Nothing here yet.", "Nothing here yet, but for~\\ref{sec:none}."));
    let lacks = "The document refers to `sec:none`, which it does not have.".to_string();
    assert_eq!(build(&builds, &f), Some(Stage::Done(vec![lacks])));
}

#[test]
fn an_error_is_told_with_the_artifact_or_the_section_that_holds_it() {
    let f = Fixture::light();
    let (bench, builds) = builds();
    let old = "%PDF-1.7\nThe last one.\n%%EOF\n";
    f.write("doc/main.pdf", old);
    let artifact = Spot::Artifact("NEED-FIND.WORD".into());
    let (needs, main) = ("doc/needs.tex", "doc/main.tex");
    let unknown = "LaTeX does not know `\\wrod`";
    for (file, from, to, place, spot, told) in [
        (needs, "find things.", "find \\wrod{} things.", "NEED-FIND.WORD-01", artifact, Some("doc/needs.tex, line ")),
        (needs, "Nothing here", "Nothing \\wrod{} here", "The section “Empty”", Spot::Section("empty".into()), None),
        (main, "\\title", "\\wrod\\title", "doc/main.tex:3", Spot::File(main.into(), Some(3)), None),
    ] {
        let before = f.read(file);
        f.write(file, &before.replace(from, to));
        let Some(stage) = build(&builds, &f) else { return };
        let p = failure(stage);
        assert!(p.message.starts_with(unknown) && p.message.contains(told.unwrap_or(".")), "{p:?}");
        assert_eq!(p.place, place);
        match (&p.spot, &spot) {
            // The name of a section begins with those that hold it.
            (Spot::Section(name), Spot::Section(own)) => assert!(name.ends_with(own.as_str()), "{name}"),
            (is, expected) => assert_eq!(is, expected),
        }
        // Nobody who shares the editor learns where the files lie.
        assert!(!p.message.contains(&*f.path().to_string_lossy()), "{p:?}");
        assert_eq!((f.read("doc/main.pdf").as_str(), at_work(&bench)), (old, 0));
        f.write(file, &before);
    }
    // One that never ends.
    f.write(main, &MAIN.replace("\\end{document}", ""));
    let p = failure(build(&builds, &f).unwrap());
    assert!(p.message.contains("has no `\\end{document}`") && p.place == main, "{p:?}");
    f.write(main, MAIN);
    assert_eq!(build(&builds, &f), Some(Stage::Done(vec![])));
    assert_ne!(std::fs::read(f.path().join("doc/main.pdf")).unwrap(), old.as_bytes());

    // What the last build left is not at fault for an error, nor does it hide
    // that of another pass.
    f.write(main, &MAIN.replace("\\title", "\\wrod\\title"));
    assert_eq!(failure(build(&builds, &f).unwrap()).place, "doc/main.tex:3");
}

#[test]
fn a_number_that_the_first_pass_lacks_is_no_error() {
    let f = Fixture::light();
    let (_, builds) = builds();
    // LaTeX reads the number that it wrote at the end of the pass before.
    let later = r"\makeatletter\newcount\n
\n=\csname later\endcsname\relax The number is \the\n.
\AtEndDocument{\immediate\write\@auxout{\string\gdef\string\later{7}}}";
    ending(&f, later);
    let Some(stage) = build(&builds, &f) else { return };
    assert_eq!(stage, Stage::Done(vec![]));
    holds(text(&f), "The number is 7.");
    // Nothing writes this one.
    ending(&f, "\\newcount\\n \\n=\\csname never\\endcsname\\relax The number is \\the\\n.");
    let p = failure(build(&builds, &f).unwrap());
    // What follows an input belongs to the last section of that.
    assert!(p.message.starts_with("Missing number") && p.message.contains("(doc/main.tex, line 16)"), "{p:?}");
    assert_eq!(p.place, "The section “Store”");
    // And this one is another after each pass.
    ending(&f, &later.replace("{7}", "{\\the\\numexpr\\n+1}"));
    let Some(Stage::Done(notes)) = build(&builds, &f) else { panic!("it does not end") };
    assert!(notes.len() == 1 && notes[0].contains("10 times, and it still changes"), "{notes:?}");
}

#[test]
fn a_build_tells_how_far_it_has_come_and_leaves_the_rest_to_go_on() {
    let f = Fixture::light();
    let (_, builds) = builds();
    ending(&f, "\\newcount\\n \\loop\\ifnum\\n<800 \\advance\\n by 1 Page \\the\\n.\\newpage\\repeat");
    let mut s = f.open();
    let ordered = order(&mut s);
    // Another request starts no other build, and an edit is saved meanwhile.
    let asked = [ordered.clone(), ordered].map(|order| builds.begin(order).number);
    let d = s.document("NEED-FIND.WORD").unwrap();
    let draft = reqman_api::Draft { body: "The tool shall find every thing.".into(), ..d.draft };
    s.save(&Save { draft, stamp: d.stamp }).unwrap();
    let went_on = builds.now().unwrap().runs();
    // A build that lacks a program ends at once, before the edit is saved.
    let Some(stages) = follow(&builds) else { return };
    assert_eq!((asked, went_on), ([1, 1], true), "{stages:?}");
    assert_eq!(stages.last(), Some(&Stage::Done(vec![])));
    let come: Vec<(u32, u32, Option<u32>)> = stages
        .iter()
        .filter_map(|s| match s {
            Stage::Pass { number, page, of } => Some((*number, *page, *of)),
            _ => None,
        })
        .collect();
    assert!(come.is_sorted_by_key(|(number, page, _)| (*number, *page)), "{come:?}");
    assert!(come.iter().any(|(number, page, _)| *number == 1 && (50..750).contains(page)), "{come:?}");
    let last = come.last().unwrap();
    assert!(last.0 > 1 && last.1 > 800 && last.2 == Some(last.1), "{come:?}");
    // The PDF is that of the request.
    holds(text(&f).map(|t| t.chars().take(4000).collect()), "The tool shall find things.");
    let pdf = s.now().pdf.unwrap();
    assert_eq!((pdf.name.as_str(), pdf.state), ("main.pdf", PdfState::Behind));
}

#[test]
fn a_build_that_nobody_wants_any_more_ends_with_its_programs() {
    let f = Fixture::light();
    let (bench, builds) = builds();
    let old = "%PDF-1.7\nThe last one.\n%%EOF\n";
    f.write("doc/main.pdf", old);
    ending(&f, "\\def\\more{A page.\\newpage\\more}\\more");
    builds.begin(order(&mut f.open()));
    let begun = Instant::now();
    loop {
        match builds.now().unwrap().stage {
            Stage::Pass { page: 50.., .. } => break,
            Stage::Failed(p) if p.message.ends_with("which is not on this machine.") => {
                return eprintln!("Not checked: {}", p.message);
            }
            _ => assert!(begun.elapsed() < Duration::from_secs(60)),
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!((at_work(&bench), at_work_in(&f.path().join("doc"))), (1, cfg!(target_os = "linux")));
    let asked = Instant::now();
    assert_eq!(builds.stop().unwrap().stage, Stage::Stopped);
    assert!(asked.elapsed() < Duration::from_secs(10), "{:?}", asked.elapsed());
    assert_eq!((f.read("doc/main.pdf").as_str(), at_work(&bench)), (old, 0));
    assert!(!at_work_in(&f.path().join("doc")));
    // The next one is not stopped for that.
    f.write("doc/main.tex", MAIN);
    assert_eq!(build(&builds, &f), Some(Stage::Done(vec![])));
}

#[test]
fn what_lies_outside_the_project_is_in_no_pdf_where_the_system_holds_latex() {
    let f = Fixture::light();
    let secret = tempfile::tempdir().unwrap();
    std::fs::write(secret.path().join("words.txt"), "Words from elsewhere.\n").unwrap();
    let place = dunce::canonicalize(secret.path()).unwrap().display().to_string().replace('\\', "/");
    ending(&f, &format!("\\newread\\r\\openin\\r=\"{place}/words.txt\" \\read\\r to\\words\\closein\\r So: \\words"));
    // Nobody answers for the macros, so nothing runs that is not held.
    let (bench, held) = builds();
    held.begin(f.open().order(SystemTime::now()).unwrap());
    let Some(mut stages) = follow(&held) else { return };
    match (stages.pop().unwrap(), bench.holds()) {
        (Stage::Done(_), Ok(())) => assert!(text(&f).is_none_or(|t| !t.contains("elsewhere")), "it is there"),
        (Stage::Failed(_), Ok(())) => {}
        (Stage::Failed(p), Err(_)) => assert!(p.message.contains("only where the system holds LaTeX"), "{p:?}"),
        other => panic!("{other:?}"),
    }
    // The document does show it where its user answers for that.
    let free = Builds::on(Arc::new(Bench::unheld()));
    if let Some(stage) = build(&free, &f)
        && cfg!(target_os = "linux")
    {
        assert_eq!(stage, Stage::Done(vec![]));
        holds(text(&f), "So: Words from elsewhere.");
    }
}

/// A PNG of one grey point.
const POINT: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\0\0\0\0\x3a\x7e\x9b\x55\0\0\0\nIDATx\x9cc\x68\0\0\0\x82\0\x81\x77\xcd\x72\xb6\0\0\0\0IEND\xaeB`\x82";

#[test]
fn a_document_shares_files_with_another_one_beside_it() {
    let f = Fixture::light();
    let main = MAIN.replace("\\title", "\\usepackage{graphicx}\\graphicspath{{../pictures/}}\\title");
    f.write("doc/main.tex", &main.replace("\\chapter{Designs}", "\\input{../shared/words}\\chapter{Designs}"));
    f.write("shared/words.tex", "Two documents say so. \\includegraphics[width=1cm]{point}\\input{../shared/more}\n");
    f.write("shared/more.tex", "And more.\n");
    f.write("pictures/point.png", "");
    std::fs::write(f.path().join("pictures/point.png"), POINT).unwrap();
    let (_, builds) = builds();
    let Some(stage) = build(&builds, &f) else { return };
    assert_eq!(stage, Stage::Done(vec![]));
    holds(text(&f), "Two documents say so.");
    holds(text(&f), "And more.");
    // The PDF does not tell where the picture lies on this machine.
    let pdf = std::fs::read(f.path().join("doc/main.pdf")).unwrap();
    let whole = f.path().to_string_lossy().into_owned();
    assert!(!pdf.windows(whole.len()).any(|w| w == whole.as_bytes()));
}

#[test]
fn the_bibliography_that_another_program_made_is_the_document_s() {
    let f = Fixture::light();
    ending(&f, "As \\cite{abc} says.\n\\bibliographystyle{plain}\n\\bibliography{books}");
    let (_, builds) = builds();
    let Some(stage) = build(&builds, &f) else { return };
    // A build runs no program but LaTeX, so it lacks one until then.
    assert_eq!(stage, Stage::Done(vec!["The document refers to `abc`, which it does not have.".into()]));
    let list =
        "\\begin{thebibliography}{1}\n\\bibitem{abc}\nA. Author.\n\\newblock Another book.\n\\end{thebibliography}\n";
    f.write("doc/main.bbl", list);
    assert_eq!(build(&builds, &f), Some(Stage::Done(vec![])));
    holds(text(&f), "As [1] says.");
    holds(text(&f), "Another book.");
    assert_eq!(f.read("doc/main.bbl"), list);
}

#[test]
#[cfg(windows)]
fn a_pdf_that_another_program_shows_is_replaced_once_that_ends() {
    use std::os::windows::fs::OpenOptionsExt;
    let f = Fixture::light();
    let (_, builds) = builds();
    let old = "%PDF-1.7\nThe last one.\n%%EOF\n";
    f.write("doc/main.pdf", old);
    let file = f.path().join("doc/main.pdf");
    let shows = std::fs::OpenOptions::new().read(true).share_mode(1).open(&file).unwrap();
    builds.begin(order(&mut f.open()));
    let begun = Instant::now();
    loop {
        match builds.now().unwrap().stage {
            Stage::Waits(name) => break assert_eq!(name, "main.pdf"),
            Stage::Failed(p) if p.message.ends_with("which is not on this machine.") => {
                return eprintln!("Not checked: {}", p.message);
            }
            stage => assert!(begun.elapsed() < Duration::from_secs(120), "{stage:?}"),
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(f.read("doc/main.pdf"), old);
    drop(shows);
    assert_eq!(follow(&builds).unwrap().pop(), Some(Stage::Done(vec![])));
    assert_ne!(std::fs::read(&file).unwrap(), old.as_bytes());
}

#[test]
fn a_pdf_with_no_place_to_go_is_told_before_latex_is_at_work() {
    let f = Fixture::light();
    std::fs::create_dir(f.path().join("doc/main.pdf")).unwrap();
    let (bench, builds) = builds();
    builds.begin(order(&mut f.open()));
    let p = failure(follow(&builds).unwrap().pop().unwrap());
    assert_eq!((p.message.as_str(), at_work(&bench)), ("main.pdf is a directory.", 0));
    assert!(Path::new(&f.path().join("doc/main.pdf")).is_dir());
}

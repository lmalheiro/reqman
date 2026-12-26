//! The editing of the texts that a section has of its own, on a small
//! specification.

// IMP-TEST.SECTIONS-01: satisfy TC-EDIT.NARRATIVE-01 partial: steps 1 to 6 on what the session answers and writes; that every passage of the specification keeps to its own lines is in sources.rs of reqman-import, and the page itself has no automatic test yet

mod common;

use common::{Fixture, NEEDS};
use reqman_api::{self as api, Field, Severity, Within};
use reqman_editor::session::{NO_REPOSITORY, Session};

/// A chapter with a text around everything that can stand in one.
const NEEDS_TOLD: &str = r"\section{Storage \& more}
\label{sec:storage}
% Why this matters.
Everything starts from \reqref{NEED-STORE.KEEP-01}, % the first
as \hyperref[sec:storage]{this section} says.

A second paragraph.

\begin{requirement}{NEED-STORE.KEEP-01}[draft][stakeholderRequirement]{Keep things}
The tool shall keep things.

\reqcover{satisfy}{DES}
\end{requirement}

\begin{figure}[h]
  \begin{picture}(40,20)
    \put(0,0){A thing}
  \end{picture}
  \caption{A thing}
  \label{fig:thing}
\end{figure}

\begin{requirement}{NEED-STORE.MORE-01}[draft][stakeholderRequirement]{Keep more}
The tool shall keep more.

\reqcover{satisfy}{DES}
\end{requirement}

\begin{itemize}
  \item Framed:
\begin{requirement}{NEED-STORE.LIST-01}[draft][stakeholderRequirement]{List things}
The tool shall list things.

\reqcover{satisfy}{DES}
\end{requirement}
\end{itemize}

\subsection{Backups}
Every day.
";

fn told() -> Fixture {
    let f = Fixture::new();
    f.write("doc/needs.tex", NEEDS_TOLD);
    f.git(&["commit", "-qam", "Tell it"]);
    f
}

fn text(s: &Session, section: &str, passage: usize) -> api::Document {
    let mut section = s.section(section).unwrap();
    section.passages.swap_remove(passage).document.unwrap()
}

fn check(s: &Session, doc: &api::Document, body: &str) -> api::Checked {
    s.check(&api::Draft { body: body.into(), ..doc.draft.clone() }).unwrap_or_else(|e| panic!("{}", e.message))
}

fn save(s: &mut Session, doc: &api::Document, f: impl FnOnce(&mut api::Draft)) -> Result<api::Saved, api::Refusal> {
    let mut draft = doc.draft.clone();
    f(&mut draft);
    s.save(&api::Save { draft, stamp: doc.stamp.clone() })
}

#[test]
fn a_section_gives_its_title_and_its_passages() {
    let f = told();
    let s = f.open();
    let section = s.section("needs.storage-more").unwrap();
    assert_eq!(
        (section.title.as_str(), section.heading.draft.title.text.as_str()),
        ("Storage & more", "Storage & more")
    );
    let own = Within { section: "needs.storage-more".into(), passage: None };
    assert_eq!(section.heading.draft.within, Some(own));

    let lines: Vec<(u32, u32)> = section.passages.iter().map(|p| p.lines).collect();
    let bodies: Vec<&str> = section
        .passages
        .iter()
        .map(|p| p.document.as_ref().map_or("-", |d| d.draft.body.lines().next().unwrap()))
        .collect();
    // The list holds an artifact, so that it is no text to edit.
    assert_eq!(
        bodies[..2],
        ["Everything starts from \\reqref{NEED-STORE.KEEP-01}, % the first", "\\begin{figure}[h]"],
        "{bodies:?} at {lines:?}"
    );
    assert!(bodies[2..].iter().all(|b| *b == "-") && bodies.len() > 2, "{bodies:?}");
    assert_eq!(lines[..2], [(4, 7), (15, 21)]);
    assert!(section.passages.iter().all(|p| p.file == "doc/needs.tex"));

    // The reader has them apart, and what stands between them besides.
    assert!(section.html.contains("<div class=\"passage\" data-passage=\"0\"><p>Everything"), "{}", section.html);
    assert!(section.html.contains("<div class=\"passage\" data-passage=\"1\">"), "{}", section.html);
    assert!(section.html.contains(" data-held>"), "{}", section.html);
    assert_eq!(section.html.matches("class=\"place artifact\"").count(), 3);
    // Each reads alone as it does there.
    let first = section.passages[0].document.as_ref().unwrap();
    assert!(first.html.contains("A second paragraph.") && !first.html.contains("place artifact"), "{}", first.html);
}

#[test]
fn a_section_without_words_takes_its_first_ones() {
    let f = Fixture::new();
    let mut s = f.open();
    let section = s.section("needs.search").unwrap();
    assert_eq!(section.passages.len(), 1);
    let empty = section.passages[0].document.clone().unwrap();
    assert_eq!(empty.draft.body, "");
    // Nothing written is nothing changed.
    assert!(!save(&mut s, &empty, |_| {}).unwrap().undoable);
    let saved = save(&mut s, &empty, |d| d.body = "What is kept is found.".into()).unwrap();
    assert_eq!(saved.message, "Saved the text of “Search”.");
    assert_eq!(saved.section.as_deref(), Some("needs.search"));
    assert_eq!(saved.key, None);
    let wanted = NEEDS.replacen("\\section{Search}\n", "\\section{Search}\n\nWhat is kept is found.\n", 1);
    assert_eq!(f.read("doc/needs.tex"), wanted);
    assert_eq!(text(&s, "needs.search", 0).draft.body, "What is kept is found.");
    s.step_back(false).unwrap();
    assert_eq!(f.read("doc/needs.tex"), NEEDS);

    // A chapter whose sections lie in a file of their own has its words there.
    let chapter = text(&s, "needs", 0);
    save(&mut s, &chapter, |d| d.body = "The needs, one by one.".into()).unwrap();
    let written = f.read("doc/needs.tex");
    assert!(
        written.contains("The needs, one by one.\n") && !f.read("doc/main.tex").contains("one by one"),
        "{written}"
    );
    assert!(written.find("one by one") < written.find("\\section{Storage}"), "{written}");
}

#[test]
fn an_edit_is_read_and_checked_as_it_is_typed() {
    let f = told();
    let s = f.open();
    let doc = text(&s, "needs.storage-more", 0);
    let same = check(&s, &doc, &doc.draft.body);
    assert_eq!(same.html.as_deref(), Some(doc.html.as_str()));
    assert!(same.problems.is_empty() && same.elsewhere.is_empty(), "{same:?}");

    let more = check(&s, &doc, "Now \\textbf{bold}, as \\reqref{NEED-STORE.LIST-01} says.");
    assert!(more.html.as_ref().unwrap().contains("<strong>bold</strong>"), "{more:?}");
    assert!(more.problems.is_empty(), "{more:?}");

    // A breach is said where it stands.
    let body = "First.\n\nThen \\reqref{NEED-STORE.GONE-01}.";
    let wrong = check(&s, &doc, body);
    let p =
        wrong.problems.iter().find(|p| p.message.contains("NEED-STORE.GONE-01")).unwrap_or_else(|| panic!("{wrong:?}"));
    assert_eq!((p.field, p.severity, p.new), (Field::Body, Severity::Blocking, true));
    let (from, to) = p.span.unwrap();
    assert!(body[from..to].contains("NEED-STORE.GONE-01"), "{}", &body[from..to]);

    // The drawings of the passage count from its own first one.
    let figure = text(&s, "needs.storage-more", 1);
    let drawn = check(&s, &figure, &figure.draft.body.replace("A thing}\n  \\end", "Another}\n  \\end"));
    assert_eq!(drawn.sketches.len(), 1);
    assert!(drawn.sketches[0].source.contains("Another"), "{:?}", drawn.sketches);
    assert_eq!(drawn.html.unwrap().matches("<pre class=\"drawing\"").count(), 1);
}

#[test]
fn what_would_break_the_document_is_refused_where_it_stands() {
    let f = told();
    let mut s = f.open();
    let doc = text(&s, "needs.storage-more", 0);
    for (body, at) in [
        ("One.\n\n\\section{Another}\nTwo.", "\\section"),
        ("One.\n\n\\input{designs}", "\\input"),
        (
            "\\begin{requirement}{NEED-STORE.MORE-01}[draft][stakeholderRequirement]{More}\nx\n\\end{requirement}",
            "\\begin",
        ),
        ("One {brace.", "{"),
        ("\\begin{itemize}\n\\item One", "\\begin"),
        ("The end.\n\\end{document}", "\\end"),
        // What the check passes over counts too, as the form shows it.
        ("\n \nOne {brace.", "{"),
    ] {
        let checked = check(&s, &doc, body);
        let error = checked.problems.iter().find(|p| p.severity == Severity::Error).unwrap_or_else(|| panic!("{body}"));
        let (from, _) = error.span.unwrap_or_else(|| panic!("{error:?}"));
        assert!(body[from..].starts_with(at), "{body}: {error:?}");
        assert!(!checked.saves(), "{body}");
        assert!(save(&mut s, &doc, |d| d.body = body.into()).is_err(), "{body}");
    }
    let heading = s.section("needs.storage-more").unwrap().heading;
    for (title, latex) in
        [("", false), ("  ", true), ("{Open", true), ("A \\input{designs}", true), ("Half % the", true)]
    {
        let title = api::Words { text: title.into(), latex };
        let checked = s.check(&api::Draft { title: title.clone(), ..heading.draft.clone() }).unwrap();
        assert!(checked.problems.iter().any(|p| (p.field, p.severity) == (Field::Title, Severity::Error)), "{title:?}");
        assert!(save(&mut s, &heading, |d| d.title = title.clone()).is_err(), "{title:?}");
    }
    assert_eq!(f.read("doc/needs.tex"), NEEDS_TOLD);

    // A text that an artifact stands in is edited in its file alone.
    let held = Within { section: "needs.storage-more".into(), passage: Some(2) };
    let draft = api::Draft { within: Some(held), body: "Mine.".into(), ..Default::default() };
    let why = s.save(&api::Save { draft, stamp: String::new() }).unwrap_err().message;
    assert_eq!(why, "something else stands in this text of “Storage & more”: edit it in its file");
}

#[test]
fn a_passage_changes_its_own_lines_alone() {
    let f = told();
    let mut s = f.open();
    let doc = text(&s, "needs.storage-more", 0);
    let same = save(&mut s, &doc, |_| {}).unwrap();
    assert_eq!((same.undoable, same.message.as_str()), (false, "“Storage & more” is as the files have it already."));
    let saved =
        save(&mut s, &doc, |d| d.body = d.body.replace("A second paragraph.", "Another one.\n\nAnd a third.")).unwrap();
    let wanted = NEEDS_TOLD.replacen("A second paragraph.", "Another one.\n\nAnd a third.", 1);
    assert_eq!(f.read("doc/needs.tex"), wanted);
    assert!(saved.renamed.is_empty());
    assert_eq!(saved.spec.undo.as_deref(), Some("the edit of the text of “Storage & more”"));
    let undone = s.step_back(false).unwrap();
    assert_eq!(undone.section.as_deref(), Some("needs.storage-more"));
    assert_eq!(f.read("doc/needs.tex"), NEEDS_TOLD);
}

#[test]
fn a_title_is_changed_in_its_heading_and_its_subsections_follow() {
    let f = told();
    let mut s = f.open();
    let heading = s.section("needs.storage-more").unwrap().heading;
    let saved = save(&mut s, &heading, |d| d.title = api::Words::plain("Shelves & boxes")).unwrap();
    assert_eq!(saved.message, "“Storage & more” is now “Shelves & boxes”.");
    assert_eq!(f.read("doc/needs.tex"), NEEDS_TOLD.replacen("{Storage \\& more}", "{Shelves \\& boxes}", 1));
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(
        saved.renamed,
        [
            pair("needs.storage-more", "needs.shelves-boxes"),
            pair("needs.storage-more.backups", "needs.shelves-boxes.backups")
        ]
    );
    assert_eq!(saved.section.as_deref(), Some("needs.shelves-boxes"));
    // The reference to its label reads as it did.
    assert!(s.section("needs.shelves-boxes").unwrap().html.contains("this section"));

    let undone = s.step_back(false).unwrap();
    assert_eq!(f.read("doc/needs.tex"), NEEDS_TOLD);
    assert_eq!(undone.section.as_deref(), Some("needs.storage-more"));
    assert_eq!(undone.renamed[0], pair("needs.shelves-boxes", "needs.storage-more"));
    let redone = s.step_back(true).unwrap();
    assert_eq!(redone.section.as_deref(), Some("needs.shelves-boxes"));
}

#[test]
fn a_text_that_changed_in_its_file_is_not_written_over() {
    let f = told();
    let mut s = f.open();
    let doc = text(&s, "needs.storage-more", 0);
    let theirs = NEEDS_TOLD.replacen("A second", "Their second", 1);
    f.write("doc/needs.tex", &theirs);
    let refused = save(&mut s, &doc, |d| d.body = "Mine.".into()).unwrap_err();
    assert_eq!(refused.message, "“Storage & more” changed in its file since you started to edit it");
    assert!(refused.current.unwrap().draft.body.contains("Their second paragraph."));
    assert_eq!(f.read("doc/needs.tex"), theirs);

    // What changed elsewhere in the file is no reason to refuse it.
    let doc = text(&s, "needs.storage-more", 0);
    f.write("doc/needs.tex", &theirs.replacen("Every day.", "Every night.", 1));
    save(&mut s, &doc, |d| d.body = "Mine.".into()).unwrap();
    let written = f.read("doc/needs.tex");
    assert!(written.contains("Mine.\n") && written.contains("Every night."), "{written}");
}

#[test]
fn outside_git_a_section_is_for_reading_alone() {
    let f = Fixture::bare();
    let mut s = f.open();
    let doc = text(&s, "needs.storage", 0);
    assert!(save(&mut s, &doc, |d| d.body = "Mine.".into()).unwrap_err().message.starts_with(NO_REPOSITORY));
    assert_eq!(f.read("doc/needs.tex"), NEEDS);
}

#[test]
fn a_section_of_a_file_from_windows_keeps_its_line_ends() {
    let f = told();
    let crlf = |text: &str| text.replace('\n', "\r\n");
    f.write("doc/needs.tex", &crlf(NEEDS_TOLD));
    let mut s = f.open();
    let text = s.section("needs.storage-more").unwrap();
    let own = text.passages[0].document.clone().unwrap();
    let mut draft = own.draft.clone();
    draft.body = draft.body.replace("A second paragraph.", "Another\nparagraph.");
    s.save(&api::Save { draft, stamp: own.stamp }).unwrap();
    assert_eq!(f.read("doc/needs.tex"), crlf(&NEEDS_TOLD.replace("A second paragraph.", "Another\nparagraph.")));
    s.step_back(false).unwrap();
    assert_eq!(f.read("doc/needs.tex"), crlf(NEEDS_TOLD));
}

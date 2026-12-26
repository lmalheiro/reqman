//! The commands on a specification in LaTeX, end to end: they read its sources
//! themselves, in the working copy and at each revision, name what is wrong by
//! its file and its line, and write the versions and the references that a
//! change needs into the same files. The prefixes are none that reqman's own
//! specification declares, so that its citation scan finds nothing here.

// IMP-TEST.OUTSIDE-02: satisfy TC-INTEROP.OUTSIDE-02 both steps, on LaTeX sources
// IMP-TEST.CICHECK-02: satisfy TC-CHECK.CICHECK-03 partial: steps 2, 3 and 6 on LaTeX sources, with the file and the line of each breach, also in the SARIF
// IMP-TEST.MARKS-02: satisfy TC-IMPACT.MARKS-02 partial: steps 1, 2 and 5 on LaTeX sources, with marks derived from the main line
// IMP-TEST.LATEX-02: satisfy TC-INTEROP.LATEX-03 partial: step 5, through the commands
// IMP-TEST.RENAMECLI-02: satisfy TC-EDIT.RENAMES-02 partial: step 5, the edits of step 7, and the history and the context of step 8, through the commands on LaTeX sources
// IMP-TEST.GITREADCLI-02: satisfy TC-INTEROP.GITREAD-02 partial: step 1, through the commands on LaTeX sources
// IMP-TEST.EXTERNALSCLI-02: satisfy TC-INTEROP.EXTERNALS-01 partial: step 5, and the rows that follow a rename and a new version, through the commands
// IMP-TEST.ELSEWHERE-08: satisfy TC-INTEROP.ELSEWHERE-01 partial: steps 2 and 3 through the commands on LaTeX sources
// IMP-TEST.SURFACES-01: satisfy TC-AGENT.SURFACES-02 partial: step 6 for the commands that read a working copy, `check` and `fix`, and for `import`, on LaTeX sources

mod fixture;
#[path = "../../reqman-git/tests/prepared/mod.rs"]
mod prepared;

use fixture::{assert_has, Fixture};

const MAIN: &str = r"\documentclass{report}
\usepackage{reqman}
\reqmanoutdir{build}
\reqmantype{NEED}{stakeholderRequirement}{Need: what someone needs}
\reqmantype{USE}{useCase}{Use case: how somebody uses it}
\reqmantype{DEC}{designConstraint}{Decision: why it is so}
\reqmantype{DES}{functionalRequirement}{Design: how it works}
\reqmantype{CHK}{verify}{Test: whether it does}[terminal]
\reqmantype{IMPL}{requirement}{Implementation: the code}[terminal]
\begin{document}
\title{Things}

\chapter{Introduction}
\label{chap:intro}
\input{spec-intro}

\chapter{Needs}
\input{spec-needs}

\chapter{Design}
\input{spec-design}
\end{document}
";

const INTRO: &str = r"The needs come first, see \reqref{NEED-STORE-01}. Before NEED-OLD-01 there was no tool.
";

const NEEDS: &str = r"\section{Storage}

\begin{requirement}{NEED-STORE-01}[accepted][stakeholderRequirement]{Store things}
The system shall store things.

\reqcover{refine}{USE}
\reqcover{satisfy}{DEC}
\end{requirement}

\begin{requirement}{USE-STORE-01}[draft][useCase]{A user stores a thing}
A user stores a thing, and finds it again.

\refine{NEED-STORE-01}
\reqcover{verify}{CHK}
\end{requirement}
";

const DESIGN: &str = r"\section{Files}

\begin{requirement}{DEC-STORE-01}[accepted][designConstraint]{Things in files}
\textbf{Decision:} things are files.

\satisfy{NEED-STORE-01}
\reqcover{satisfy}{DES}
\end{requirement}

\begin{requirement}{DES-STORE-01}[draft][functionalRequirement]{Writing a thing}
Write the thing to its file, as \reqref{DEC-STORE-01} has it.

\satisfy{DEC-STORE-01}
\reqcover{satisfy}{IMPL}
\reqcover{verify}{CHK}
\end{requirement}

\section{Tests}

\begin{requirement}{CHK-STORE-01}[draft][verify]{Write and read back}
Write a thing; expect its file.

\verify{DES-STORE-01}
\end{requirement}

\begin{requirement}{CHK-USE-01}[draft][verify]{Store and find}
Store a thing; expect to find it.

\verify{USE-STORE-01}
\end{requirement}
";

const EXTERNALS: &str = "Source_ID,Target_ID,Rel_Type,URL,Display\r\n\
NEED-STORE-01,STD1,trace,https://example.org/std1,\"STD 1, on storing\"\r\n\
IMPL-OTHER-01,DES-STORE-01,satisfy,https://example.org/other,Another repository\r\n";

/// A small specification in LaTeX, and the code that implements it, in a
/// repository.
fn specification() -> Fixture {
    let f = Fixture::empty();
    f.git(&["init", "-q", "-b", "main"]);
    f.write("docs/spec.tex", MAIN);
    f.write("docs/spec-intro.tex", INTRO);
    f.write("docs/spec-needs.tex", NEEDS);
    f.write("docs/spec-design.tex", DESIGN);
    f.write("docs/spec-externals.csv", EXTERNALS);
    f.write("src/lib.rs", "// IMPL-STORE-01: satisfy DES-STORE-01 the store\npub fn store() {}\n");
    f.commit_all("Add the specification", None);
    f
}

/// The lines of a report under the one that begins with `head`.
fn part<'a>(report: &'a str, head: &str) -> Vec<&'a str> {
    let from = report.lines().skip_while(|line| !line.starts_with(head));
    from.take_while(|line| !line.is_empty()).skip(1).map(str::trim).collect()
}

#[test]
fn the_commands_read_the_sources() {
    let f = specification();
    let report = f.reqman(&["check"]);
    assert_eq!(report.code, 0, "{}{}", report.stdout, report.stderr);
    assert_has(&report, "6 artifacts, 5 relationships, 6 coverage obligations");
    assert_has(&report, "Breaches (0)");
    let shown = f.reqman(&["show", "NEED-STORE-01"]);
    assert_has(&shown, "## NEED-STORE-01 — Store things\n*NEED, stakeholderRequirement* — status: accepted");
    assert_has(&shown, "**Outside the repository:** traces to [STD 1, on storing](https://example.org/std1)");
    assert_has(&shown, "**Refined by:** USE-STORE-01 (A user stores a thing)");
    assert_has(&f.reqman(&["search", "its", "file"]), "2 artifacts match");
    assert_has(&f.reqman(&["overview"]), "| CHK | test case | 2 |");
    assert_has(&f.reqman(&["rules"]), "format.latex");
    let impact = f.reqman(&["impact", "NEED-STORE-01"]);
    assert_has(&impact, "5 dependents reached");
    assert_has(&impact, "src/lib.rs:1 (marker IMPL-STORE-01 satisfy DES-STORE-01)");
    assert_has(&f.reqman(&["citations", "DES-STORE"]), "src/lib.rs:1 marker IMPL-STORE-01 satisfy DES-STORE-01");
    assert_eq!(f.reqman(&["publish", "--out", "page.html"]).code, 0);
    assert!(f.read("page.html").contains("The system shall store things."));

    // The copy that an import writes gives the same answers.
    assert_eq!(f.reqman(&["import", "docs/spec.tex"]).code, 0);
    for args in [&["check"][..], &["show", "DES-STORE"], &["overview"], &["impact", "NEED-STORE"], &["rules"]] {
        let of = |spec: &str| f.reqman(&[&["--spec", spec], args].concat());
        let (sources, copy) = (of("docs/spec.tex"), of("spec"));
        assert_eq!((sources.stdout, sources.code), (copy.stdout, copy.code), "{args:?}");
    }
}

#[test]
fn a_breach_has_its_file_and_its_line() {
    let f = specification();
    f.edit("docs/spec-design.tex", "\\satisfy{DEC-STORE-01}", "\\satisfy{DEC-GONE-01}");
    f.edit("docs/spec-design.tex", "{Write and read back}", "{Write a thing, read it back, and compare the two}");
    f.edit("docs/spec-needs.tex", "and finds it again.", "and finds\nit again: easy_going.");
    f.edit("docs/spec-intro.tex", "there was no tool.", "there was no tool,\nsee \\reqref{NEED-NONE-01} & more.");
    let out = f.reqman(&["check"]);
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    let breaches = part(&out.stdout, "Breaches");
    let expected = [
        "[blocking] model.dangling  DES-STORE-01 (docs/spec-design.tex:10): ",
        "[warning] format.latex  USE-STORE-01 (docs/spec-needs.tex:12): write `\\_`: alone, `_` breaks the document",
        "[warning] format.latex  section introduction (docs/spec-intro.tex:2): write `\\&`: alone, `&` breaks the document",
        "[warning] writing.title-length  CHK-STORE-01 (docs/spec-design.tex:20): ",
        "[blocking] model.dangling  section introduction (docs/spec.tex:13): ",
    ];
    for line in expected {
        assert!(breaches.iter().any(|b| b.starts_with(line)), "expected `{line}` in:\n{}", breaches.join("\n"));
    }

    // From wherever it runs, the places are named from the repository's root.
    let there = f.reqman_from(&f.path("docs"), &["check", "--sarif", "found.sarif"]);
    assert_eq!((there.code, &there.stdout), (1, &out.stdout));
    let sarif: serde_json::Value = serde_json::from_str(&f.read("docs/found.sarif")).unwrap();
    let results = sarif["runs"][0]["results"].as_array().unwrap();
    let places: Vec<(String, u64)> = results
        .iter()
        .map(|r| {
            let at = &r["locations"][0]["physicalLocation"];
            (at["artifactLocation"]["uri"].as_str().unwrap().to_string(), at["region"]["startLine"].as_u64().unwrap())
        })
        .collect();
    // The unmet obligation too, which the text lists apart.
    assert_eq!(places.len(), breaches.len() + 1);
    for (file, line) in [("docs/spec-needs.tex", 12), ("docs/spec-design.tex", 3), ("docs/spec.tex", 13)] {
        assert!(places.contains(&(file.to_string(), line)), "{file}:{line} in {places:?}");
    }
}

#[test]
fn what_keeps_the_sources_from_being_read_has_its_line() {
    let f = specification();
    let broken = [
        ("docs/spec-needs.tex", "\\end{requirement}\n\n", "\n\n", "docs/spec-needs.tex:3: "),
        ("docs/spec-needs.tex", "{USE-STORE-01}", "{USE-STORE}", "docs/spec-needs.tex:10: "),
        ("docs/spec-needs.tex", "[draft]", "[drafty]", "docs/spec-needs.tex:10: "),
        ("docs/spec-design.tex", "{DES-STORE-01}[", "{DEC-STORE-02}[", "docs/spec-design.tex:10: "),
        ("docs/spec.tex", "\\input{spec-design}", "\\input{spec-gone}", "docs/spec.tex:21: \\input{spec-gone}: "),
    ];
    for (file, from, to, place) in broken {
        let before = f.read(file);
        f.edit(file, from, to);
        for args in [&["check"][..], &["check", "--base", "main"], &["show", "NEED-STORE"], &["fix"]] {
            let out = f.reqman(args);
            assert_eq!((out.code, out.stdout.as_str()), (3, ""), "{args:?} of {to}: {}", out.stderr);
            assert!(out.stderr.starts_with(&format!("reqman: {place}")), "{args:?} of {to}: {}", out.stderr);
        }
        f.write(file, &before);
    }
    assert_eq!(f.reqman(&["check"]).code, 0);
}

#[test]
fn an_edit_by_hand_gets_its_version_and_its_references() {
    let f = specification();
    f.git(&["checkout", "-q", "-b", "change"]);
    // Altered without its next version.
    f.edit("docs/spec-needs.tex", "store things.", "store every thing.");
    f.commit_all("Alter the need", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert_has(&out, "[blocking] history.version  NEED-STORE-01 (docs/spec-needs.tex:3): ");

    let sources = ["docs/spec-design.tex", "docs/spec-externals.csv", "docs/spec-intro.tex", "docs/spec-needs.tex"];
    let before = sources.map(|file| f.read(file));
    let told = "version: NEED-STORE-01 -> NEED-STORE-02\n\
reference in docs/spec-design.tex:6: NEED-STORE-01 -> NEED-STORE-02\n\
reference in docs/spec-externals.csv: NEED-STORE-01 -> NEED-STORE-02\n\
reference in docs/spec-intro.tex:1: NEED-STORE-01 -> NEED-STORE-02\n\
reference in docs/spec-needs.tex:13: NEED-STORE-01 -> NEED-STORE-02\n";
    let dry = f.reqman(&["fix", "--dry-run"]);
    assert_eq!((dry.code, dry.stdout.as_str()), (0, told), "{}", dry.stderr);
    assert_eq!(sources.map(|file| f.read(file)), before, "a dry run writes nothing");
    let fixed = f.reqman(&["fix"]);
    assert_eq!(fixed.stdout, format!("{told}\nWrote {}.\n", sources.join(", ")), "{}", fixed.stderr);
    // The identifiers alone are others: what a sentence tells of an artifact
    // that is gone stays, and so does every line end.
    for (file, text) in sources.iter().zip(&before) {
        assert_eq!(f.read(file), text.replace("NEED-STORE-01", "NEED-STORE-02"), "{file}");
    }
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert_has(&f.reqman(&["fix"]), "Nothing to fix");

    // A next version given by hand, with a reference left behind.
    f.git(&["checkout", "-q", "--", "."]);
    f.edit("docs/spec-needs.tex", "{NEED-STORE-01}[", "{NEED-STORE-02}[");
    f.edit("docs/spec-needs.tex", "\\refine{NEED-STORE-01}", "\\refine{NEED-STORE-02}");
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1);
    assert_has(&out, "history.stale-reference  DEC-STORE-01 (docs/spec-design.tex:3): ");
    assert_eq!(f.reqman(&["fix"]).code, 0);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);

    // A status alone changes no version, and neither does a comment.
    f.git(&["checkout", "-qf", "main"]);
    f.edit("docs/spec-needs.tex", "[draft]", "[proposed]");
    f.edit("docs/spec-needs.tex", "The system shall", "% Of the workshop.\nThe system shall");
    assert_has(&f.reqman(&["fix"]), "Nothing to fix");
}

#[test]
fn a_fix_leaves_everything_else_as_it_is() {
    let f = specification();
    // A file as Git for Windows checks it out, and one that mixes the ends.
    let needs = NEEDS.replace("{NEED-STORE-01}[", "{NEED-STORE-03}[").replace('\n', "\r\n");
    f.write("docs/spec-needs.tex", &needs);
    let intro = "Before NEED-STORE-02 there was no tool,\r\nas \\reqref{NEED-STORE-01} has it.\n\
% As \\reqref{NEED-STORE-01} had it.\nSee \\reqref[the store]{ NEED-STORE-02 }\r\nand \\reqref{DES-STORE-01}.\n";
    f.write("docs/spec-intro.tex", intro);
    f.edit("docs/spec-design.tex", "{DES-STORE-01}[", "{DES-WRITE-01}[");
    f.edit("docs/spec-design.tex", "{Writing a thing}\n", "{Writing a thing}\n% formerly DES-STORE\n");
    let design = f.read("docs/spec-design.tex");
    f.commit_all("Leave references behind", None);

    let out = f.reqman(&["check"]);
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert_has(&out, "which was renamed; the current identifier is DES-WRITE-01");
    let fixed = f.reqman(&["fix", "--base", "HEAD"]);
    assert_eq!(fixed.code, 0, "{}{}", fixed.stdout, fixed.stderr);
    assert!(!fixed.stdout.contains("version:"), "nothing is altered: {}", fixed.stdout);
    assert_has(&fixed, "reference in docs/spec-intro.tex:4: NEED-STORE-02 -> NEED-STORE-03");
    // What the reader of a reference sees leads on, and a sentence or a
    // comment about an earlier version may mean that one.
    let follow = [
        ("has it.", "\\reqref{NEED-STORE-01} has it.", "\\reqref{NEED-STORE-03} has it."),
        ("the store", "{ NEED-STORE-02 }", "{ NEED-STORE-03 }"),
        ("and", "\\reqref{DES-STORE-01}", "\\reqref{DES-WRITE-01}"),
    ];
    let expected = follow.iter().fold(intro.to_string(), |text, (_, from, to)| text.replacen(from, to, 1));
    assert_eq!(f.read("docs/spec-intro.tex"), expected);
    assert_eq!(f.read("docs/spec-needs.tex"), needs.replace("NEED-STORE-01", "NEED-STORE-03"));
    let expected = design.replace("NEED-STORE-01", "NEED-STORE-03").replace("\\verify{DES-STORE-01}", "\\verify{DES-WRITE-01}");
    assert_eq!(f.read("docs/spec-design.tex"), expected);
    // Of the links outside, one from an artifact follows it, and one to an
    // artifact takes its new key.
    let expected = EXTERNALS.replace("NEED-STORE-01", "NEED-STORE-03").replace("DES-STORE-01", "DES-WRITE-01");
    assert_eq!(f.read("docs/spec-externals.csv"), expected);

    // The code is the developer's: its citations are reported.
    assert_eq!(f.read("src/lib.rs"), "// IMPL-STORE-01: satisfy DES-STORE-01 the store\npub fn store() {}\n");
    let out = f.reqman(&["check"]);
    assert_eq!(part(&out.stdout, "Breaches").len(), 1, "{}", out.stdout);
    assert_has(&out, "[blocking] code.stale-citation  src/lib.rs:1: ");
}

#[test]
fn a_rename_by_hand_keeps_the_earlier_key() {
    let f = specification();
    f.git(&["checkout", "-q", "-b", "rename"]);
    f.edit("docs/spec-needs.tex", "{NEED-STORE-01}[", "{NEED-KEEP-01}[");
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    let forgotten = "[blocking] model.former-key  NEED-KEEP-01 (docs/spec-needs.tex:3): the change renames NEED-STORE to \
                     NEED-KEEP, which does not keep NEED-STORE as a former key";
    assert_has(&out, forgotten);
    f.edit("docs/spec-needs.tex", "{Store things}\n", "{Store things}\n% formerly NEED-STORE\n");
    let fixed = f.reqman(&["fix"]);
    assert!(fixed.code == 0 && !fixed.stdout.contains("version:"), "{}{}", fixed.stdout, fixed.stderr);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert_has(&f.reqman(&["show", "NEED-STORE-01"]), "NEED-STORE-01 was renamed: the specification holds NEED-KEEP-01.");
}

#[test]
fn suspect_artifacts_are_open_items_once_somebody_reviews() {
    let f = specification();
    f.edit("docs/spec-needs.tex", "store things.", "store every thing.");
    assert_eq!(f.reqman(&["fix", "--base", "HEAD"]).code, 0);
    f.commit_all("Alter the need", None);
    let suspects = f.reqman(&["suspects"]);
    assert_has(&suspects, "2 suspect artifacts");
    assert_has(&suspects, "NEED-STORE-01 became NEED-STORE-02");
    // Nobody reviews here, so nothing would ever clear a mark.
    let out = f.reqman(&["check"]);
    assert_has(&out, "Open items (0)");
    assert_has(&out, "Suspect artifacts are left out, since the project records no reviews");
    let marked = "**Suspect since:** NEED-STORE-01 became NEED-STORE-02";
    assert!(!f.reqman(&["show", "DEC-STORE", "--depth", "0"]).stdout.contains(marked));

    // The records stand beside the main file, or beside the project file.
    let review = f.reqman(&["review", "USE-STORE-01", "--answers", "NEED-STORE-02", "--reviewer", "Ann"]);
    let at = review.stdout.trim_end().rsplit(' ').next().unwrap().trim_end_matches('.').to_string();
    assert!(at.starts_with("docs/records/review/") && f.path(&at).is_file(), "{}{}", review.stdout, review.stderr);
    let out = f.reqman(&["check"]);
    assert_eq!(part(&out.stdout, "Open items"), ["DEC-STORE-01  suspect since NEED-STORE-01 became NEED-STORE-02"]);
    assert_has(&f.reqman(&["show", "DEC-STORE", "--depth", "0"]), marked);
    f.write("reqman.toml", "[agents]\naddresses = [\"agent@example.org\"]\n");
    let review = f.reqman(&["review", "DEC-STORE-01", "--answers", "NEED-STORE-02", "--agent", "Bot 1.0"]);
    assert_has(&review, " in records/review/");
    let id = review.stdout.split_whitespace().nth(3).unwrap().to_string();
    assert_has(&f.reqman(&["suspects"]), "wait for a human user's approval");
    assert_eq!(f.reqman(&["approve", &id, "--approver", "Ann"]).code, 0);
    assert_has(&f.reqman(&["suspects"]), "0 suspect artifacts");
    f.commit_all("Review the dependents", None);

    // Records are only added, wherever they stand, and one that cannot be
    // read is named.
    f.git(&["checkout", "-q", "-b", "records"]);
    f.edit(&at, "verdict: holds", "verdict: revised");
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1);
    assert_has(&out, "[blocking] records.only-added  ");
    assert_has(&out, &at);
    f.write(&at, "no record\n");
    assert_has(&f.reqman(&["check"]), &format!("[blocking] format.schema  {at}: "));
    f.git(&["checkout", "-q", "--", "."]);

    // Only humans settle conflicts.
    f.write("docs/records/resolution/01JRESOLUTION0000000000000.yaml", "follows: 01JCONFLICT0000000000000000\ndecision: keep both\nuser: Bot\ntime: 2026-12-06T10:00:00Z\n");
    f.commit_all("Resolve a conflict", Some("Bot 1.0 <agent@example.org>"));
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert_has(&out, "conflict.human");
}

#[test]
fn the_history_goes_along_the_main_line() {
    let f = specification();
    f.edit("docs/spec-needs.tex", "store things.", "store every thing.");
    assert_eq!(f.reqman(&["fix", "--base", "HEAD"]).code, 0);
    f.commit_all("Alter the need", None);
    // A state that nobody can read takes no part in it.
    let needs = f.read("docs/spec-needs.tex");
    f.edit("docs/spec-needs.tex", "\\end{requirement}\n\n", "\n\n");
    f.commit_all("Break the file", None);
    f.write("docs/spec-needs.tex", &needs);
    f.commit_all("Mend it", None);
    // Another name for the file, and another identifier for the artifact.
    f.git(&["mv", "docs/spec-needs.tex", "docs/spec-wishes.tex"]);
    f.edit("docs/spec.tex", "\\input{spec-needs}", "\\input{spec-wishes}");
    f.edit("docs/spec-wishes.tex", "{NEED-STORE-02}[", "{NEED-KEEP-02}[");
    f.edit("docs/spec-wishes.tex", "{Store things}\n", "{Store things}\n% formerly NEED-STORE\n");
    assert_eq!(f.reqman(&["fix", "--base", "HEAD"]).code, 0);
    f.commit_all("Rename the need", None);

    for key in ["NEED-STORE", "NEED-KEEP-02"] {
        let out = f.reqman(&["history", key]);
        let versions: Vec<&str> = out.stdout.lines().filter(|line| line.starts_with("- ")).collect();
        let expected = ["NEED-STORE-01", "NEED-STORE-02", "NEED-KEEP-02"].map(|id| format!("- {id} [accepted] — Store things"));
        assert_eq!(versions, expected, "{key}: {}{}", out.stdout, out.stderr);
    }
    assert_has(&f.reqman(&["diff", "NEED-STORE", "--from", "1"]), "store [-things.-]{+every thing.+}");
    // A rename alters nothing, so it marks nobody.
    assert!(!f.reqman(&["suspects"]).stdout.contains("NEED-KEEP"));

    // A revision is read as it was, with its own files.
    assert_has(&f.reqman(&["check", "--rev", "HEAD~4"]), "Checks of revision HEAD~4: 6 artifacts");
    let broken = f.reqman(&["check", "--rev", "HEAD~2"]);
    assert_eq!(broken.code, 3);
    assert!(broken.stderr.starts_with("reqman: docs/spec-needs.tex:3: "), "{}", broken.stderr);
    let impact = f.reqman(&["impact", "--base", "HEAD~4", "--head", "HEAD~3"]);
    assert_has(&impact, "Impact of altering NEED-STORE-01: 5 dependents reached");
    let digest = f.reqman(&["digest", "--base", "HEAD~4"]);
    assert_has(&digest, "## NEED-KEEP-02 — renamed from NEED-STORE-01\n");
    assert_has(&digest, "store [-things.-]{+every thing.+}");
    assert!(!digest.stdout.contains("removed"), "{}", digest.stdout);
    assert_eq!(f.reqman(&["publish", "--rev", "HEAD~4", "--out", "page.html"]).code, 0);
    assert!(f.read("page.html").contains("The system shall store things."));

    // A new specification brings in all that it holds.
    f.git(&["checkout", "-q", "--orphan", "before"]);
    f.git(&["rm", "-rfq", "docs"]);
    f.commit_all("The code alone", None);
    f.git(&["checkout", "-q", "main"]);
    f.edit("docs/spec-wishes.tex", "\\reqcover{satisfy}{DEC}\n", "\\reqcover{satisfy}{USE}\n");
    let out = f.reqman(&["check", "--base", "before"]);
    assert_has(&out, "1 breach brought in, 0 blocking.");
    assert_has(&out, "coverage.unmet  NEED-KEEP-02 (docs/spec-wishes.tex:3): ");
}

#[test]
fn a_breach_of_the_main_line_fails_no_change_that_versions_or_renames_what_it_names() {
    let f = specification();
    // A test case satisfies a decision, which none may.
    let old = "\\verify{USE-STORE-01}\n";
    let breach = "\\verify{USE-STORE-01}\n\\satisfy{DEC-STORE-01}\n";
    f.edit("docs/spec-design.tex", old, breach);
    f.commit_all("A breach on the main line", None);
    let held = f.reqman(&["check"]);
    assert_eq!(held.code, 1, "{}{}", held.stdout, held.stderr);
    assert_has(&held, "[blocking] structure.roles  CHK-USE-01 (docs/spec-design.tex:");
    f.git(&["checkout", "-q", "-b", "change"]);
    let design = f.read("docs/spec-design.tex");
    let edits: [&[(&str, &str)]; 4] = [
        &[("\\section{Files}\n", "\\section{Files}\nHow things are kept.\n\n")],
        &[("things are files.", "each thing is a file.")],
        &[("{DEC-STORE-01}[accepted][designConstraint]{Things in files}\n", "{DEC-FILES-01}[accepted][designConstraint]{Things in files}\n% formerly DEC-STORE\n")],
        &[("Store a thing; expect to find it.", "Store each thing; expect to find it."), ("{CHK-USE-01}[draft][verify]{Store and find}\n", "{CHK-FIND-01}[draft][verify]{Store and find}\n% formerly CHK-USE\n")],
    ];
    for changed in edits {
        for (from, to) in changed {
            f.edit("docs/spec-design.tex", from, to);
        }
        let fixed = f.reqman(&["fix"]);
        assert_eq!(fixed.code, 0, "{changed:?}: {}", fixed.stderr);
        let out = f.reqman(&["check", "--base"]);
        assert_eq!(out.code, 0, "{changed:?}: {}{}", out.stdout, out.stderr);
        assert_has(&out, ": 0 breaches brought in, 0 blocking.");
        f.write("docs/spec-design.tex", &design);
    }
    // One more with the same words is new.
    f.edit("docs/spec-design.tex", breach, "\\verify{USE-STORE-01}\n\\satisfy{DEC-STORE-01}\n\\satisfy{DEC-STORE-01}\n");
    let out = f.reqman(&["check", "--base"]);
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert_has(&out, ": 1 breach brought in, 1 blocking.");
}

#[test]
fn the_specification_is_found_or_named() {
    let f = specification();
    let holds = |dir: &str, args: &[&str]| {
        let out = f.reqman_from(&f.path(dir), &[args, &["overview"]].concat());
        assert_eq!(out.code, 0, "{dir} {args:?}: {}", out.stderr);
        let need = out.stdout.lines().find(|line| line.starts_with("| NEED")).unwrap_or_default().to_string();
        (need.contains("| 1 | 0 | 0 | 1 |"), out.stderr)
    };
    let (ours, quiet) = (true, String::new());
    for (dir, args) in [("", &[][..]), ("docs", &[]), ("src", &[]), ("", &["--spec", "docs"]), ("src", &["--spec", "../docs/spec.tex"])] {
        assert_eq!(holds(dir, args), (ours, quiet.clone()), "{dir} {args:?}");
    }
    // One that lies deeper is not meant, and a document without types is no
    // specification. One as near to the root might be.
    f.write("notes/talk.tex", "\\documentclass{article}\n\\begin{document}\nHello.\n\\end{document}\n");
    f.write("tests/data/other.tex", LATEX_OTHER);
    assert_eq!(holds("", &[]), (ours, quiet.clone()));
    f.write("manual/other.tex", LATEX_OTHER);
    let told = "reqman: takes docs/spec.tex, and not manual/other.tex: name the one that you mean with --spec\n";
    assert_eq!(holds("", &[]), (ours, told.to_string()));
    assert_eq!(holds("", &["--spec", "manual"]), (!ours, quiet.clone()));
    assert_eq!(holds("", &["--spec", "docs/spec.tex"]), (ours, quiet.clone()));

    // The copy in Markdown is read where it is named, or by who stands in it.
    assert_eq!(f.reqman(&["import", "manual/other.tex", "--out", "copy"]).code, 0);
    for (dir, args) in [("", &["--spec", "copy"][..]), ("", &["--spec", "copy/reqman.toml"]), ("copy", &[]), ("copy/artifacts", &[])] {
        assert_eq!(holds(dir, args), (!ours, quiet.clone()), "{dir} {args:?}");
    }
    let why = |args: &[&str]| {
        let out = f.reqman(&[args, &["overview"]].concat());
        assert_eq!((out.code, out.stdout.as_str()), (3, ""), "{args:?}");
        out.stderr
    };
    assert!(why(&["--spec", "notes/talk.tex"]).contains("is no specification's main file"));
    assert!(why(&["--spec", "notes"]).contains("holds no specification: neither a LaTeX file"));
    assert!(why(&["--spec", "gone"]).contains("gone"));
    for gone in ["docs", "manual", "copy", "tests"] {
        std::fs::remove_dir_all(f.path(gone)).unwrap();
    }
    assert!(why(&[]).contains("no specification found: name its main file in LaTeX"));
}

const LATEX_OTHER: &str = r"\documentclass{report}
\usepackage{reqman}
\reqmantype{NEED}{stakeholderRequirement}{Need: what someone needs}
\begin{document}
\chapter{Needs}
\begin{requirement}{NEED-OTHER-01}[draft][stakeholderRequirement]{Another}
The other system shall store things.

\reqterminal[none is needed]
\end{requirement}
\end{document}
";

#[test]
fn agents_reach_the_sources_through_mcp() {
    let f = specification();
    f.edit("docs/spec-needs.tex", "store things.", "store every thing.");
    assert_eq!(f.reqman(&["fix", "--base", "HEAD"]).code, 0);
    f.commit_all("Alter the need", None);
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_reqman"))
        .arg("-C")
        .arg(f.dir.path())
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let stdin = child.stdin.as_mut().unwrap();
        for (id, call) in [
            r#"{"name":"artifacts_get","arguments":{"id":"NEED-STORE","depth":0}}"#,
            r#"{"name":"specification_check","arguments":{}}"#,
            r#"{"name":"impact_review","arguments":{"dependent":"USE-STORE-01","answers":"NEED-STORE-02","verdict":"holds","agent":"Bot 1.0"}}"#,
        ]
        .iter()
        .enumerate()
        {
            writeln!(stdin, r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{call}}}"#).unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    let texts: Vec<String> = said
        .lines()
        .map(|line| {
            let answer: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(answer["result"]["isError"], false, "{line}");
            answer["result"]["content"][0]["text"].as_str().unwrap().to_string()
        })
        .collect();
    assert_eq!(texts.len(), 3, "{said}");
    assert!(texts[0].contains("## NEED-STORE-02 — Store things"), "{}", texts[0]);
    assert!(texts[1].contains("6 artifacts, 5 relationships"), "{}", texts[1]);
    assert_eq!(std::fs::read_dir(f.path("docs/records/review")).unwrap().count(), 1, "{}", texts[2]);
}

#[test]
fn no_command_starts_a_program_that_the_repository_names() {
    let f = specification();
    f.edit("docs/spec-needs.tex", "store things.", "store every thing.");
    assert_eq!(f.reqman(&["fix", "--base", "HEAD"]).code, 0);
    f.commit_all("Alter the need", None);
    f.git(&["checkout", "-q", "-b", "work"]);
    f.edit("docs/spec-needs.tex", "[accepted]", "[implemented]");
    f.commit_all("Implement the need", None);
    let programs = prepared::Programs::new();
    prepared::prepare(f.dir.path(), &programs);
    prepared::git(f.dir.path(), &["status"]);
    prepared::git(f.dir.path(), &["diff", "main"]);
    prepared::git(f.dir.path(), &["log", "-1"]);
    let ran = programs.ran();
    assert!(["clean", "fsmonitor", "gpg"].iter().all(|name| ran.iter().any(|r| r == name)), "Git starts them: {ran:?}");
    // The files another time than the index has, once more.
    f.edit("docs/spec-needs.tex", "[implemented]", "[accepted]");

    let out = f.dir.path().join("out.html").display().to_string();
    let commands: [&[&str]; 16] = [
        &["check"],
        &["check", "--rev", "HEAD"],
        &["check", "--base", "main"],
        &["check", "--base", "main", "--head", "HEAD"],
        &["fix", "--dry-run"],
        &["show", "NEED-STORE-02"],
        &["search", "thing"],
        &["overview"],
        &["rules"],
        &["impact", "--base", "main"],
        &["suspects"],
        &["citations", "DES-STORE"],
        &["history", "NEED-STORE"],
        &["diff", "NEED-STORE"],
        &["digest", "--base", "main"],
        &["publish", "--out", &out],
    ];
    for args in commands {
        let out = f.reqman(args);
        assert_eq!(programs.ran(), [""; 0], "reqman {args:?} started them");
        assert!(out.code < 2, "reqman {args:?}: {}", out.stderr);
    }
    let review = f.reqman(&["review", "USE-STORE-01", "--answers", "NEED-STORE-02", "--reviewer", "Ann"]);
    assert_eq!((review.code, programs.ran()), (0, vec![]), "{}", review.stderr);
}

/// The sources, the project file and the records may be links, and those of a
/// stranger's project may lead to files of the user's.
#[test]
fn no_command_follows_a_link_out_of_the_project() {
    let f = specification();
    let own = tempfile::tempdir().unwrap();
    let theirs = own.path().join("needs.tex");
    std::fs::write(&theirs, NEEDS).unwrap();
    std::fs::write(own.path().join("reqman.toml"), "[rules]\ntitle-limit = 5\n").unwrap();
    std::fs::create_dir(own.path().join("records")).unwrap();
    std::fs::rename(f.path("docs/spec-needs.tex"), f.path("docs/kept.tex")).unwrap();
    if !prepared::link("kept.tex", &f.path("docs/spec-needs.tex")) {
        return;
    }
    assert_eq!(f.reqman(&["check"]).code, 0, "a link within the project is followed");
    std::fs::remove_file(f.path("docs/spec-needs.tex")).unwrap();
    prepared::link(&theirs, &f.path("docs/spec-needs.tex"));
    f.edit("docs/spec-design.tex", "{Things in files}", "{All things in files}");
    for args in [&["check"][..], &["show", "NEED-STORE-01"], &["fix"], &["publish", "--out", "page.html"]] {
        let out = f.reqman(args);
        assert_eq!(out.code, 3, "{args:?}: {}{}", out.stdout, out.stderr);
        assert!(out.stderr.contains("docs/spec-needs.tex leads out of the project's directory"), "{args:?}: {}", out.stderr);
    }
    assert_eq!(std::fs::read_to_string(&theirs).unwrap(), NEEDS);

    std::fs::remove_file(f.path("docs/spec-needs.tex")).unwrap();
    std::fs::rename(f.path("docs/kept.tex"), f.path("docs/spec-needs.tex")).unwrap();
    prepared::link(own.path().join("records"), &f.path("docs/records"));
    let review = f.reqman(&["review", "USE-STORE-01", "--answers", "NEED-STORE-01", "--reviewer", "Ann"]);
    assert_eq!(review.code, 3, "{}", review.stdout);
    assert!(review.stderr.contains("leads out of the project's directory"), "{}", review.stderr);
    assert_eq!(std::fs::read_dir(own.path().join("records")).unwrap().count(), 0);
    // The settings of another project count for nothing here.
    prepared::link(own.path().join("reqman.toml"), &f.path("reqman.toml"));
    let out = f.reqman(&["check"]);
    assert!(!out.stdout.contains("writing.title-length"), "{}{}", out.stdout, out.stderr);
}

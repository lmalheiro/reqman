//! Renamed artifacts: a new type or SUBID keeps the version, alters nothing,
//! and leaves the earlier key to the artifact (FDS-EDIT.RENAME-02).

// IMP-TEST.RENAMECORE-01: satisfy TC-EDIT.RENAMES-02 partial: steps 2, 3 and 5 to 8 in the core library, on states in Markdown; the editor's part is in the tests of reqman-editor
// IMP-TEST.BASELINE-01: satisfy TC-CHECK.CICHECK-03 partial: step 3 in the core library, on breaches that name artifacts which a change versions or renames

use reqman_core::State;
use reqman_core::check::{ChangeFacts, Diagnostic, Input, brought_in, check, compare};
use reqman_core::cite::{CiteKind, Citation};
use reqman_core::edits::{self, GeneratedEdit, Renames};
use reqman_core::format;
use reqman_core::ident::{Ident, Key};
use reqman_core::marks::{self, AlterationKind, ChangeSetRef};
use reqman_core::records::Review;
use std::collections::BTreeMap;

const PROJECT: &str = "[[type]]\nprefix = \"NEED\"\nrole = \"requirement\"\nstereotype = \"s\"\ndescription = \"d\"\n\n\
[[type]]\nprefix = \"DES\"\nrole = \"design\"\nstereotype = \"s\"\ndescription = \"d\"\n";

/// A state of artifacts, each with its version, what its front matter adds
/// and its body.
fn state(artifacts: &[(&str, u32, &str, &str)]) -> State {
    let mut files = BTreeMap::from([("reqman.toml".to_string(), PROJECT.to_string())]);
    for (key, version, front, body) in artifacts {
        files.insert(
            format!("artifacts/{}.md", key.replacen('-', "/", 1)),
            format!("---\nversion: {version}\nstatus: draft\ntitle: Keep things\n{front}---\n\n{body}\n"),
        );
    }
    let loaded = State::load(&files).unwrap();
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    loaded.state
}

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn ident(text: &str) -> Ident {
    Ident::parse(text).unwrap()
}

const KEEP: &str = "The tool shall keep things.";
const FORMERLY_A: &str = "formerly:\n  - NEED-A\n";

/// A design that satisfies the need `need` and refers to it in its body.
fn design(need: &str) -> (&'static str, u32, String, String) {
    let file = need.rsplit_once('-').unwrap().0.replacen('-', "/", 1);
    (
        "DES-B",
        1,
        format!("relationships:\n  satisfy:\n  - {need}\n"),
        format!("It writes them, as [{need}](../{file}.md) asks."),
    )
}

fn with_design<'a>(need: (&'a str, u32, &'a str, &'a str), d: &'a (&'static str, u32, String, String)) -> State {
    state(&[need, (d.0, d.1, &d.2, &d.3)])
}

fn the_checks(st: &State, citations: &[Citation]) -> Vec<Diagnostic> {
    let input = Input { state: st, label: "the test".to_string(), format: &[], citations, marks: None };
    check(&input).diagnostics
}

fn messages(ds: &[Diagnostic], rule: &str) -> Vec<String> {
    ds.iter().filter(|d| d.rule == rule).map(|d| d.message.clone()).collect()
}

#[test]
fn a_rename_and_the_references_that_follow_it_alter_nothing() {
    let base = with_design(("NEED-A", 1, "", KEEP), &design("NEED-A-01"));
    let head = with_design(("NEED-C", 1, FORMERLY_A, KEEP), &design("NEED-C-01"));
    let renames = Renames::between(&base, &head);
    assert_eq!(renames.get(&key("NEED-A")), Some(&key("NEED-C")));
    assert_eq!(renames.get(&key("DES-B")), None);
    assert_eq!(head.renamed(&key("NEED-A")).map(|a| a.id.to_string()), Some("NEED-C-01".into()));
    assert_eq!(head.holder(&key("NEED-A")).map(|a| a.id.to_string()), Some("NEED-C-01".into()));
    assert!(head.get(&key("NEED-A")).is_none());

    assert_eq!(edits::versions(&base, &head), []);
    assert_eq!(marks::alterations(&base, &head), []);
    assert_eq!(compare(&base, &head, &ChangeFacts::default()), []);
    let found = the_checks(&head, &[]);
    assert!(found.iter().all(|d| !d.rule.starts_with("history.") && !d.rule.starts_with("model.")), "{found:?}");
}

#[test]
fn a_renamed_and_altered_artifact_takes_its_next_version_once() {
    let base = with_design(("NEED-A", 1, "", KEEP), &design("NEED-A-01"));
    let more = "The tool shall keep all things.";
    let head = with_design(("NEED-C", 1, FORMERLY_A, more), &design("NEED-C-01"));
    assert_eq!(edits::versions(&base, &head), [(ident("NEED-C-01"), ident("NEED-C-02"))]);
    assert_eq!(
        messages(&compare(&base, &head, &ChangeFacts::default()), "history.version"),
        ["the title or the body changed since NEED-A-01, so the version should be NEED-C-02"]
    );
    let alterations = marks::alterations(&base, &head);
    assert_eq!(alterations.len(), 1);
    assert_eq!(alterations[0].kind, AlterationKind::Altered);
    assert_eq!((alterations[0].before.to_string(), alterations[0].answered_by().to_string()), ("NEED-A-01".into(), "NEED-C-01".into()));

    let (fixed, generated) = edits::generate(Some(&base), &head);
    assert_eq!(fixed.get(&key("NEED-C")).unwrap().id, ident("NEED-C-02"));
    assert!(generated.contains(&GeneratedEdit::Version { from: ident("NEED-C-01"), to: ident("NEED-C-02") }));
    assert_eq!(fixed.get(&key("DES-B")).unwrap().body, "It writes them, as [NEED-C-02](../NEED/C.md) asks.");
    assert_eq!(compare(&base, &fixed, &ChangeFacts::default()), []);

    // A new version without an alteration is a breach, renamed or not.
    let head = with_design(("NEED-C", 2, FORMERLY_A, KEEP), &design("NEED-C-02"));
    assert_eq!(
        messages(&compare(&base, &head, &ChangeFacts::default()), "history.version"),
        ["the version changed from NEED-A-01 without an alteration of the title or the body"]
    );
}

#[test]
fn a_rename_that_forgets_the_earlier_key_is_refused() {
    let base = with_design(("NEED-A", 1, "", KEEP), &design("NEED-A-01"));
    let head = with_design(("NEED-C", 1, "", KEEP), &design("NEED-C-01"));
    let facts = ChangeFacts {
        renamed: vec![("artifacts/NEED/A.md".into(), "artifacts/NEED/C.md".into())],
        ..Default::default()
    };
    let forgotten = ["the change renames NEED-A to NEED-C, which does not keep NEED-A as a former key"];
    assert_eq!(messages(&compare(&base, &head, &facts), "model.former-key"), forgotten);
    // In LaTeX, no file tells. The words do, also of one that names itself, and
    // whatever its version is. Under other words, it is another artifact.
    let itself = "The tool shall keep things, as [NEED-A-02](A.md) says.";
    let base_of = |body: &str| state(&[("NEED-A", 2, "", body)]);
    let head_of = |body: &str| state(&[("NEED-C", 2, "", body), ("NEED-D", 1, "", "The tool shall find things.")]);
    let told = |base: &State, head: &State| {
        let ds = compare(base, head, &ChangeFacts::default());
        (messages(&ds, "model.former-key"), messages(&ds, "history.version"))
    };
    let (known, none) = (forgotten.map(String::from).to_vec(), Vec::<String>::new());
    assert_eq!(told(&base_of(KEEP), &head_of(KEEP)), (known.clone(), none.clone()));
    assert_eq!(told(&base_of(itself), &head_of(&itself.replace("[NEED-A-02](A.md)", "[NEED-C-02](C.md)"))), (known, none.clone()));
    let another = told(&base_of(KEEP), &head_of("The tool shall hold things."));
    assert_eq!(another, (none, vec!["a new artifact starts at version 01".to_string()]));
    // Without the earlier key, the artifact is another one, and the design
    // that refers to it now refers to another.
    let kinds: Vec<(AlterationKind, String)> =
        marks::alterations(&base, &head).iter().map(|a| (a.kind, a.before.to_string())).collect();
    assert_eq!(kinds, [(AlterationKind::Altered, "DES-B-01".into()), (AlterationKind::Removed, "NEED-A-01".into())]);

    let head = with_design(("NEED-C", 1, FORMERLY_A, KEEP), &design("NEED-C-01"));
    assert_eq!(compare(&base, &head, &facts), []);
}

#[test]
fn a_former_key_stays_its_artifacts() {
    let taken = state(&[("NEED-C", 1, FORMERLY_A, KEEP), ("NEED-A", 1, "", "The tool shall find things.")]);
    assert_eq!(
        messages(&the_checks(&taken, &[]), "model.former-taken"),
        ["NEED-A-01 takes the key NEED-A, which NEED-C-01 keeps as a former key"]
    );
    let own = state(&[("NEED-C", 1, "formerly:\n  - NEED-C\n", KEEP)]);
    assert_eq!(messages(&the_checks(&own, &[]), "model.former-taken"), ["NEED-C-01 keeps its own key as a former key"]);
    let both = state(&[("NEED-C", 1, FORMERLY_A, KEEP), ("NEED-D", 1, FORMERLY_A, "The tool shall find things.")]);
    assert_eq!(
        messages(&the_checks(&both, &[]), "model.former-taken"),
        ["NEED-C-01 and NEED-D-01 both keep the former key NEED-A"]
    );
}

#[test]
fn a_former_key_in_a_reference_or_in_code_is_stale_and_names_the_current_one() {
    let head = with_design(("NEED-C", 1, FORMERLY_A, KEEP), &design("NEED-A-01"));
    let mention = Citation { file: "src/lib.rs".into(), line: 3, kind: CiteKind::Mention, cited: ident("NEED-A-01"), marker: None };
    let found = the_checks(&head, &[mention]);
    assert_eq!(
        messages(&found, "history.stale-reference"),
        [
            "satisfy relationship to NEED-A-01, which was renamed; the current identifier is NEED-C-01",
            "a reference to NEED-A-01, which was renamed; the current identifier is NEED-C-01",
        ]
    );
    assert_eq!(
        messages(&found, "code.stale-citation"),
        ["the mention cites NEED-A-01, which was renamed; the current identifier is NEED-C-01"]
    );
    assert_eq!(messages(&found, "model.dangling"), [""; 0]);
    assert_eq!(messages(&found, "code.unknown-citation"), [""; 0]);

    // An obligation that names it is no plan for an artifact to come.
    let expects = "coverage:\n  refine:\n  - NEED-A-01\n";
    let planned = state(&[("NEED-C", 1, FORMERLY_A, KEEP), ("NEED-D", 1, expects, "The tool shall find things.")]);
    let found = the_checks(&planned, &[]);
    assert_eq!(
        messages(&found, "history.stale-reference"),
        ["an obligation naming NEED-A-01, which was renamed; the current identifier is NEED-C-01"]
    );
    let report = check(&Input { state: &planned, label: "the test".into(), format: &[], citations: &[], marks: None });
    assert!(report.plan.is_empty(), "{:?}", report.plan);

    // The generated edits make them follow, the link included.
    let (fixed, generated) = edits::generate(None, &head);
    let d = fixed.get(&key("DES-B")).unwrap();
    assert_eq!(d.relationships[0].target, ident("NEED-C-01"));
    assert_eq!(d.body, "It writes them, as [NEED-C-01](../NEED/C.md) asks.");
    assert_eq!(generated.len(), 2, "{generated:?}");
    let found = the_checks(&fixed, &[]);
    assert!(found.iter().all(|d| d.rule != "history.stale-reference"), "{found:?}");
}

/// Two needs that satisfy others, which no requirement may, and each refines
/// what the other one does, so that the two are a cycle.
fn breached(a: (&str, u32, &str), b: (&str, u32, &str), more: &[(&str, u32, &str, &str)]) -> State {
    let front = |former: &str, other: &str| format!("{former}relationships:\n  refine:\n  - {other}\n  satisfy:\n  - {other}\n");
    let (to_a, to_b) = (format!("{}-{:02}", a.0, a.1), format!("{}-{:02}", b.0, b.1));
    let (of_a, of_b) = (front(a.2, &to_b), front(b.2, &to_a));
    let mut all = vec![(a.0, a.1, of_a.as_str(), KEEP), (b.0, b.1, of_b.as_str(), KEEP)];
    all.extend(more);
    state(&all)
}

/// The rules of the breaches that a change brings in, and how many are gone.
fn brought(base: (&State, &[Citation]), head: (&State, &[Citation])) -> (Vec<String>, usize) {
    let (before, after) = (the_checks(base.0, base.1), the_checks(head.0, head.1));
    let (new, gone) = brought_in((base.0, &before), (head.0, &after));
    (after.iter().zip(new).filter(|(_, new)| *new).map(|(d, _)| d.rule.clone()).collect(), gone)
}

#[test]
fn a_breach_stays_the_bases_under_the_versions_and_the_names_that_a_change_gives() {
    let base = breached(("NEED-A", 1, ""), ("NEED-B", 1, ""), &[]);
    let rules: Vec<String> = the_checks(&base, &[]).into_iter().map(|d| d.rule).collect();
    let held = |rule: &str| rules.iter().filter(|r| *r == rule).count();
    assert_eq!((held("structure.roles"), held("structure.cycle")), (2, 1), "{rules:?}");
    let nothing = (Vec::<String>::new(), 0);
    let none: &[Citation] = &[];
    // One end takes its next version, another key, or both; and both ends do.
    for (a, b) in [
        (("NEED-A", 2, ""), ("NEED-B", 1, "")),
        (("NEED-C", 1, FORMERLY_A), ("NEED-B", 1, "")),
        (("NEED-C", 2, FORMERLY_A), ("NEED-B", 1, "")),
        (("NEED-C", 1, FORMERLY_A), ("NEED-B", 2, "")),
    ] {
        assert_eq!(brought((&base, none), (&breached(a, b, &[]), none)), nothing, "{a:?} {b:?}");
    }
    // One more of a kind is new, whatever the others are called.
    let more = ("NEED-D", 1, "relationships:\n  satisfy:\n  - NEED-A-02\n", KEEP);
    let head = breached(("NEED-A", 2, ""), ("NEED-B", 1, ""), &[more]);
    let (new, gone) = brought((&base, none), (&head, none));
    assert_eq!((new.iter().filter(|r| *r == "structure.roles").count(), gone), (1, 0), "{new:?}");
}

#[test]
fn a_citation_that_a_change_leaves_behind_is_new_beside_one_that_it_mends() {
    let cite = |line: u32, id: &str| Citation { file: "src/lib.rs".into(), line, kind: CiteKind::Mention, cited: ident(id), marker: None };
    let (base, head) = (state(&[("NEED-A", 2, "", KEEP)]), state(&[("NEED-A", 3, "", "The tool shall keep every thing.")]));
    // The first citation was stale already.
    let before = [cite(1, "NEED-A-01"), cite(9, "NEED-A-02")];
    let stale = |head_cites: &[Citation]| brought((&base, &before), (&head, head_cites));
    assert_eq!(stale(&before), (vec!["code.stale-citation".to_string()], 0));
    assert_eq!(stale(&[cite(1, "NEED-A-03"), cite(9, "NEED-A-02")]), (vec!["code.stale-citation".to_string()], 1));
    assert_eq!(stale(&[cite(1, "NEED-A-01"), cite(9, "NEED-A-03")]), (vec![], 0));
}

#[test]
fn marks_and_reviews_follow_a_renamed_dependent() {
    let base = with_design(("NEED-A", 1, "", KEEP), &design("NEED-A-01"));
    let altered = with_design(("NEED-A", 2, "", "The tool shall keep all things."), &design("NEED-A-02"));
    let change = ChangeSetRef { id: "c1".into(), time: "2026-12-22T10:00:00Z".into(), author: "Ann".into() };
    let marks = marks::marks_of_change(&base, &marks::alterations(&base, &altered), &change, 0);
    assert_eq!(marks.len(), 1);

    // Both artifacts take another name afterwards.
    let renamed = "relationships:\n  satisfy:\n  - NEED-C-02\nformerly:\n  - DES-B\n";
    let now = state(&[
        ("NEED-C", 2, FORMERLY_A, "The tool shall keep all things."),
        ("DES-E", 1, renamed, "It writes them, as [NEED-C-02](../NEED/C.md) asks."),
    ]);
    let (open, _) = marks::open_marks(marks.clone(), &[], &[], &now);
    let dependents: Vec<String> = open.iter().map(|m| m.dependent.to_string()).collect();
    assert_eq!(dependents, ["DES-E"]);
    let found = the_checks(&now, &[]);
    assert!(found.iter().all(|d| d.rule != "open.suspect"), "the check takes its marks as given");

    // A review clears it, whichever key it names the two by.
    for (dependent, answers) in [("DES-B-01", "NEED-A-02"), ("DES-E-01", "NEED-C-02")] {
        let review = Review {
            id: "r1".into(),
            dependent: ident(dependent),
            answers: ident(answers),
            verdict: "holds".into(),
            reviewer: "Ann".into(),
            time: "2026-12-22T11:00:00Z".into(),
            agent: None,
        };
        let (open, _) = marks::open_marks(marks.clone(), &[review], &[], &now);
        assert_eq!(open, [], "{dependent} answers {answers}");
    }
}

#[test]
fn the_former_keys_are_written_in_the_front_matter() {
    let text = "---\nversion: 1\nstatus: draft\ntitle: T\nformerly:\n  - NEED-A\n  - NEED-B\n---\n\nBody.\n";
    let a = format::parse_artifact(&key("NEED-C"), text).unwrap();
    assert_eq!(a.formerly, [key("NEED-A"), key("NEED-B")]);
    let written = format::write_artifact(&a);
    assert!(written.contains("formerly:\n  - NEED-A\n  - NEED-B\n"), "{written}");
    assert_eq!(format::parse_artifact(&key("NEED-C"), &written).unwrap(), a);
    let without = format::write_artifact(&format::parse_artifact(&key("NEED-C"), &text.replace("formerly:\n  - NEED-A\n  - NEED-B\n", "")).unwrap());
    assert!(!without.contains("formerly"), "{without}");
    let wrong = format::parse_artifact(&key("NEED-C"), &text.replace("NEED-B", "NEED-B-01")).unwrap_err();
    assert!(wrong.contains("formerly: NEED-B-01"), "{wrong}");
}

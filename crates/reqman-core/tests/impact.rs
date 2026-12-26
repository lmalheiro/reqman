//! What a change reaches: the dependents, each with a shortest chain, and the
//! code that cites them or what the change alters (FDS-IMPACT.TRAVERSE-02).

// IMP-TEST.TRAVERSE-02: satisfy TC-IMPACT.TRAVERSE-03 partial: steps 1 to 3 in the core library, for an artifact that a change would alter

use reqman_core::State;
use reqman_core::cite::{CiteKind, Citation, MarkerInfo};
use reqman_core::ident::{Ident, Key};
use reqman_core::impact::{Reached, impact};
use reqman_core::model::RelKind;
use std::collections::BTreeMap;

const PROJECT: &str = "[[type]]\nprefix = \"NEED\"\nrole = \"requirement\"\nstereotype = \"s\"\ndescription = \"d\"\n";

/// Needs that derive from A: B, C and D in a row, and X by two ways, the
/// nearer one through two others and the farther one through three. E is in
/// conflict with A, which had another key before a rename.
fn needs() -> State {
    let derives = |from: &[&str]| {
        let targets: String = from.iter().map(|id| format!("  - {id}\n")).collect();
        format!("relationships:\n  deriveReqt:\n{targets}")
    };
    let artifacts = [
        ("A", 2, "formerly:\n  - NEED-OLD\n".to_string()),
        ("B", 1, derives(&["NEED-A-02"])),
        ("C", 1, derives(&["NEED-B-01"])),
        ("D", 1, derives(&["NEED-C-01"])),
        ("E", 1, "relationships:\n  conflictsWith:\n  - NEED-A-02\n".to_string()),
        ("FAR.ONE", 1, derives(&["NEED-A-02"])),
        ("FAR.TWO", 1, derives(&["NEED-FAR.ONE-01"])),
        ("FAR.THREE", 1, derives(&["NEED-FAR.TWO-01"])),
        ("NEAR.ONE", 1, derives(&["NEED-A-02"])),
        ("NEAR.TWO", 1, derives(&["NEED-NEAR.ONE-01"])),
        ("X", 1, derives(&["NEED-FAR.THREE-01", "NEED-NEAR.TWO-01"])),
    ];
    let mut files = BTreeMap::from([("reqman.toml".to_string(), PROJECT.to_string())]);
    for (name, version, front) in artifacts {
        files.insert(
            format!("artifacts/NEED/{name}.md"),
            format!("---\nversion: {version}\nstatus: draft\ntitle: Need {name}\n{front}---\n\nThe tool shall keep things.\n"),
        );
    }
    let loaded = State::load(&files).unwrap();
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    loaded.state
}

/// The impact of altering A.
fn of_a(depth: u32, citations: &[Citation]) -> Vec<Reached> {
    impact(&needs(), &[Key::parse("NEED-A").unwrap()], depth, citations)
}

#[test]
fn dependents_are_reached_up_to_the_depth_asked_for() {
    let reached = of_a(2, &[]);
    let at = |depth: u32| reached.iter().filter(|r| r.depth == depth).map(|r| r.id.as_str()).collect::<Vec<_>>();
    assert_eq!(at(0), ["NEED-A-02"]);
    assert_eq!(at(1), ["NEED-B-01", "NEED-E-01", "NEED-FAR.ONE-01", "NEED-NEAR.ONE-01"]);
    assert_eq!(at(2), ["NEED-C-01", "NEED-FAR.TWO-01", "NEED-NEAR.TWO-01"]);
    assert_eq!(reached.len(), 8);
}

#[test]
fn each_dependent_has_a_shortest_chain_and_always_the_same() {
    let whole = of_a(0, &[]);
    let x = whole.iter().find(|r| r.id == "NEED-X-01").unwrap();
    let (depth, chain) = (x.depth, x.chain.join(" "));
    assert_eq!(
        (depth, chain.as_str()),
        (3, "NEED-X-01 derives from NEED-NEAR.TWO-01 derives from NEED-NEAR.ONE-01 derives from NEED-A-02")
    );
    for _ in 0..10 {
        assert_eq!(of_a(0, &[]), whole);
    }
}

#[test]
fn the_code_that_cites_the_altered_artifact_or_a_dependent_is_listed() {
    let cite = |line: u32, kind: CiteKind, cited: &str, marker: Option<MarkerInfo>| Citation {
        file: "src/lib.rs".into(),
        line,
        kind,
        cited: Ident::parse(cited).unwrap(),
        marker,
    };
    let marker = MarkerInfo { id: Ident::parse("IMPL-C-01").unwrap(), rel: RelKind::Satisfy, note: None };
    let code = [
        cite(1, CiteKind::Mention, "NEED-A-01", None),
        cite(2, CiteKind::Mention, "NEED-OLD-01", None),
        cite(3, CiteKind::TestName, "NEED-B-01", None),
        cite(4, CiteKind::Marker, "NEED-C-01", Some(marker)),
        cite(5, CiteKind::Mention, "NEED-D-01", None),
        cite(6, CiteKind::Mention, "NEED-Z-01", None),
    ];
    let reached = of_a(2, &code);
    let cited: Vec<_> = reached.iter().filter(|r| !r.citations.is_empty()).map(|r| (r.id.as_str(), &r.citations[..])).collect();
    // A at its earlier version and by its earlier key; D is farther away.
    assert_eq!(cited, [("NEED-A-02", &code[..2]), ("NEED-B-01", &code[2..3]), ("NEED-C-01", &code[3..4])]);
}

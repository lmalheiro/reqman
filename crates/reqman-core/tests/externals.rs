//! The file of external links: read as the predecessor writes it, checked,
//! counted toward the obligations, and rewritten byte for byte
//! (FDS-INTEROP.EXTERNALS-01).

// IMP-TEST.EXTERNALSCORE-01: satisfy TC-INTEROP.EXTERNALS-01 partial: steps 1 and 2, and the rewrite of step 4, in the core library; the editor's part is in the tests of reqman-editor

use reqman_core::State;
use reqman_core::check::{Diagnostic, Input, Place, check};
use reqman_core::format::{self, End};
use reqman_core::ident::{Ident, Key};
use std::collections::BTreeMap;

const PROJECT: &str = "[[type]]\nprefix = \"NEED\"\nrole = \"requirement\"\nstereotype = \"s\"\ndescription = \"d\"\n\n\
[[type]]\nprefix = \"DES\"\nrole = \"design\"\nstereotype = \"s\"\ndescription = \"d\"\n\n\
[[type]]\nprefix = \"CODE\"\nrole = \"implementation\"\nstereotype = \"s\"\ndescription = \"d\"\nterminal = true\n";

const HEADER: &str = "Source_ID,Target_ID,Rel_Type,URL,Display\n";

/// A need, and a design at version 2 that satisfies it and asks for code,
/// with the file of external links `rows` under the predecessor's header.
fn state(rows: &str) -> State {
    let files = BTreeMap::from([
        ("reqman.toml".to_string(), PROJECT.to_string()),
        (
            "artifacts/NEED/KEEP.md".to_string(),
            "---\nversion: 1\nstatus: draft\ntitle: Keep things\nterminal: kept\n---\n\nThe tool shall keep things.\n"
                .to_string(),
        ),
        (
            "artifacts/DES/STORE.md".to_string(),
            "---\nversion: 2\nstatus: draft\ntitle: A store\nrelationships:\n  satisfy:\n  - NEED-KEEP-01\n\
coverage:\n  satisfy:\n  - CODE\n---\n\nThe things go into a store.\n"
                .to_string(),
        ),
        (format::EXTERNALS_FILE.to_string(), format!("{HEADER}{rows}")),
    ]);
    let loaded = State::load(&files).unwrap();
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    loaded.state
}

fn the_checks(st: &State) -> Vec<Diagnostic> {
    let input = Input { state: st, label: "the test".to_string(), format: &[], citations: &[], marks: None };
    check(&input).diagnostics
}

/// The diagnostics of a rule, each with the line of the file where it lies.
fn on_rows(ds: &[Diagnostic], rule: &str) -> Vec<(Option<u32>, String)> {
    let mut out: Vec<_> = ds
        .iter()
        .filter(|d| d.rule == rule)
        .filter_map(|d| match &d.place {
            Place::SpecFile { file, line } if file == format::EXTERNALS_FILE => Some((*line, d.message.clone())),
            _ => None,
        })
        .collect();
    out.sort();
    out
}

fn unmet(ds: &[Diagnostic]) -> Vec<String> {
    ds.iter().filter(|d| d.rule == "coverage.unmet").map(|d| d.message.clone()).collect()
}

const STANDARD: &str = "NEED-KEEP-01,RFC9111,trace,https://www.rfc-editor.org/rfc/rfc9111.html,RFC 9111 (HTTP Caching)\n";

#[test]
fn a_row_meets_an_obligation_and_is_listed_beside_both_artifacts() {
    let st = state(&format!("{STANDARD}CODE-STORE-01,DES-STORE-02,satisfy,https://example.org/store.c#L3,store.c:3\n"));
    let ds = the_checks(&st);
    assert_eq!(unmet(&ds), Vec::<String>::new());
    assert!(on_rows(&ds, "format.schema").is_empty(), "{ds:?}");

    let need = st.externals_of(&Key::parse("NEED-KEEP").unwrap());
    assert_eq!(need.len(), 1);
    let (row, into) = need[0];
    assert!(!into);
    assert_eq!((row.line, row.other_end(into)), (2, "RFC 9111 (HTTP Caching)"));
    let design = st.externals_of(&Key::parse("DES-STORE").unwrap());
    assert_eq!(design.iter().map(|(r, into)| (r.line, *into, r.other_end(*into))).collect::<Vec<_>>(), [(3, true, "store.c:3")]);

    // What a command shows of an artifact lists its rows.
    let shown = reqman_core::render::artifact_markdown(&st, st.get(&Key::parse("NEED-KEEP").unwrap()).unwrap(), &[], &[]);
    assert!(
        shown.contains("**Outside the repository:** traces to [RFC 9111 (HTTP Caching)](https://www.rfc-editor.org/rfc/rfc9111.html)\n"),
        "{shown}"
    );

    // The copy writes the file back as it was.
    assert_eq!(st.files()[format::EXTERNALS_FILE], format!("{HEADER}{STANDARD}CODE-STORE-01,DES-STORE-02,satisfy,https://example.org/store.c#L3,store.c:3\n"));
}

#[test]
fn a_row_to_an_earlier_version_or_to_no_artifact_is_reported_and_meets_nothing() {
    let earlier = state("CODE-STORE-01,DES-STORE-01,satisfy,,store.c:3\n");
    let ds = the_checks(&earlier);
    assert_eq!(
        on_rows(&ds, "history.stale-reference"),
        [(Some(2), "an external link names DES-STORE-01, an earlier version; the current one is DES-STORE-02".to_string())]
    );
    assert_eq!(unmet(&ds), ["no CODE satisfies it"]);

    let missing = state("CODE-STORE-01,DES-SHOP-01,satisfy,,store.c:3\n");
    let ds = the_checks(&missing);
    assert_eq!(
        on_rows(&ds, "model.dangling"),
        [(Some(2), "an external link names DES-SHOP-01: the specification holds no artifact DES-SHOP".to_string())]
    );
    assert_eq!(unmet(&ds), ["no CODE satisfies it"]);

    // An artifact at the source counts only at its current version.
    let st = state("DES-STORE-01,NEED-KEEP-01,satisfy,,\n");
    assert_eq!(on_rows(&the_checks(&st), "history.stale-reference").len(), 1);
}

#[test]
fn a_row_of_an_unknown_kind_or_without_an_artifact_breaks_the_format_at_its_line() {
    let st = state(&format!(
        "{STANDARD}\nCODE-STORE-01,DES-STORE-02,implements,,\nRFC9110,RFC9111,trace,,\nASK-KEEP-01,RFC9111,trace,,\n"
    ));
    assert_eq!(st.externals.as_ref().unwrap().rows.len(), 4, "a blank line is no row");
    let ds = the_checks(&st);
    assert_eq!(
        on_rows(&ds, "format.schema"),
        [
            (Some(4), "the external link `CODE-STORE-01` implements `DES-STORE-02`: the model has no such kind of relationship".to_string()),
            (Some(5), "the external link `RFC9110` trace `RFC9111` names no artifact at either end".to_string()),
            (
                Some(6),
                "the external link `ASK-KEEP-01` trace `RFC9111` names no artifact at either end: the project declares no type ASK"
                    .to_string()
            ),
        ]
    );
    assert_eq!(unmet(&ds), ["no CODE satisfies it"]);
}

#[test]
fn the_reader_takes_the_columns_by_their_names_and_quoted_fields_as_python_does() {
    let text = "\u{feff}Display,Rel_Type,Target_ID,Source_ID\r\n\
\"RFC 9111, \"\"HTTP\"\"\r\nCaching\",trace,RFC9111,NEED-KEEP-01\r\n\
\r\n\
store.c,satisfy,DES-STORE-02,CODE-STORE-01";
    let read = format::parse_externals(text);
    assert_eq!(read.broken, []);
    let rows: Vec<_> = read.rows.iter().map(|r| (r.line, r.source.as_str(), r.target.as_str(), r.kind.as_str(), r.address.as_str(), r.words.as_str())).collect();
    assert_eq!(
        rows,
        [
            (2, "NEED-KEEP-01", "RFC9111", "trace", "", "RFC 9111, \"HTTP\"\r\nCaching"),
            (5, "CODE-STORE-01", "DES-STORE-02", "satisfy", "", "store.c"),
        ]
    );

    let lacking = format::parse_externals("Source,Target_ID,Kind\nNEED-KEEP-01,RFC9111,trace\n");
    assert_eq!(lacking.broken, [(1, "the first row names no columns Source_ID, Rel_Type".to_string())]);
    assert!(lacking.rows.is_empty());

    let open = format::parse_externals(&format!("{HEADER}{STANDARD}NEED-KEEP-01,RFC9111,trace,,\"RFC 9111\n"));
    assert_eq!(open.broken, [(3, "a quoted field does not close".to_string())]);
    assert_eq!(open.rows.len(), 1);
}

#[test]
fn a_rewrite_changes_the_identifiers_of_the_ends_alone_and_keeps_every_other_byte() {
    let text = "Target_ID,Source_ID,Rel_Type,Display\r\n\
\"DES-STORE-02\", CODE-STORE-01 ,satisfy,DES-STORE-02 in store.c\r\n\
RFC9111,DES-STORE-02,trace,\"DES-STORE-02, \"\"the store\"\"\"\r\n";
    // The design took a new key: rows from it follow it whole, and rows into
    // it keep the version that they name.
    let successor = |end: End, id: &Ident| {
        (id.key.to_string() == "DES-STORE").then(|| match end {
            End::Source => Ident::parse("DES-SHOP-03").unwrap(),
            End::Target => Ident::parse(&format!("DES-SHOP-{:02}", id.version)).unwrap(),
        })
    };
    let (out, n) = format::follow_externals(text, &successor);
    assert_eq!(n, 2);
    assert_eq!(
        out,
        "Target_ID,Source_ID,Rel_Type,Display\r\n\
\"DES-SHOP-02\", CODE-STORE-01 ,satisfy,DES-STORE-02 in store.c\r\n\
RFC9111,DES-SHOP-03,trace,\"DES-STORE-02, \"\"the store\"\"\"\r\n"
    );
    assert_eq!(format::follow_externals(text, &|_, _| None), (text.to_string(), 0));
}

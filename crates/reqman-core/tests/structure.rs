//! The rules of the relationships: the roles that each kind joins, cycles and
//! copies.

// IMP-TEST.STRUCTURE-01: satisfy TC-CHECK.STRUCTURE-02 partial: in the core library, with the artifacts of a cycle but not the kinds of its relationships; the API is left for later
// IMP-TEST.INVOLVEDCORE-01: satisfy TC-CHECK.INVOLVED-01 partial: step 1 for the roles, a cycle and a copy

use reqman_core::State;
use reqman_core::check::{Diagnostic, Input, check};
use reqman_core::model::{RelKind, Role};
use std::collections::BTreeMap;

/// The type of each role: its prefix.
const TYPES: [(Role, &str, &str); 6] = [
    (Role::Requirement, "requirement", "NEED"),
    (Role::UseCase, "use-case", "USE"),
    (Role::Decision, "decision", "PICK"),
    (Role::Design, "design", "DES"),
    (Role::TestCase, "test-case", "CHK"),
    (Role::Implementation, "implementation", "IMPL"),
];

fn prefix(role: Role) -> &'static str {
    TYPES.iter().find(|t| t.0 == role).unwrap().2
}

/// The breaches of a rule in a specification: what the project file sets, and
/// each artifact with its relationship and its body.
fn breaches(rule: &str, settings: &str, artifacts: &[(&str, &str, &str)]) -> Vec<Diagnostic> {
    let types = TYPES.map(|(_, role, prefix)| {
        format!("[[type]]\nprefix = \"{prefix}\"\nrole = \"{role}\"\nstereotype = \"s\"\ndescription = \"d\"\n")
    });
    let mut files = BTreeMap::from([("reqman.toml".to_string(), format!("{}\n{settings}", types.join("\n")))]);
    for (key, relationship, body) in artifacts {
        let relationship = match relationship.split_once(' ') {
            Some((kind, target)) => format!("relationships:\n  {kind}:\n  - {target}\n"),
            None => String::new(),
        };
        files.insert(
            format!("artifacts/{}.md", key.replacen('-', "/", 1)),
            format!("---\nversion: 1\nstatus: draft\ntitle: T\n{relationship}---\n\n{body}\n"),
        );
    }
    let loaded = State::load(&files).unwrap();
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    let input =
        Input { state: &loaded.state, label: "the test".to_string(), format: &[], citations: &[], marks: None };
    check(&input).diagnostics.into_iter().filter(|d| d.rule == rule).collect()
}

#[test]
fn each_kind_joins_the_roles_of_the_table_of_relationship_kinds() {
    // A row for each role of the source, and in it a mark for each role of
    // the target, both in the order of the types above.
    let table = [
        (RelKind::DeriveReqt, ["x.x...", "......", "......", "......", "......", "......"]),
        (RelKind::Refine, ["x.....", "x.....", "x.x...", "x.xx..", "x.....", "x....."]),
        (RelKind::Satisfy, ["......", "......", "x.....", "x.x...", "......", "x.xxx."]),
        (RelKind::Verify, ["......", "......", "......", "......", "xxxxxx", "......"]),
        (RelKind::Trace, ["xxxxxx"; 6]),
        (RelKind::Copies, ["xxxxxx"; 6]),
        (RelKind::ConflictsWith, ["xxxxxx"; 6]),
    ];
    for (kind, rows) in table {
        for ((source, ..), row) in TYPES.iter().zip(rows) {
            for ((target, ..), mark) in TYPES.iter().zip(row.chars()) {
                let from = format!("{}-A", prefix(*source));
                let to = format!("{}-B", prefix(*target));
                let found = breaches(
                    "structure.roles",
                    "",
                    &[(from.as_str(), &format!("{kind} {to}-01"), "A."), (to.as_str(), "", "B.")],
                );
                assert_eq!(found.is_empty(), mark == 'x', "{kind} from {source:?} to {target:?}: {found:?}");
            }
        }
    }
}

#[test]
fn a_project_sets_the_roles_that_a_kind_joins() {
    let found = |settings: &str, source: &str, relationship: &str| -> Vec<String> {
        let target = relationship.rsplit_once(' ').unwrap().1.trim_end_matches("-01");
        let found = breaches("structure.roles", settings, &[(source, relationship, "A."), (target, "", "B.")]);
        found.into_iter().map(|d| d.message).collect()
    };
    // What the defaults refuse, the project may allow.
    let satisfies = ("NEED-A", "satisfy NEED-B-01");
    assert_eq!(
        found("", satisfies.0, satisfies.1),
        ["satisfies NEED-B-01, a requirement: a requirement can derive from, refine or trace to one, not satisfy it"]
    );
    let allowed = "[rules.roles.satisfy]\nrequirement = [\"requirement\"]\n";
    assert_eq!(found(allowed, satisfies.0, satisfies.1), [""; 0]);
    // What they allow, it may refuse, and the lines it leaves out stand.
    let refines = "[rules.roles.refine]\ndesign = [\"requirement\"]\n";
    assert_eq!(found("", "DES-A", "refine PICK-B-01"), [""; 0]);
    assert_eq!(
        found(refines, "DES-A", "refine PICK-B-01"),
        ["refines PICK-B-01, a decision: a design can satisfy or trace to one, not refine it"]
    );
    assert_eq!(found(refines, "DES-A", "refine NEED-B-01"), [""; 0]);
    assert_eq!(found(refines, "PICK-A", "refine PICK-B-01"), [""; 0]);
    assert_eq!(found(refines, "DES-A", "satisfy PICK-B-01"), [""; 0]);
}

#[test]
fn a_cycle_is_told_in_its_order() {
    let chain = [("NEED-A", "deriveReqt NEED-C-01"), ("NEED-B", "refine NEED-A-01"), ("NEED-C", "deriveReqt NEED-B-01")];
    let artifacts = chain.map(|(key, relationship)| (key, relationship, "Text."));
    let found = breaches("structure.cycle", "", &artifacts);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].related, ["NEED-A-01", "NEED-C-01", "NEED-B-01"]);
    assert_eq!(breaches("structure.cycle", "", &artifacts[..2]).len(), 0);
}

#[test]
fn a_copy_that_differs_from_its_master_is_told_with_the_difference() {
    let copy = |body: &str| {
        breaches("structure.copy-differs", "", &[("NEED-A", "", "Keep each thing."), ("NEED-B", "copies NEED-A-01", body)])
    };
    assert_eq!(copy("Keep each thing.").len(), 0);
    let found = copy("Keep every thing.");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].message, "the copy differs from its master NEED-A-01");
    assert_eq!(found[0].related, ["- each", "+ every"]);
}

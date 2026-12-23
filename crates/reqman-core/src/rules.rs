//! The registry of rules (SDS-CHECK.REGISTRY-02, ADR-CHECK.RULES-01): each
//! rule with its identifier, its kind, its default state, and a description
//! with an example of a breach and of its fix, which agents receive as the
//! project's authoring rules (FRE-AGENT.RULEDOC-01, FRE-AGENT.RULEBLOCK-01).

// IMP-CORE.RULES-01: satisfy SDS-CHECK.REGISTRY-02 the registry: identifier, kind, default state and description of each rule, resolved against the project file

use crate::model::Project;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuleKind {
    Format,
    Model,
    Coverage,
    Relationship,
    Writing,
    History,
    Code,
    Records,
    Open,
}

/// The section of a check's report in which a rule's diagnostics stand
/// (ADR-CHECK.REPORT-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReportSection {
    Unmet,
    Unaccounted,
    Orphans,
    Open,
    Breaches,
}

#[derive(Clone, Debug, Serialize)]
pub struct RuleInfo {
    pub id: &'static str,
    pub kind: RuleKind,
    pub section: ReportSection,
    pub on: bool,
    pub blocking: bool,
    /// The requirement that the rule carries out.
    pub source: &'static str,
    pub summary: &'static str,
    pub explanation: &'static str,
    pub breach: &'static str,
    pub fix: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn rule(
    id: &'static str,
    kind: RuleKind,
    section: ReportSection,
    blocking: bool,
    source: &'static str,
    summary: &'static str,
    explanation: &'static str,
    breach: &'static str,
    fix: &'static str,
) -> RuleInfo {
    RuleInfo {
        id,
        kind,
        section,
        on: true,
        blocking,
        source,
        summary,
        explanation,
        breach,
        fix,
    }
}

use ReportSection as S;
use RuleKind as K;

/// The default rules of this release.
pub static RULES: &[RuleInfo] = &[
    rule("format.schema", K::Format, S::Breaches, true, "SDS-INTEROP.LAYOUT-03",
        "Files follow the format",
        "Every file of the specification follows the format of its kind: it holds only the keys that the format knows, with values of their type.",
        "status: done",
        "status: draft"),
    rule("model.undeclared-prefix", K::Model, S::Breaches, false, "FRE-MODEL.UNDECLARED-01",
        "Prefixes name declared types",
        "An artifact's prefix names a type that the project declares; otherwise reqman cannot tell the artifact's role.",
        "XYZ-A-01, where the project declares no type XYZ",
        "Declare the type XYZ, or move the artifact to a declared type."),
    rule("model.dangling", K::Model, S::Breaches, true, "FRE-MODEL.DANGLING-02",
        "References to existing artifacts",
        "A relationship, a reference in a title, a body or a narrative section, or a row of the file of external links, targets an artifact that exists, at a version that exists. An artifact not yet written is named by a coverage obligation instead.",
        "deriveReqt: [X-NEW-01] before X-NEW-01 is written",
        "Write X-NEW-01 first, or declare an obligation that names it."),
    rule("model.meetable", K::Model, S::Breaches, true, "FRE-MODEL.MEETABLE-02",
        "Obligations that can be met",
        "A coverage obligation names a relationship kind of the model, and an artifact type that the project declares; otherwise no relationship could ever meet it.",
        "coverage: implements: [IMP]",
        "coverage: satisfy: [IMP]"),
    rule("model.former-key", K::Model, S::Breaches, true, "FRE-MODEL.FORMERKEY-02",
        "Renamed artifacts keep their former keys",
        "A change that gives an artifact another type or SUBID keeps its earlier key with it, as a former key: on that key rest the artifact's history, the marks of the artifacts that rely on it, and the citations of it.",
        "artifacts/FRE/A.md renamed to artifacts/FRE/B.md, which keeps no former key",
        "formerly: [FRE-A] in artifacts/FRE/B.md; in LaTeX, the line `% formerly FRE-A` right under the header of FRE-B."),
    rule("model.former-taken", K::Model, S::Breaches, true, "FRE-MODEL.FORMERTAKEN-01",
        "Former keys stay their artifact's",
        "No artifact takes a key that another keeps as a former key, and no two keep the same one: a citation or a review that names the key would name two artifacts.",
        "FRE-A, while FRE-B keeps FRE-A as a former key",
        "Give FRE-A another key."),
    rule("history.version", K::History, S::Breaches, true, "FRE-INTEROP.EXTVERSION-02",
        "Altered artifacts take their next version",
        "A change that alters an artifact's title or body gives it its next version, once per change; a change that leaves them as they were keeps the version. A rename, and the update of a reference that follows a new version or a rename, alter nothing.",
        "The body of X-A-02 altered, its version still 2",
        "Run `reqman fix`, which gives X-A its version 3 and updates the references to it."),
    rule("history.stale-reference", K::History, S::Breaches, true, "FRE-INTEROP.EXTVERSION-02",
        "References follow new versions",
        "A relationship, an obligation, a reference or a row of the file of external links names its target by its current key and version (HLR-IMPACT.REFERENCES-01, FRE-EDIT.RENAMEREFS-01).",
        "deriveReqt: [X-A-01] while X-A is at version 2",
        "deriveReqt: [X-A-02], which `reqman fix` writes."),
    rule("coverage.unmet", K::Coverage, S::Unmet, false, "FRE-CHECK.UNMET-01",
        "Coverage obligations met",
        "Each coverage obligation of an artifact that is not deprecated is met by a relationship of its kind from a source that is not deprecated (FRE-MODEL.MET-01).",
        "coverage: verify: [TC] and no test case verifies the artifact",
        "Write the test case, with verify: [the artifact]."),
    rule("coverage.unaccounted", K::Coverage, S::Unaccounted, false, "FRE-CHECK.ACCOUNT-01",
        "Artifacts account for their coverage",
        "An artifact of a type that is not terminal declares a coverage obligation or a terminal marker.",
        "An HLR with neither `coverage` nor `terminal`",
        "coverage: refine: [UC]"),
    rule("structure.orphan", K::Relationship, S::Orphans, false, "FRE-CHECK.ORPHAN-01",
        "No artifact without a tie",
        "An artifact is the source or the target of a relationship, or declares a coverage obligation or a terminal marker.",
        "An artifact with no relationship, no obligation and no terminal marker",
        "Relate it to the artifact it serves, or declare what it expects."),
    rule("structure.roles", K::Relationship, S::Breaches, true, "FRE-CHECK.ROLES-01",
        "Relationships join roles that the project allows",
        "Each relationship joins roles that the project allows for its kind. By default, a satisfy relationship runs from a decision or a design to a requirement, from a design to a decision, or from an implementation to any of these or to a test case. A refine relationship runs to a requirement or, within the solution, from the detailed decision or design to the broader one. The project file sets others in its tables rules.roles.",
        "An HLR that satisfies an ADR",
        "The ADR satisfies the HLR."),
    rule("structure.cycle", K::Relationship, S::Breaches, true, "FRE-CHECK.CYCLE-01",
        "No cycle of derivation",
        "The deriveReqt and refine relationships form no cycle.",
        "FRE-A derives from FRE-B, which derives from FRE-A",
        "Remove the relationship that points down the chain."),
    rule("structure.copy-differs", K::Relationship, S::Breaches, true, "FRE-CHECK.COPYDIFF-01",
        "Copies repeat their master",
        "A copy's title and body equal its master's.",
        "A copy whose body was altered alone",
        "Alter the master, or remove the copies relationship."),
    rule("writing.shall", K::Writing, S::Breaches, false, "FRE-CHECK.MECHANICAL-01",
        "One binding word",
        "The statement of a requirement holds the binding word `shall` exactly once (INCOSE L1, L2).",
        "reqman shall check the file and shall report each breach.",
        "reqman shall report each breach of the file's format."),
    rule("writing.vague", K::Writing, S::Breaches, false, "FRE-CHECK.MECHANICAL-01",
        "No vague terms",
        "The statement of a requirement holds no term of the project's list of vague terms (INCOSE L4).",
        "reqman shall display the graph in an intuitive way.",
        "reqman shall display the graph within F milliseconds of a change."),
    rule("writing.escape", K::Writing, S::Breaches, false, "FRE-CHECK.MECHANICAL-01",
        "No escape clauses",
        "The statement of a requirement holds no clause of the project's list of escape clauses (INCOSE L6).",
        "reqman shall keep the lines where possible.",
        "reqman shall keep the lines of each artifact that a change set leaves unchanged."),
    rule("writing.ears", K::Writing, S::Breaches, false, "FRE-CHECK.MECHANICAL-01",
        "EARS patterns",
        "The statement of a requirement follows one of the EARS patterns of the Conventions: WHEN, WHILE and WHERE end their clause with a comma before the response, and IF has its THEN.",
        "IF the check fails reqman shall report it.",
        "IF the check fails, THEN reqman shall report it."),
    rule("writing.title-length", K::Writing, S::Breaches, false, "FRE-CHECK.MECHANICAL-01",
        "Titles fit their card",
        "An artifact's title is no longer than the project's limit, so that diagrams draw it on one line.",
        "A title of fifty characters",
        "A title of thirty."),
    rule("code.unknown-citation", K::Code, S::Breaches, false, "HLR-CODE.CITATIONS-01",
        "Citations name artifacts",
        "An identifier of a declared type, cited in the governed system's files, names an artifact of the specification.",
        "// see X-TYPO-01",
        "// see X-TYPE-01"),
    rule("code.stale-citation", K::Code, S::Breaches, true, "FRE-CODE.CITEFIX-02",
        "Citations name current versions",
        "A citation names the current version of its artifact, by its current key; the code that cites an earlier version was written against what the specification no longer states.",
        "// IMP-A-01: satisfy X-B-01, while X-B is at version 2",
        "Check the code against X-B-02, then cite X-B-02."),
    rule("code.deprecated-citation", K::Code, S::Breaches, true, "FRE-CODE.CITEDEPRECATED-01",
        "No citation of a deprecated artifact",
        "The code cites no deprecated artifact: it would implement or verify what the specification no longer asks for.",
        "// IMP-A-01: satisfy X-OLD-03, which is deprecated",
        "Cite the artifact that replaces X-OLD, or remove the code."),
    rule("code.duplicate-marker", K::Code, S::Breaches, true, "FRE-CODE.MARKERS-01",
        "One place per implementation marker",
        "An implementation marker's identifier is written at one place of the code.",
        "IMP-A-01 written in two files",
        "Give the second marker an identifier of its own."),
    rule("records.only-added", K::Records, S::Breaches, true, "SDS-INTEROP.LAYOUT-03",
        "Records are only added",
        "A change adds records and alters or removes none: a later state is a further record that follows the first.",
        "records/review/01J.yaml edited",
        "Add a record that follows it."),
    rule("conflict.human", K::Records, S::Breaches, true, "FRE-CONFLICT.HUMAN-01",
        "Only humans settle conflicts",
        "A change that an agent co-authored adds no record that confirms, dismisses or resolves a conflict.",
        "A resolution added in a commit co-authored by an agent",
        "A human user writes the resolution in a commit of their own."),
    rule("open.suspect", K::Open, S::Open, false, "FRE-CHECK.OPEN-01",
        "Suspect artifacts",
        "An artifact is suspect while it holds a mark of an alteration of what it depends on that no review has cleared (FRE-IMPACT.MARK-02).",
        "X-A-02 suspect since X-B-03",
        "Review X-A against X-B-03: `reqman review X-A-02 --answers X-B-03`."),
];

/// A rule's registry entry.
pub fn info(id: &str) -> Option<&'static RuleInfo> {
    RULES.iter().find(|r| r.id == id)
}

/// Whether a rule is on, and whether it blocks a change, for a project: the
/// registry's default, then the project file's override (FRE-CHECK.ADOPT-01).
pub fn effective(project: &Project, id: &str) -> (bool, bool) {
    let (mut on, mut blocking) = match info(id) {
        Some(r) => (r.on, r.blocking),
        None => (true, false),
    };
    if let Some(o) = project.rules.overrides.get(id) {
        if let Some(v) = o.on {
            on = v;
        }
        if let Some(v) = o.blocking {
            blocking = v;
        }
    }
    (on, blocking)
}

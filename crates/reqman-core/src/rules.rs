//! The registry of rules (SDS-CHECK.REGISTRY-02, ADR-CHECK.RULES-01): each
//! rule with its identifier, its kind, its default state, and a description
//! with an example of a breach and of its fix, which agents receive as the
//! project's authoring rules (FRE-AGENT.RULEDOC-01, FRE-AGENT.RULEBLOCK-01).

// IMP-CORE.RULES-01: satisfy SDS-CHECK.REGISTRY-02 the registry: identifier, kind, default state, release and description of each rule, resolved against the project file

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
    /// The release of reqman that added it.
    pub added: &'static str,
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
        added: "0.1.0",
        source,
        summary,
        explanation,
        breach,
        fix,
    }
}

/// A rule that a release after the first added.
const fn since(release: &'static str, mut rule: RuleInfo) -> RuleInfo {
    rule.added = release;
    rule
}

use ReportSection as S;
use RuleKind as K;

/// The default rules of this release.
pub static RULES: &[RuleInfo] = &[
    rule("format.schema", K::Format, S::Breaches, true, "SDS-INTEROP.LAYOUT-03",
        "Files follow the format",
        "Every file of the specification follows the format of its kind: it holds only the keys that the format knows, with values of their type.",
        "A row of the file of external links whose kind is `implements`",
        "`satisfy`, which is a relationship kind of the model."),
    since("0.4.0", rule("format.latex", K::Format, S::Breaches, false, "FRE-EDIT.BROKEN-01",
        "LaTeX can set the texts",
        "A text in LaTeX holds nothing at which LaTeX stops, as far as reqman knows without running it: a brace or an environment that does not close, a sign that means something else to LaTeX, or a character that it lacks.",
        "`The file a_b shall hold at most 5 ≤ n entries.`",
        "`The file a\\_b shall hold at most $5 \\leq n$ entries.`")),
    rule("model.undeclared-prefix", K::Model, S::Breaches, false, "FRE-MODEL.UNDECLARED-01",
        "Prefixes name declared types",
        "An artifact's prefix names a type that the project declares; otherwise reqman cannot tell the artifact's role.",
        "XYZ-A-01, where the project declares no type XYZ",
        "Declare the type XYZ, or move the artifact to a declared type."),
    rule("model.dangling", K::Model, S::Breaches, true, "FRE-MODEL.DANGLING-02",
        "References to existing artifacts",
        "A relationship, a reference in a title, a body or a narrative section, or a row of the file of external links, targets an artifact that exists, at a version that exists. An artifact not yet written is named by a coverage obligation instead.",
        "`\\deriveReqt{X-NEW-01}` before X-NEW-01 is written",
        "Write X-NEW-01 first, or declare an obligation that names it: `\\reqexpect{refine}{X-NEW-01}{why}`."),
    rule("model.meetable", K::Model, S::Breaches, true, "FRE-MODEL.MEETABLE-02",
        "Obligations that can be met",
        "A coverage obligation names a relationship kind of the model, and an artifact type that the project declares; otherwise no relationship could ever meet it.",
        "`\\reqcover{implements}{IMP}`",
        "`\\reqcover{satisfy}{IMP}`"),
    rule("model.former-key", K::Model, S::Breaches, true, "FRE-MODEL.FORMERKEY-02",
        "Renamed artifacts keep their former keys",
        "A change that gives an artifact another type or SUBID keeps its earlier key with it, as a former key: on that key rest the artifact's history, the marks of the artifacts that rely on it, and the citations of it.",
        "X-A renamed to X-B, which keeps no former key",
        "The line `% formerly X-A` right under the header of X-B."),
    rule("model.former-taken", K::Model, S::Breaches, true, "FRE-MODEL.FORMERTAKEN-01",
        "Former keys stay their artifact's",
        "No artifact takes a key that another keeps as a former key, and no two keep the same one: a citation or a review that names the key would name two artifacts.",
        "X-A, while X-B keeps X-A as a former key",
        "Give X-A another key."),
    rule("history.version", K::History, S::Breaches, true, "FRE-INTEROP.EXTVERSION-02",
        "Altered artifacts take their next version",
        "A change that alters an artifact's title or body gives it its next version, once per change; a change that leaves them as they were keeps the version. A rename, and the update of a reference that follows a new version or a rename, alter nothing.",
        "The body of X-A-02 altered, its version still 2",
        "Run `reqman fix`, which gives X-A its version 3 and updates the references to it."),
    rule("history.stale-reference", K::History, S::Breaches, true, "FRE-INTEROP.EXTVERSION-02",
        "References follow new versions",
        "A relationship, an obligation, a reference or a row of the file of external links names its target by its current key and version.",
        "`\\deriveReqt{X-A-01}` while X-A is at version 2",
        "`\\deriveReqt{X-A-02}`, which `reqman fix` writes."),
    rule("coverage.unmet", K::Coverage, S::Unmet, false, "FRE-CHECK.UNMET-01",
        "Coverage obligations met",
        "Each coverage obligation of an artifact that is not deprecated is met by a relationship of its kind from a source that is not deprecated.",
        "`\\reqcover{verify}{TC}`, and no test case verifies the artifact",
        "Write the test case, with `\\verify{X-A-01}` for the artifact X-A-01."),
    rule("coverage.unaccounted", K::Coverage, S::Unaccounted, false, "FRE-CHECK.ACCOUNT-01",
        "Artifacts account for their coverage",
        "An artifact of a type that is not terminal declares a coverage obligation or a terminal marker.",
        "A requirement without `\\reqcover`, `\\reqexpect` and `\\reqterminal`",
        "`\\reqcover{refine}{UC}`, or `\\reqterminal[why nothing answers to it]`"),
    rule("structure.orphan", K::Relationship, S::Orphans, false, "FRE-CHECK.ORPHAN-01",
        "No artifact without a tie",
        "An artifact is the source or the target of a relationship, or declares a coverage obligation or a terminal marker.",
        "An artifact with no relationship, no obligation and no terminal marker",
        "Relate it to the artifact it serves, or declare what it expects."),
    rule("structure.roles", K::Relationship, S::Breaches, true, "FRE-CHECK.ROLES-01",
        "Relationships join roles that the project allows",
        "Each relationship joins roles that the project allows for its kind. By default, a satisfy relationship runs from a decision or a design to a requirement, from a design to a decision, or from an implementation to any of these or to a test case. A refine relationship runs to a requirement or, within the solution, from the detailed decision or design to the broader one. The project file sets others in its tables rules.roles.",
        "A requirement that satisfies a decision",
        "The decision satisfies the requirement."),
    rule("structure.cycle", K::Relationship, S::Breaches, true, "FRE-CHECK.CYCLE-01",
        "No cycle of derivation",
        "The deriveReqt and refine relationships form no cycle.",
        "X-A derives from X-B, which derives from X-A",
        "Remove the relationship that points down the chain."),
    rule("structure.copy-differs", K::Relationship, S::Breaches, true, "FRE-CHECK.COPYDIFF-01",
        "Copies repeat their master",
        "A copy's title and body equal its master's.",
        "A copy whose body was altered alone",
        "Alter the master, or remove the copies relationship."),
    rule("writing.shall", K::Writing, S::Breaches, false, "FRE-CHECK.MECHANICAL-01",
        "One binding word",
        "The statement of a requirement holds the binding word `shall` exactly once.",
        "The archive shall check the file and shall report each error.",
        "The archive shall report each error in the file."),
    rule("writing.vague", K::Writing, S::Breaches, false, "FRE-CHECK.MECHANICAL-01",
        "No vague terms",
        "The statement of a requirement holds no term of the project's list of vague terms.",
        "The program shall display the graph in an intuitive way.",
        "The program shall display the graph within 200 ms of a change."),
    rule("writing.escape", K::Writing, S::Breaches, false, "FRE-CHECK.MECHANICAL-01",
        "No escape clauses",
        "The statement of a requirement holds no clause of the project's list of escape clauses.",
        "The editor shall keep the line ends where possible.",
        "The editor shall keep the end of each line that the author leaves unchanged."),
    rule("writing.ears", K::Writing, S::Breaches, false, "FRE-CHECK.MECHANICAL-01",
        "EARS patterns",
        "The statement of a requirement follows one of the EARS patterns: WHEN, WHILE and WHERE end their clause with a comma before the response, and IF has its THEN.",
        "IF the check fails the program shall report it.",
        "IF the check fails, THEN the program shall report it."),
    rule("writing.title-length", K::Writing, S::Breaches, false, "FRE-CHECK.MECHANICAL-01",
        "Titles fit their card",
        "An artifact's title is no longer than the project's limit, so that diagrams draw it on one line.",
        "A title of fifty characters",
        "A title of thirty."),
    rule("code.unknown-citation", K::Code, S::Breaches, false, "HLR-CODE.CITATIONS-01",
        "Citations name artifacts",
        "An identifier of a declared type, cited in the governed system's files, names an artifact of the specification.",
        "`// see X-TYPO-01`",
        "`// see X-TYPE-01`"),
    rule("code.stale-citation", K::Code, S::Breaches, true, "FRE-CODE.CITEFIX-02",
        "Citations name current versions",
        "A citation names the current version of its artifact, by its current key; the code that cites an earlier version was written against what the specification no longer states.",
        "`// CODE-A-01: satisfy X-B-01`, while X-B is at version 2",
        "Check the code against X-B-02, then cite X-B-02."),
    rule("code.deprecated-citation", K::Code, S::Breaches, true, "FRE-CODE.CITEDEPRECATED-01",
        "No citation of a deprecated artifact",
        "The code cites no deprecated artifact: it would implement or verify what the specification no longer asks for.",
        "`// CODE-A-01: satisfy X-OLD-03`, which is deprecated",
        "Cite the artifact that replaces X-OLD, or remove the code."),
    rule("code.duplicate-marker", K::Code, S::Breaches, true, "FRE-CODE.MARKERS-01",
        "One place per implementation marker",
        "An implementation marker's identifier is written at one place of the code.",
        "`// CODE-A-01: …` in two files",
        "Give the second marker an identifier of its own."),
    rule("records.only-added", K::Records, S::Breaches, true, "SDS-INTEROP.LAYOUT-03",
        "Records are only added",
        "A change adds records and alters or removes none: a later state is a further record that follows the first.",
        "`records/review/01J.yaml` edited",
        "Add a record that follows it."),
    rule("conflict.human", K::Records, S::Breaches, true, "FRE-CONFLICT.HUMAN-01",
        "Only humans settle conflicts",
        "A change that an agent co-authored adds no record that confirms, dismisses or resolves a conflict.",
        "A resolution added in a commit co-authored by an agent",
        "A human user writes the resolution in a commit of their own."),
    rule("open.suspect", K::Open, S::Open, false, "FRE-CHECK.OPEN-01",
        "Suspect artifacts",
        "An artifact is suspect while it holds a mark of an alteration of what it depends on that no review has cleared.",
        "X-A-02 suspect since X-B-03",
        "Review X-A against X-B-03: `reqman review X-A-02 --answers X-B-03`."),
];

/// A rule's registry entry.
pub fn info(id: &str) -> Option<&'static RuleInfo> {
    RULES.iter().find(|r| r.id == id)
}

/// Whether a rule is on, and whether it blocks a change, for a project: the
/// registry's default, then the project file's override (FRE-CHECK.ADOPT-01).
/// One that the project has not taken yet is off.
pub fn effective(project: &Project, id: &str) -> (bool, bool) {
    let (mut on, mut blocking) = match info(id) {
        Some(r) => (r.on && !newer(project, r), r.blocking),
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

/// Whether a rule came with a later release than the one whose default rules the
/// project took, so that a new release of reqman adds none by itself.
pub fn newer(project: &Project, rule: &RuleInfo) -> bool {
    release_numbers(rule.added) > release_numbers(&project.rules.defaults)
}

/// The numbers of a release, to tell which came first. What follows them, as in
/// a candidate for the release, does not count.
pub fn release_numbers(version: &str) -> Vec<u32> {
    let numbers = version.split(['-', '+']).next().unwrap_or_default().split('.');
    numbers.map_while(|n| n.parse().ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::parse_project;

    // IMP-TEST.ADOPT-01: satisfy TC-CHECK.ADOPT-01 partial: steps 1, 2 and 4 on project files, and of step 5 that each rule has its parts
    #[test]
    fn a_later_release_adds_no_rule_to_a_project_by_itself() {
        let latex = |settings: &str| effective(&parse_project(settings).unwrap(), "format.latex");
        assert_eq!(latex(""), (true, false), "a project that names no release takes the rules of this one");
        assert_eq!(latex("[rules]\ndefaults = \"0.4.0\"\n"), (true, false));
        assert_eq!(latex("[rules]\ndefaults = \"0.10.0\"\n"), (true, false));
        assert_eq!(latex("[rules]\ndefaults = \"0.3.2\"\n"), (false, false));
        assert_eq!(latex("[rules]\ndefaults = \"0.3.2\"\n[rules.override.\"format.latex\"]\non = true\n"), (true, false));
        let shall = |settings: &str| effective(&parse_project(settings).unwrap(), "writing.shall");
        assert_eq!(shall("[rules]\ndefaults = \"0.1.0\"\n"), (true, false));
        assert_eq!(shall("[rules.override.\"writing.shall\"]\nblocking = true\n"), (true, true));
        assert_eq!(shall("[rules.override.\"writing.shall\"]\non = false\n"), (false, false));
    }

    #[test]
    fn each_rule_has_its_parts() {
        for r in RULES {
            let texts = [r.source, r.summary, r.explanation, r.breach, r.fix];
            assert!(texts.iter().all(|text| !text.trim().is_empty()) && r.breach != r.fix, "{}", r.id);
            let added = release_numbers(r.added);
            assert!(added.len() == 3 && added <= release_numbers(crate::RELEASE), "{} came with {}", r.id, r.added);
            assert_eq!(RULES.iter().filter(|other| other.id == r.id).count(), 1, "{}", r.id);
        }
    }
}

//! The model of a specification: artifact types and their roles, artifacts,
//! relationships, coverage obligations, narrative sections, and the project
//! that declares them.

use crate::ident::{Ident, Key};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// The role of an artifact type, which the relationship rules read
/// (FRE-MODEL.TYPEROLE-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    Requirement,
    UseCase,
    Decision,
    Design,
    TestCase,
    Implementation,
}

impl Role {
    pub const ALL: [Role; 6] =
        [Role::Requirement, Role::UseCase, Role::Decision, Role::Design, Role::TestCase, Role::Implementation];

    pub fn name(self) -> &'static str {
        match self {
            Role::Requirement => "requirement",
            Role::UseCase => "use case",
            Role::Decision => "decision",
            Role::Design => "design",
            Role::TestCase => "test case",
            Role::Implementation => "implementation",
        }
    }

    /// The article that its name takes.
    pub fn article(self) -> &'static str {
        match self {
            Role::Implementation => "an",
            _ => "a",
        }
    }
}

/// A kind of relationship, named as `reqman.sty` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RelKind {
    DeriveReqt,
    Refine,
    Satisfy,
    Verify,
    Trace,
    Copies,
    ConflictsWith,
}

impl RelKind {
    pub const ALL: [RelKind; 7] = [
        RelKind::DeriveReqt,
        RelKind::Refine,
        RelKind::Satisfy,
        RelKind::Verify,
        RelKind::Trace,
        RelKind::Copies,
        RelKind::ConflictsWith,
    ];

    pub fn name(self) -> &'static str {
        match self {
            RelKind::DeriveReqt => "deriveReqt",
            RelKind::Refine => "refine",
            RelKind::Satisfy => "satisfy",
            RelKind::Verify => "verify",
            RelKind::Trace => "trace",
            RelKind::Copies => "copies",
            RelKind::ConflictsWith => "conflictsWith",
        }
    }

    pub fn parse(text: &str) -> Option<RelKind> {
        RelKind::ALL.into_iter().find(|k| k.name() == text)
    }

    /// The roles at which it may point from a source of this role, unless the
    /// project sets others (`RulesConfig::targets`).
    fn targets(self, source: Role) -> &'static [Role] {
        use Role::*;
        match (self, source) {
            (RelKind::DeriveReqt, Requirement) => &[Requirement, Decision],
            (RelKind::DeriveReqt, _) => &[],
            (RelKind::Refine, Decision) => &[Requirement, Decision],
            (RelKind::Refine, Design) => &[Requirement, Decision, Design],
            (RelKind::Refine, _) => &[Requirement],
            (RelKind::Satisfy, Decision) => &[Requirement],
            (RelKind::Satisfy, Design) => &[Requirement, Decision],
            (RelKind::Satisfy, Implementation) => &[Requirement, Decision, Design, TestCase],
            (RelKind::Satisfy, _) => &[],
            (RelKind::Verify, TestCase) => &Role::ALL,
            (RelKind::Verify, _) => &[],
            (RelKind::Trace | RelKind::Copies | RelKind::ConflictsWith, _) => &Role::ALL,
        }
    }

    /// What its source does to its target.
    pub fn verb(self) -> &'static str {
        match self {
            RelKind::DeriveReqt => "derive from",
            RelKind::Refine => "refine",
            RelKind::Satisfy => "satisfy",
            RelKind::Verify => "verify",
            RelKind::Trace => "trace to",
            RelKind::Copies => "copy",
            RelKind::ConflictsWith => "conflict with",
        }
    }

    /// The relationship read from its source.
    pub fn outgoing_label(self) -> &'static str {
        match self {
            RelKind::DeriveReqt => "derives from",
            RelKind::Refine => "refines",
            RelKind::Satisfy => "satisfies",
            RelKind::Verify => "verifies",
            RelKind::Trace => "traces to",
            RelKind::Copies => "copies",
            RelKind::ConflictsWith => "conflicts with",
        }
    }

    /// The relationship read from its target.
    pub fn incoming_label(self) -> &'static str {
        match self {
            RelKind::DeriveReqt => "derived by",
            RelKind::Refine => "refined by",
            RelKind::Satisfy => "satisfied by",
            RelKind::Verify => "verified by",
            RelKind::Trace => "traced by",
            RelKind::Copies => "copied by",
            RelKind::ConflictsWith => "conflicts with",
        }
    }
}

impl fmt::Display for RelKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The five statuses, the same for every project.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Status {
    Draft,
    Proposed,
    Accepted,
    Implemented,
    Deprecated,
}

impl Status {
    pub const ALL: [Status; 5] = [
        Status::Draft,
        Status::Proposed,
        Status::Accepted,
        Status::Implemented,
        Status::Deprecated,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Status::Draft => "draft",
            Status::Proposed => "proposed",
            Status::Accepted => "accepted",
            Status::Implemented => "implemented",
            Status::Deprecated => "deprecated",
        }
    }

    pub fn parse(text: &str) -> Option<Status> {
        Status::ALL.into_iter().find(|s| s.name() == text)
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A relationship, written in its source and pointing at its target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relationship {
    pub kind: RelKind,
    pub target: Ident,
    pub note: Option<String>,
}

/// What a coverage obligation asks for: a type of artifact, or one artifact,
/// named before it exists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObTarget {
    Type(String),
    Artifact(Ident),
}

impl fmt::Display for ObTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ObTarget::Type(prefix) => f.write_str(prefix),
            ObTarget::Artifact(id) => write!(f, "{id}"),
        }
    }
}

/// A coverage obligation. Its kind is kept as written, so that the checks can
/// report one that no relationship could meet (FRE-MODEL.MEETABLE-02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Obligation {
    pub kind: String,
    pub target: ObTarget,
    pub note: Option<String>,
}

impl Obligation {
    pub fn words(&self) -> String {
        format!("{} {}", self.kind, self.target)
    }
}

/// An artifact: an identified, typed, statused unit with a title and a body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Artifact {
    pub id: Ident,
    pub title: String,
    pub status: Status,
    /// The stereotype the artifact states, if it states one
    /// (FRE-MODEL.STEREOTYPE-01).
    pub stereotype: Option<String>,
    pub interface: bool,
    pub relationships: Vec<Relationship>,
    pub obligations: Vec<Obligation>,
    /// The terminal marker, with its reason, which may be empty.
    pub terminal: Option<String>,
    /// The body, in Markdown.
    pub body: String,
    /// The keys that the artifact had before it was renamed, the earliest
    /// first (FRE-MODEL.FORMERKEY-02).
    pub formerly: Vec<Key>,
}

impl Artifact {
    pub fn key(&self) -> &Key {
        &self.id.key
    }

    pub fn is_deprecated(&self) -> bool {
        self.status == Status::Deprecated
    }

    /// The normative statement: the body's first paragraph, after the
    /// drawings that open it, if any does.
    pub fn statement(&self) -> &str {
        let mut body = self.body.trim_start();
        while let Some(end) = body.strip_prefix("```latex\n").and_then(|rest| rest.find("\n```")) {
            let after = "```latex\n".len() + end + "\n```".len();
            body = body[after..].trim_start();
        }
        match body.find("\n\n") {
            Some(end) => body[..end].trim(),
            None => body.trim(),
        }
    }
}

/// A narrative section: a title, and prose in Markdown whose lines that hold
/// only a link to an artifact's file, or to another section's file, place
/// that artifact or subsection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub title: String,
    pub body: String,
}

/// What a section places, in its order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placement {
    Artifact(Key),
    Section(String),
}

/// A link between an artifact and what the repository does not hold, such as
/// a standard: a row of the file of external links
/// (FDS-INTEROP.EXTERNALS-01). Its ends and its kind stay as the file writes
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct External {
    pub source: String,
    pub target: String,
    pub kind: String,
    /// The address of the end that the repository does not hold, if the row
    /// gives one.
    pub address: String,
    /// The words that show that end.
    pub words: String,
    /// The line on which the row starts, counted from 1.
    pub line: u32,
}

impl External {
    /// How the row shows its end other than an artifact's: by its words, or
    /// else by what it names that end. `into` says whether the artifact is the
    /// row's target.
    pub fn other_end(&self, into: bool) -> &str {
        let end = if into { &self.source } else { &self.target };
        if self.words.trim().is_empty() { end.trim() } else { self.words.trim() }
    }
}

/// The file of external links: its text, which a writer keeps byte for byte,
/// its rows, and what breaks its format, by line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Externals {
    pub text: String,
    pub rows: Vec<External>,
    pub broken: Vec<(u32, String)>,
}

// ── The project file ────────────────────────────────────────────────────────

/// The project file, `reqman.toml` (SDS-INTEROP.PROJECTFILE-02), in the part
/// that this release reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Project {
    #[serde(default)]
    pub project: ProjectInfo,
    #[serde(rename = "type", default)]
    pub types: Vec<ArtifactType>,
    #[serde(default)]
    pub rules: RulesConfig,
    #[serde(default)]
    pub source: SourceConfig,
    #[serde(default)]
    pub agents: AgentsConfig,
}

/// What tells the project from others. A file may leave any of it out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
pub struct ProjectInfo {
    /// The project's lasting identifier, drawn when it is created, or
    /// nothing while it has none.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// Its name, or nothing where the document's title says it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The version of the format of the project's files.
    pub format: u32,
    /// The release of reqman that the project pins (ADR-CHECK.CI-02), by
    /// default the one that runs.
    pub reqman: String,
    /// The branch of the main line, if the project names it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main_branch: Option<String>,
}

impl Default for ProjectInfo {
    fn default() -> Self {
        ProjectInfo {
            id: String::new(),
            name: String::new(),
            format: 1,
            reqman: crate::RELEASE.to_string(),
            main_branch: None,
        }
    }
}

impl ProjectInfo {
    /// The names that the branch of the main line may have, the likeliest
    /// first: unless the project names it, the two that a new repository
    /// starts with.
    pub fn main_branches(&self) -> Vec<String> {
        match &self.main_branch {
            Some(branch) => vec![branch.clone()],
            None => vec!["main".to_string(), "master".to_string()],
        }
    }
}

/// A type of artifact. LaTeX sources declare their types, and the project file
/// then gives the role of each type whose declaration does not tell it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ArtifactType {
    pub prefix: String,
    pub role: Role,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stereotype: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default)]
    pub terminal: bool,
}

/// The settings of the rules. A project writes those that it sets: each of
/// the others is the default.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
pub struct RulesConfig {
    /// The release of reqman whose default rules the project took.
    pub defaults: String,
    pub title_limit: usize,
    pub vague_terms: Vec<String>,
    pub escape_clauses: Vec<String>,
    /// Rules that the project turns on or off, or marks as blocking or not.
    #[serde(rename = "override", skip_serializing_if = "BTreeMap::is_empty")]
    pub overrides: BTreeMap<String, RuleOverride>,
    /// The roles at which a kind of relationship may point, by the role of
    /// its source, where the project sets them.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub roles: BTreeMap<RelKind, BTreeMap<Role, Vec<Role>>>,
}

impl RulesConfig {
    /// The roles at which a kind of relationship may point from a source of
    /// this role (FRE-CHECK.ROLES-01, FRE-CHECK.SETTINGS-01).
    pub fn targets(&self, kind: RelKind, source: Role) -> &[Role] {
        let set = self.roles.get(&kind).and_then(|by_source| by_source.get(&source));
        set.map_or_else(|| kind.targets(source), Vec::as_slice)
    }

    /// Whether a kind of relationship may join these roles.
    pub fn allows(&self, kind: RelKind, source: Role, target: Role) -> bool {
        self.targets(kind, source).contains(&target)
    }
}

impl Default for RulesConfig {
    fn default() -> Self {
        RulesConfig {
            defaults: crate::RELEASE.to_string(),
            title_limit: 36,
            vague_terms: [
                "appropriate",
                "adequate",
                "user-friendly",
                "robust",
                "seamless",
                "seamlessly",
                "intuitive",
                "flexible",
                "efficient",
                "sufficient",
                "easy",
                "minimize",
                "maximize",
                "etc.",
                "and/or",
            ]
            .map(String::from)
            .to_vec(),
            escape_clauses: [
                "where possible",
                "if possible",
                "as far as possible",
                "if practical",
                "where practical",
                "as appropriate",
                "as required",
                "if necessary",
                "where necessary",
                "to the extent possible",
            ]
            .map(String::from)
            .to_vec(),
            overrides: BTreeMap::new(),
            roles: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleOverride {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocking: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
pub struct SourceConfig {
    /// Paths that the citation scan leaves out: a path, a directory ending in
    /// `/`, or a pattern with `*` and `**`.
    pub exclude: Vec<String>,
    /// The form in which a test's name cites an artifact, with the
    /// placeholders `{prefix}`, `{subid}` and `{version}`, written in small
    /// letters with dots as underscores. If it is empty, no name cites one.
    pub test_name: String,
    /// The template of a link to a file and line in the repository's web view,
    /// with the placeholders `{path}`, `{line}` and `{revision}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

impl Default for SourceConfig {
    fn default() -> Self {
        SourceConfig { exclude: Vec::new(), test_name: "{prefix}_{subid}_{version}".to_string(), link: None }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentsConfig {
    /// The e-mail addresses, or patterns with `*`, by which commits name
    /// agents as their co-authors (FDS-INTEROP.MAINLINE-02).
    #[serde(default)]
    pub addresses: Vec<String>,
}

impl Project {
    pub fn type_of(&self, prefix: &str) -> Option<&ArtifactType> {
        self.types.iter().find(|t| t.prefix == prefix)
    }

    pub fn declares(&self, prefix: &str) -> bool {
        self.type_of(prefix).is_some()
    }

    pub fn role_of(&self, prefix: &str) -> Option<Role> {
        self.type_of(prefix).map(|t| t.role)
    }

    /// The prefixes of the types whose role is implementation.
    pub fn implementation_prefixes(&self) -> Vec<String> {
        self.types
            .iter()
            .filter(|t| t.role == Role::Implementation)
            .map(|t| t.prefix.clone())
            .collect()
    }

    /// Whether an e-mail address names an agent.
    pub fn is_agent_address(&self, address: &str) -> bool {
        let address = address.to_ascii_lowercase();
        self.agents
            .addresses
            .iter()
            .any(|p| crate::glob_match(&p.to_ascii_lowercase(), &address))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_statement_follows_the_drawings_that_open_a_body() {
        let statement = |body: &str| {
            let a = Artifact {
                id: Ident::parse("ABC-X-01").unwrap(),
                title: "A thing".into(),
                status: Status::Draft,
                stereotype: None,
                interface: false,
                relationships: Vec::new(),
                obligations: Vec::new(),
                terminal: None,
                body: body.into(),
                formerly: Vec::new(),
            };
            a.statement().to_string()
        };
        assert_eq!(statement("\nIt shall work.\n\nMore."), "It shall work.");
        let drawing = "```latex\n\\localreqdiagram*{x-around}{ABC-X-01}{Around it}\n```";
        assert_eq!(statement(&format!("{drawing}\n\nIt shall work.\n\nMore.")), "It shall work.");
        assert_eq!(statement(&format!("{drawing}\n\n{drawing}\n\nIt shall work.")), "It shall work.");
        assert_eq!(statement(drawing), "");
        // Other code is no drawing, and one that nothing ends is left alone.
        assert_eq!(statement("```rust\nlet x = 1;\n```\n\nIt shall work."), "```rust\nlet x = 1;\n```");
        assert_eq!(statement("```latex\nIt shall work."), "```latex\nIt shall work.");
    }
}

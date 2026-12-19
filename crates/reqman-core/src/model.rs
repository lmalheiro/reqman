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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
}

impl Artifact {
    pub fn key(&self) -> &Key {
        &self.id.key
    }

    pub fn is_deprecated(&self) -> bool {
        self.status == Status::Deprecated
    }

    /// The normative statement: the body's first paragraph.
    pub fn statement(&self) -> &str {
        let body = self.body.trim_start();
        match body.find("\n\n") {
            Some(end) => body[..end].trim(),
            None => body.trim(),
        }
    }
}

/// A narrative section: a title, and prose in Markdown whose lines that hold
/// only a link to an artifact's file, or to another section's file, place
/// that artifact or subsection (SDS-INTEROP.LAYOUT-01).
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

// ── The project file ────────────────────────────────────────────────────────

/// The project file, `reqman.toml` (SDS-INTEROP.PROJECTFILE-01), in the part
/// that this release reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Project {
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ProjectInfo {
    /// The project's lasting identifier, drawn when it is created.
    pub id: String,
    pub name: String,
    /// The version of the format of the project's files.
    pub format: u32,
    /// The release of reqman that the project pins (ADR-CHECK.CI-02).
    pub reqman: String,
    /// The branch of the main line.
    pub main_branch: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ArtifactType {
    pub prefix: String,
    pub role: Role,
    pub stereotype: String,
    pub description: String,
    #[serde(default)]
    pub terminal: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct RulesConfig {
    /// The release of reqman whose default rules the project took.
    pub defaults: String,
    pub title_limit: usize,
    pub vague_terms: Vec<String>,
    pub escape_clauses: Vec<String>,
    /// Rules that the project turns on or off, or marks as blocking or not.
    #[serde(rename = "override", default, skip_serializing_if = "BTreeMap::is_empty")]
    pub overrides: BTreeMap<String, RuleOverride>,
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

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct SourceConfig {
    /// Paths that the citation scan leaves out: a path, a directory ending in
    /// `/`, or a pattern with `*` and `**`.
    #[serde(default)]
    pub exclude: Vec<String>,
    /// The form in which a test's name cites an artifact, with the
    /// placeholders `{prefix}`, `{subid}` and `{version}`, written in small
    /// letters with dots as underscores.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_name: Option<String>,
    /// The template of a link to a file and line in the repository's web view,
    /// with the placeholders `{path}`, `{line}` and `{revision}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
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

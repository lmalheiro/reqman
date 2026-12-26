//! What the front end of reqman's editor and its server exchange, as JSON.
//!
//! The front end holds an index of the whole specification, and asks for the
//! text of one artifact at a time. Places in a text are counted in UTF-16
//! units, as a browser counts them.

use serde::{Deserialize, Serialize};

/// The header that each request of the front end carries. A page of another
/// origin cannot send it without the server's leave.
pub const HEADER: &str = "X-Reqman-Editor";

/// The index of a specification.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spec {
    /// Goes up each time the server reads other files than before.
    pub revision: u64,
    pub title: String,
    /// The main file, relative to `root`.
    pub main: String,
    /// The repository's directory on the user's machine. Empty where the
    /// editor runs on another one.
    pub root: String,
    /// Who is signed in, where several people share the editor.
    pub user: Option<User>,
    /// What versions and changes are counted from, if there is an earlier
    /// state.
    pub base: Option<Base>,
    /// Why the files as they are now cannot be read, if they cannot. The
    /// index then shows the last ones that could.
    pub trouble: Option<String>,
    /// Why nobody may edit the specification, if nobody may, and what to do
    /// about it: it lies in no Git repository (FDS-ARCH.NOREPO-02), or Git
    /// lacks a part of that one here (FDS-INTEROP.GITREAD-02).
    pub read_only: Option<String>,
    pub types: Vec<TypeInfo>,
    pub kinds: Vec<KindInfo>,
    pub statuses: Vec<String>,
    pub stereotypes: Vec<String>,
    /// The packages that the main file loads, by their names alone, such as
    /// `pgf-umlsd`.
    #[serde(default)]
    pub packages: Vec<String>,
    pub title_limit: usize,
    /// In document order.
    pub sections: Vec<SectionInfo>,
    /// In document order.
    pub artifacts: Vec<Artifact>,
    /// Artifacts of the base that the specification no longer holds.
    pub removed: Vec<Named>,
    /// Breaches that lie outside the artifacts, such as in the code.
    pub problems: Vec<Problem>,
    /// The user's last edit saved, if it can be undone, and the last one
    /// undone, in words such as “the edit of ABC-X.Y-01”.
    pub undo: Option<String>,
    pub redo: Option<String>,
    /// The PDF of the specification, if there is one to download.
    pub pdf: Option<Pdf>,
    /// The last build of it that somebody requested here, or the one under way.
    #[serde(default)]
    pub build: Option<Build>,
    /// What the desktop client around the page offers: none in a web browser,
    /// and none to somebody signed in to a shared editor.
    pub desktop: Option<Desktop>,
    /// The other releases of reqman that the skills for coding agents in the
    /// repository come from. None where the page offers no skills: outside of
    /// a repository, and to somebody signed in to a shared editor.
    #[serde(default)]
    pub skills: Option<Vec<String>>,
    #[serde(default)]
    pub help: Help,
}

/// The help that the release carries, as its menu lists it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Help {
    /// The version of the release.
    pub release: String,
    pub pages: Vec<Topic>,
}

/// A page of the help, by its name.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Topic {
    pub name: String,
    pub title: String,
}

/// A page of the help, to read. An example of LaTeX in it is a block of the
/// class `example`: the source, and what the document makes of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HelpPage {
    pub name: String,
    pub title: String,
    pub html: String,
}

/// What the page asks every other second: whether its index still holds. A
/// PDF comes and goes, and a build goes on, without a change of the index.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Now {
    pub revision: u64,
    pub user: Option<User>,
    pub pdf: Option<Pdf>,
    #[serde(default)]
    pub build: Option<Build>,
}

/// The two states that the changes are the differences between: the main
/// line where the work at hand left it, and the files as they stand.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Base {
    /// The branch that holds the main line, such as `origin/main`. Without
    /// one, the base is the commit checked out.
    pub line: Option<String>,
    /// The base: the last commit that the main line and the work share,
    /// abbreviated.
    pub at: String,
    /// The branch checked out, if one is.
    pub branch: Option<String>,
    /// The commit checked out, abbreviated.
    pub head: String,
    /// The commits of the work since the base.
    pub ahead: usize,
    /// The commits of the main line since the base, which the comparison
    /// leaves out.
    pub behind: usize,
}

impl Base {
    /// The base in words, such as “origin/main at 1a2b3c4”.
    pub fn label(&self) -> String {
        match &self.line {
            Some(line) => format!("{line} at {}", self.at),
            None => format!("the commit {}", self.at),
        }
    }

    /// The work: the branch checked out, or else its commit.
    pub fn work(&self) -> String {
        self.branch.clone().unwrap_or_else(|| format!("the commit {}", self.head))
    }
}

/// What the desktop client offers around the page, besides the page itself
/// (FDS-EDIT.SWITCH-02).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Desktop {
    /// The specifications that its user opened last, the latest first, without
    /// the one on display.
    pub recent: Vec<Recent>,
}

/// A specification opened lately.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Recent {
    pub title: String,
    /// The path of its main file, as the user's machine writes it.
    pub path: String,
}

/// What the page asks of the desktop client around it, as JSON through the
/// channel of its web view: never of the server.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ask {
    /// A new specification, in a directory that the user chooses.
    Start,
    /// A specification whose main file the user chooses.
    Open,
    /// One of those opened lately, by the path of its main file.
    Recent(String),
    /// None: the client shows the page that it starts with.
    Close,
}

/// A directory of the repository where agents look for skills, or where some
/// of reqman's lie (FDS-AGENT.SKILLINSTALL-01).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SkillPlace {
    /// Its path from the root.
    pub dir: String,
    /// The agents that look there, as far as reqman knows.
    pub agents: Vec<SkillAgent>,
    pub state: SkillState,
}

/// A coding agent that reqman knows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SkillAgent {
    pub title: String,
    /// Whether the repository holds files of it.
    pub used: bool,
}

/// What a directory holds of reqman's skills.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum SkillState {
    #[default]
    None,
    /// Those of the release that runs.
    Current,
    /// The same, without these.
    Lacks(Vec<String>),
    /// Those of this earlier release.
    Behind(String),
    /// Those of this later one.
    Ahead(String),
}

/// Has the skills put into a directory, or those there brought to the release
/// that runs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PutSkills {
    /// Its path, from the root of the repository.
    pub dir: String,
    pub update: bool,
}

/// What came of that. Files go by their paths from the root.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SkillsPut {
    pub wrote: Vec<String>,
    pub removed: Vec<String>,
    /// The skills and files that stay as they are, each with what it does
    /// that they do, such as “comes from reqman 0.5.0, …”.
    pub left: Vec<(String, String)>,
    pub kept: Vec<KeptLines>,
    /// Whether Git ignores some of what was written.
    pub ignored: bool,
    /// The file that could not be written, with the reason, if one could not.
    pub stopped: Option<String>,
    /// What lies in the directories now.
    pub now: Vec<SkillPlace>,
}

/// Lines of a skill that stay as the project has them, though the release has
/// others.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeptLines {
    pub file: String,
    /// The number of the first one, and how many they are.
    pub line: usize,
    pub lines: usize,
    /// What the release has there.
    pub theirs: String,
}

/// The PDF of a specification: the one that a build of the editor's made, or
/// one that the user's own build has left there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pdf {
    /// The name of its file.
    pub name: String,
    /// When it was built, in milliseconds since 1970: the sources as they were
    /// then are in it.
    pub built: u64,
    pub state: PdfState,
}

/// What a PDF is to the files as they are now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PdfState {
    /// LaTeX wrote it after the last change of a file.
    Current,
    /// A file was written after it.
    Behind,
    /// It is not whole: LaTeX is at work on it, or stopped before its end.
    Unfinished,
}

/// A build of the PDF that somebody requested (FDS-VIEW.BUILD-01).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Build {
    /// Which one it is since the editor began, counted from 1.
    pub number: u64,
    pub stage: Stage,
}

/// How far a build has come.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Stage {
    /// LaTeX reads the document, as often as it takes for the table of
    /// contents and the references to be right.
    Pass {
        /// Which time this is, counted from 1.
        number: u32,
        /// The pages that it has set.
        page: u32,
        /// Those of the time before.
        of: Option<u32>,
    },
    /// The new PDF is whole. The one of this name, which it replaces, is open
    /// in another program, and Windows lets nobody replace that.
    Waits(String),
    /// The new PDF is there. What it lacks, each in a sentence.
    Done(Vec<String>),
    /// There is none, for this reason. The last one is as it was.
    Failed(Problem),
    /// Somebody stopped it.
    Stopped,
}

impl Default for Stage {
    fn default() -> Stage {
        Stage::Pass { number: 1, page: 0, of: None }
    }
}

impl Build {
    /// Whether it is under way.
    pub fn runs(&self) -> bool {
        matches!(self.stage, Stage::Pass { .. } | Stage::Waits(_))
    }
}

/// Answers whoever requests a build.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Requested {
    /// It is under way, or another one was.
    Build(Build),
    /// It waits for the user of this machine to allow it, for this reason:
    /// nothing here holds LaTeX to the files of the specification.
    Asks(String),
}

/// Somebody signed in to an editor that several people share.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub name: String,
    pub role: String,
    /// Whether the role lets them edit the specification.
    pub writes: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TypeInfo {
    pub prefix: String,
    /// The words that open its description, such as "Use Case".
    pub name: String,
    pub description: String,
    pub stereotype: String,
    pub role: String,
    /// Whether its artifacts need no coverage obligation.
    pub terminal: bool,
}

/// A kind of relationship, read from either end.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KindInfo {
    pub name: String,
    pub outgoing: String,
    pub incoming: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SectionInfo {
    pub name: String,
    pub title: String,
    /// 1 for a chapter.
    pub depth: usize,
    /// The keys of the artifacts that it places itself.
    pub artifacts: Vec<String>,
    /// Whether it holds text of its own.
    pub prose: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Named {
    pub id: String,
    pub title: String,
}

/// An artifact of the index.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Artifact {
    /// The identifier without its version: what stays when it is altered.
    pub key: String,
    pub id: String,
    pub prefix: String,
    pub domain: String,
    pub title: String,
    pub status: String,
    pub stereotype: String,
    /// The name of the section that places it.
    pub section: String,
    pub file: String,
    pub line: u32,
    pub links: Vec<Link>,
    pub obligations: Vec<Obligation>,
    /// The terminal marker's reason.
    pub terminal: Option<String>,
    /// The body as plain text, for searching.
    pub text: String,
    pub change: Change,
    /// The alterations of other artifacts that this one may have to follow.
    pub affected_by: Vec<String>,
    pub problems: Vec<Problem>,
    /// How many places of the code cite it.
    pub citations: usize,
    /// The keys that it had before it was renamed, the earliest first.
    pub formerly: Vec<String>,
}

/// A relationship, kept by its source.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Link {
    pub kind: String,
    /// The target's key, whether or not the specification holds it.
    pub to: String,
    /// The target as the source names it.
    pub id: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Obligation {
    pub kind: String,
    /// A type's prefix, or an artifact's identifier.
    pub target: String,
    /// Whether `target` is a type.
    pub of_type: bool,
    pub note: Option<String>,
    pub met: bool,
}

/// How an artifact differs from the base.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    #[default]
    None,
    /// The base does not hold it.
    New,
    /// Its title or its body says something else: it takes a new version.
    Altered,
    /// Its status, relationships or obligations changed.
    Edited,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Severity {
    /// The document would not build: an edit that brings it is not saved.
    Error,
    /// A breach that `reqman check` refuses.
    Blocking,
    /// Any other breach.
    #[default]
    Breach,
    /// Work still to do, such as an obligation not met yet.
    Open,
}

/// The part of an artifact that a problem concerns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Field {
    Identifier,
    Title,
    Status,
    Body,
    /// The relationship at this position.
    Relationship(usize),
    Relationships,
    /// The obligation at this position.
    Obligation(usize),
    Obligations,
    Terminal,
    /// Where a new artifact goes in the document.
    Place,
    #[default]
    Whole,
}

/// Where a problem lies that shows apart from there.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Spot {
    /// It shows where it lies, or it lies nowhere that the page can go to.
    #[default]
    Here,
    /// On the artifact of this key.
    Artifact(String),
    /// In the text of the section of this name.
    Section(String),
    /// In a file, by its path from the repository's root, and on a line.
    File(String, Option<u32>),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    pub rule: String,
    /// What the rule asks for, in a few words.
    pub summary: String,
    pub severity: Severity,
    pub field: Field,
    /// It names each artifact that has a part in the problem.
    pub message: String,
    /// Where a copy differs from its master, as HTML: the master's text, with
    /// what the copy lacks in `del` and what it adds in `ins`.
    pub difference: String,
    /// The passage of the body that it concerns.
    pub span: Option<(usize, usize)>,
    /// The artifact, the section or the file, where it is not plain from the
    /// context, in words, and how to go there.
    pub place: String,
    pub spot: Spot,
    /// Whether the draft brings it in.
    pub new: bool,
}

/// A short text that is plain, or that holds LaTeX that plain text cannot
/// say.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Words {
    pub text: String,
    pub latex: bool,
}

impl Words {
    pub fn plain(text: impl Into<String>) -> Words {
        Words { text: text.into(), latex: false }
    }
}

/// An artifact as it is edited.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Draft {
    /// The key it has in the files, or none for a new artifact.
    pub key: Option<String>,
    pub prefix: String,
    pub subid: String,
    pub title: Words,
    pub status: String,
    pub stereotype: String,
    pub relationships: Vec<Link>,
    pub obligations: Vec<DraftObligation>,
    pub terminal: Option<Words>,
    /// In LaTeX.
    pub body: String,
    /// Where a new artifact goes. None as long as nobody has said so.
    pub place: Option<Place>,
    /// For a text that a section has of its own, and no artifact: which one.
    /// Then `title` is the section's title, `body` the passage, and the rest
    /// says nothing (FDS-EDIT.NARRATIVE-01).
    #[serde(default)]
    pub within: Option<Within>,
}

/// A text that a section has of its own.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Within {
    /// The section's name.
    pub section: String,
    /// Which of its passages, in the order of the document. Without one, its
    /// title.
    pub passage: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DraftObligation {
    pub kind: String,
    pub target: String,
    pub of_type: bool,
    pub note: Words,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Place {
    /// Right before the artifact of this key.
    Before(String),
    /// Right after the artifact of this key.
    After(String),
    /// At the end of this section.
    In(String),
}

/// An artifact in full, for reading and to start a draft from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub key: String,
    /// What the files say.
    pub draft: Draft,
    /// Names the text that `draft` was read from. A save names it, so that
    /// the server notices an artifact that changed meanwhile.
    pub stamp: String,
    pub html: String,
    pub citations: Vec<Citation>,
    /// The rows of the file of external links that lead to the artifact or
    /// from it (FRE-VIEW.EXTERNAL-01).
    #[serde(default)]
    pub externals: Vec<External>,
    /// The title and the body against those of the base, where they differ.
    pub difference: Option<Difference>,
}

/// A row of the specification's file of external links, seen from an
/// artifact at one of its ends.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct External {
    /// What the row says of the artifact, such as "traces to" or "satisfied
    /// by", or else the kind that the row writes.
    pub kind: String,
    /// The words that show the other end, or else what the row names it.
    pub other: String,
    /// The address of a web page or a mail address that `other` leads to, if
    /// the row gives one.
    pub address: Option<String>,
    /// The file of external links, relative to the root, and the row's line
    /// there.
    pub file: String,
    pub line: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Difference {
    pub from: String,
    /// The text with removed passages in `del` and added ones in `ins`.
    pub html: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Citation {
    pub file: String,
    pub line: u32,
    /// The identifier that the code cites, with its version.
    pub cited: String,
    /// For an implementation marker: its identifier, its kind and its note.
    pub marker: Option<String>,
    pub note: Option<String>,
}

/// A section's own text.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SectionText {
    pub name: String,
    pub title: String,
    /// The element whose `data-passage` is N holds the passage N.
    pub html: String,
    pub file: String,
    pub line: u32,
    /// Its title, to start an edit from.
    #[serde(default)]
    pub heading: Document,
    /// Its passages, in the order of the document. One that has none yet has
    /// an empty one, which `html` does not show.
    #[serde(default)]
    pub passages: Vec<Passage>,
}

/// What stands in a section between two of the lines that frame it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Passage {
    /// To start an edit from. None for a text that something else stands in,
    /// such as a list around an artifact: it is no text of its own.
    pub document: Option<Document>,
    pub file: String,
    /// Its first line and its last one, counted from 1.
    pub lines: (u32, u32),
}

/// What a draft would do, if it were saved.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Checked {
    /// The body as readers see it. None while an error stands in the way.
    pub html: Option<String>,
    /// The identifier that the artifact would have.
    pub id: String,
    pub problems: Vec<Problem>,
    /// Problems that it brings to other artifacts, to sections, or to code.
    pub elsewhere: Vec<Problem>,
    /// How many problems it settles, here and elsewhere.
    pub settled: usize,
    /// References to it in the sources that would follow its new version,
    /// and the files that hold them.
    pub references: usize,
    pub files: usize,
    /// The drawings of the body, in the order in which `html` holds them.
    pub sketches: Vec<Sketch>,
}

/// A drawing in a body, as LaTeX. The HTML of a text holds it in a `pre` of
/// the class `drawing`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sketch {
    /// The LaTeX without its comments. Each of its lines is one of the body.
    pub source: String,
    /// The line of the body where it starts, counted from 1.
    pub line: u32,
}

/// Asks for the picture of a drawing.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Draw {
    pub source: String,
    /// The key of the artifact that holds it, if one does.
    pub key: Option<String>,
    /// Whether it is an example of the help, which is drawn as a new
    /// specification draws it.
    #[serde(default)]
    pub help: bool,
}

/// What became of a drawing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Drawing {
    Picture(Picture),
    /// LaTeX stopped at an error in it, on this line of its source, counted
    /// from 1.
    Stopped {
        message: String,
        line: Option<u32>,
    },
    /// No drawing can be had, for a reason that lies outside this one, such
    /// as a machine without LaTeX.
    Unable(String),
    /// It waits for the user of this machine to allow it, for this reason:
    /// nothing here holds LaTeX to the files of the specification.
    Asks(String),
}

/// Answers the user who lets LaTeX draw the specification.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Allowed {
    /// Why their word counts only until the editor ends, if it does.
    pub lost: Option<String>,
}

/// A drawing as LaTeX draws it. Its sizes and places are in pixels of CSS.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    pub svg: String,
    pub width: f64,
    pub height: f64,
    /// Its texts.
    pub parts: Vec<Part>,
}

/// A text in a picture, and the line of the source that it comes from,
/// counted from 1.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub line: u32,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Checked {
    /// Whether the draft can be saved.
    pub fn saves(&self) -> bool {
        self.problems.iter().all(|p| p.severity != Severity::Error)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Save {
    pub draft: Draft,
    /// Empty for a new artifact.
    pub stamp: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub spec: Spec,
    /// The artifact that it was about, if it still exists.
    pub key: Option<String>,
    /// The section whose own text it was about, by its name now.
    #[serde(default)]
    pub section: Option<String>,
    /// The sections that have another name since, which follows their titles:
    /// each with the earlier name and the new one.
    #[serde(default)]
    pub renamed: Vec<(String, String)>,
    /// What was done, in a sentence.
    pub message: String,
    /// Whether an undo would take it back.
    pub undoable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Delete {
    pub key: String,
    pub stamp: String,
}

/// An artifact goes to another place of the document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Move {
    pub key: String,
    pub to: Place,
}

/// Why a request was refused.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Refusal {
    pub message: String,
    /// The artifact as the files have it now, where it changed meanwhile.
    pub current: Option<Box<Document>>,
    /// Whether it takes signing in, or doing so again.
    pub signed_out: bool,
}

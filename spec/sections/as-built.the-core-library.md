---
title: The Core Library
---

**The model.** [A `State`](as-built.the-core-library.md) is a specification at one moment. It is made from the texts of files, by `State::load` or by the import of the LaTeX sources, whoever read them and from wherever: the working copy, a commit, or an edit that is nowhere but in memory. Artifacts stand under their `Key`, the identifier without its version, so that relationships, marks and edits follow an artifact from one version to the next.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{loaded}{0, 0}{struct}{core::state}{Loaded}
      \+ diagnostics: Vec<Diagnostic> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{state}{loaded.south west}{struct}{core::state}{State}
      \+ project: Project \\
      \+ records: Vec<Record> \\
      \+ externals: Option<Externals> \\
      \dots \\
      \umlops
      \+ load(files): Result<Loaded, String> \\
      \+ files(): BTreeMap<String, String> \\
      \+ get(key): Option<Artifact> \\
      \+ incoming(key) \\
      \+ role\_of(key) \\
      \+ externals\_of(key) \\
      \+ dependents(key) \\
      \+ dependencies(key) \\
      \+ section\_of(key): Option<Section> \\
      \+ children(section) \\
      \+ sections\_in\_order() \\
      \+ artifacts\_in\_order() \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[xshift=9mm, yshift=-9mm]{section}{state.south west}{struct}{core::model}{Section}
      \+ name: String \\
      \+ title: String \\
      \+ body: String \\
    \end{umlclass}
    \begin{umlclass}[xshift=-9mm, yshift=-9mm]{placement}{section.south west}{enum}{core::model}{Placement}
      Artifact \\
      Section(String) \\
    \end{umlclass}
    \begin{umlclass}{artifact}{7.3, -0.83}{struct}{core::model}{Artifact}
      \+ title: String \\
      \+ stereotype: Option<String> \\
      \+ interface: bool \\
      \+ terminal: Option<String> \\
      \+ body: String \\
      \+ formerly: Vec<Key> \\
      \umlops
      \+ key(): Key \\
      \+ statement(): str \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[xshift=9mm, yshift=-9mm]{rel}{artifact.south west}{struct}{core::model}{Relationship}
      \+ kind: RelKind \\
      \+ note: Option<String> \\
    \end{umlclass}
    \begin{umlclass}[xshift=-9mm, yshift=-9mm]{ob}{rel.south west}{struct}{core::model}{Obligation}
      \+ kind: String \\
      \+ note: Option<String> \\
      \umlops
      \+ words(): String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{key}{ob.south west}{struct}{core::ident}{Key}
      \+ prefix: String \\
      \+ subid: String \\
      \umlops
      \+ parse(text) \\
      \+ domain(): str \\
      \+ with\_version(version): Ident \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{status}{13.6, 0}{enum}{core::model}{Status}
      Draft \\
      Proposed \\
      Accepted \\
      Implemented \\
      Deprecated \\
      \umlops
      \+ name(): str \\
      \+ parse(text): Option<Status> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{ident}{status.south west}{struct}{core::ident}{Ident}
      \+ key: Key \\
      \+ version: u32 \\
      \umlops
      \+ parse(text) \\
      \+ next(): Ident \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{obt}{ident.south west}{enum}{core::model}{ObTarget}
      Type(String) \\
      Artifact \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{kind}{obt.south west}{enum}{core::model}{RelKind}
      DeriveReqt \\
      Refine \\
      Satisfy \\
      Verify \\
      Trace \\
      Copies \\
      ConflictsWith \\
      \umlops
      \+ parse(text) \\
      \+ verb(): str \\
      \dots \\
    \end{umlclass}
    \umlhas{loaded}{down=4mm}{state}{state}
    \umlhas{state}{right=8mm}{artifact}{artifacts *}
    \umlhas{state}{down=14mm}{section}{sections *}
    \umlhas[pos=0.85]{state}{down=4mm}{placement}{children *}
    \umlhas{artifact}{down=14mm}{rel}{relationships *}
    \umlhas[pos=0.85]{artifact}{down=4mm}{ob}{obligations *}
    \umlhas{artifact}{right=14mm}{status}{status}
    \umlhas{artifact}{right=35mm}{ident}{id}
    \umlhas{rel}{right=6mm}{ident}{target}
    \umlhas{ob}{right=6mm}{obt}{target}
    \umlhas{obt}{up=14mm}{ident}{Artifact}
    \umlhas{placement}{right=7mm}{key}{Artifact}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: a specification, its artifacts and their relationships.}
  \label{fig:built-model}
\end{figure}
```

*Figure: Classes: a specification, its artifacts and their relationships.*

**The project and its rules.** [A `Project`](as-built.the-core-library.md) is what `reqman.toml` sets: the types with their roles, the rules with their settings, the files that the scan of the code leaves out, and the agents' addresses. Which roles a relationship may join is asked of `RulesConfig`, by `allows()`, which knows the project's own table and the default one. `RuleInfo` is an entry of the registry of rules.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{src}{0, 0}{struct}{core::model}{SourceConfig}
      \+ exclude: Vec<String> \\
      \+ test\_name: String \\
      \+ link: Option<String> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-7mm]{info}{src.south west}{struct}{core::model}{ProjectInfo}
      \+ id: String \\
      \+ name: String \\
      \+ format: u32 \\
      \+ reqman: String \\
      \+ main\_branch: Option<String> \\
      \umlops
      \+ main\_branches(): Vec<String> \\
    \end{umlclass}
    \begin{umlclass}{project}{6.4, -0.6}{struct}{core::model}{Project}
      \umlops
      \+ type\_of(prefix): Option<ArtifactType> \\
      \+ declares(prefix): bool \\
      \+ role\_of(prefix): Option<Role> \\
      \+ implementation\_prefixes(): Vec<String> \\
      \+ is\_agent\_address(address): bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{rules}{project.south west}{struct}{core::model}{RulesConfig}
      \+ defaults: String \\
      \+ title\_limit: usize \\
      \+ vague\_terms: Vec<String> \\
      \+ escape\_clauses: Vec<String> \\
      \umlops
      \+ targets(kind, source): [Role] \\
      \+ allows(kind, source, target): bool \\
    \end{umlclass}
    \begin{umlclass}{agents}{13.2, 0}{struct}{core::model}{AgentsConfig}
      \+ addresses: Vec<String> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-7mm]{type}{agents.south west}{struct}{core::model}{ArtifactType}
      \+ prefix: String \\
      \+ stereotype: String \\
      \+ description: String \\
      \+ terminal: bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{role}{type.south west}{enum}{core::model}{Role}
      Requirement \\
      UseCase \\
      Decision \\
      Design \\
      TestCase \\
      Implementation \\
      \umlops
      \+ name(): str \\
      \+ article(): str \\
    \end{umlclass}
    \begin{umlclass}[yshift=-7mm]{over}{info.south west}{struct}{core::model}{RuleOverride}
      \+ on: Option<bool> \\
      \+ blocking: Option<bool> \\
    \end{umlclass}
    \umlhas{project}{left=24mm}{info}{project}
    \umlhas{project}{left=7mm}{src}{source}
    \umlhas{project}{right=4mm}{agents}{agents}
    \umlhas{project}{right=21mm}{type}{types *}
    \umlhas{project}{down=24mm}{rules}{rules}
    \umlhas{type}{down=14mm}{role}{role}
    \umlhas{rules}{right=20mm}{role}{roles *}
    \umlhas{rules}{left=27mm}{over}{overrides *}
    \begin{umlclass}[yshift=-9mm]{rule}{rules.south west}{struct}{core::rules}{RuleInfo}
      \+ id: str \\
      \+ on: bool \\
      \+ blocking: bool \\
      \+ summary: str \\
      \+ explanation: str \\
      \+ fix: str \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-7mm]{rkind}{over.south west}{enum}{core::rules}{RuleKind}
      Format \\
      Model \\
      Coverage \\
      Relationship \\
      Writing \\
      History \\
      Code \\
      Records \\
      Open \\
    \end{umlclass}
    \begin{umlclass}[yshift=-7mm]{rsec}{role.south west}{enum}{core::rules}{ReportSection}
      Unmet \\
      Unaccounted \\
      Orphans \\
      Open \\
      Breaches \\
    \end{umlclass}
    \umlhas{rule}{left=20mm}{rkind}{kind}
    \umlhas{rule}{right=24mm}{rsec}{section}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the project file and the registry of rules.}
  \label{fig:built-project}
\end{figure}
```

*Figure: Classes: the project file and the registry of rules.*

**The checks.** [The function `check()`](as-built.the-core-library.md) takes a state with the citations of the code and the open suspect marks, and gives a `Report`. Each breach is a `Diagnostic`. Its fingerprint tells which breach it is, in whatever words the message puts it. By fingerprints, `brought_in()` tells the breaches of a change from those that were there before, which it looks for also under the versions and the keys that the change gives to artifacts ([FDS-CHECK.CICHECK-03](../artifacts/FDS/CHECK.CICHECK.md)).

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{input}{0, 0}{struct}{core::check}{Input}
      \+ state: State \\
      \+ label: String \\
      \+ format: [Diagnostic] \\
      \+ citations: [Citation] \\
      \+ marks: Option<[Mark]> \\
    \end{umlclass}
    \begin{umlclass}{check}{5.6, 0}{module}{core}{check}
      \+ check(input): Report \\
      \+ compare(base, head, facts) \\
      \+ brought\_in(base, head) \\
      \+ derivation\_cycles(state) \\
      \+ misses\_ears(statement) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{facts}{11.6, 0}{struct}{core::check}{ChangeFacts}
      \+ renamed: Vec<(String, String)> \\
      \+ altered\_records: Vec<String> \\
      \+ agent: Option<String> \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{report}{check.south west}{struct}{core::check}{Report}
      \+ state: String \\
      \+ suspects: bool \\
      \umlops
      \+ section(s) \\
      \+ has\_blocking(): bool \\
      \+ render\_text(): String \\
    \end{umlclass}
    \begin{umlclass}{counts}{0, 0 |- report.north west}{struct}{core::check}{Counts}
      \+ artifacts: usize \\
      \+ relationships: usize \\
      \+ obligations: usize \\
      \+ unmet: usize \\
      \+ breaches: usize \\
      \+ blocking: usize \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{diag}{11.6, 0 |- report.north west}{struct}{core::check}{Diagnostic}
      \+ rule: String \\
      \+ blocking: bool \\
      \+ words: String \\
      \+ message: String \\
      \+ related: Vec<String> \\
      \+ fingerprint: String \\
      \umlops
      \+ section(): ReportSection \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{place}{diag.south west}{enum}{core::check}{Place}
      Artifact \{ id: String, file: String, line: Option<u32> \} \\
      Section \{ name: String, file: String, line: Option<u32> \} \\
      SpecFile \{ file: String, line: Option<u32> \} \\
      File \{ file: String, line: Option<u32> \} \\
      Project \\
      \umlops
      \+ anchor(): String \\
      \+ display(): String \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{planned}{5.6, 0 |- place.north west}{struct}{core::check}{Planned}
      \+ id: String \\
    \end{umlclass}
    \begin{umlclass}{expect}{0, 0 |- place.north west}{struct}{core::check}{Expectation}
      \+ source: String \\
      \+ kind: String \\
      \+ note: Option<String> \\
    \end{umlclass}
    \umluses{check}{left=14mm}{input}{takes}
    \umluses{check}{down=16mm}{report}{gives}
    \umluses{check}{right=12mm}{facts}{takes}
    \umlhas{report}{right=13mm}{diag}{diagnostics *}
    \umlhas{report}{left=13mm}{counts}{counts}
    \umlhas{report}{down=14mm}{planned}{plan *}
    \umlhas{planned}{left=7mm}{expect}{expected\_by *}
    \umlhas{diag}{down=18mm}{place}{place}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: a check and its report.}
  \label{fig:built-checks}
\end{figure}
```

*Figure: Classes: a check and its report.*

**What follows a change.** [Three modules](as-built.the-core-library.md) work out what a change brings about: `marks` which artifacts become suspect, and which reviews settle that; `edits` which versions go up, and which references follow; and `impact` what a change reaches, with the citations in the code. To `edits`, an artifact is the one of the base that has its key or one of its former keys (`earlier()`). `Renames` holds the keys that changed from the base to the head, and `altered()` reads the texts through it, so that neither a rename nor the references that follow it alter anything. `unrecorded()` finds the renames made by hand that kept no former key ([FDS-EDIT.RENAME-02](../artifacts/FDS/EDIT.RENAME.md)).

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{marks}{0, 0}{module}{core}{marks}
      \+ alterations(before, after) \\
      \+ open\_marks(marks, reviews, approvals, now) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{mark}{marks.south west}{struct}{core::marks}{Mark}
      \+ dependent: Key \\
      \+ position: usize \\
      \umlops
      \+ alteration\_label(): String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{change}{mark.south west}{struct}{core::marks}{ChangeSetRef}
      \+ id: String \\
      \+ time: String \\
      \+ author: String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{wait}{change.south west}{struct}{core::marks}{Waiting}
      \+ review: String \\
      \+ dependent: String \\
      \+ answers: String \\
      \+ verdict: String \\
      \+ agent: String \\
    \end{umlclass}
    \begin{umlclass}{akind}{6.8, 0}{enum}{core::marks}{AlterationKind}
      Altered \\
      Removed \\
      Deprecated \\
    \end{umlclass}
    \begin{umlclass}{alt}{6.8, 0 |- mark.north west}{struct}{core::marks}{Alteration}
      \+ before: Ident \\
      \+ after: Option<Ident> \\
      \umlops
      \+ answered\_by(): Ident \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{review}{alt.south west}{struct}{core::records}{Review}
      \+ id: String \\
      \+ dependent: Ident \\
      \+ answers: Ident \\
      \+ verdict: String \\
      \+ reviewer: String \\
      \+ time: String \\
      \+ agent: Option<String> \\
      \umlops
      \+ from\_record(r) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-7mm]{approval}{review.south west}{struct}{core::records}{Approval}
      \+ id: String \\
      \+ follows: String \\
      \+ approver: String \\
      \+ time: String \\
      \umlops
      \+ from\_record(r) \\
    \end{umlclass}
    \begin{umlclass}{edits}{11.6, 0}{module}{core}{edits}
      \+ versions(base, head) \\
      \+ generate(base, head) \\
      \+ earlier(base, head, a) \\
      \+ altered(before, after, renames) \\
      \+ unrecorded(base, head) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{edit}{edits.south west}{enum}{core::edits}{GeneratedEdit}
      Version \{ from: Ident, to: Ident \} \\
      Reference \{ file: String, from: Ident, to: Ident \} \\
    \end{umlclass}
    \begin{umlclass}[yshift=-7mm]{impact}{edit.south west}{module}{core}{impact}
      \+ impact(state, altered, depth, citations) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{reached}{impact.south west}{struct}{core::impact}{Reached}
      \+ id: String \\
      \+ title: String \\
      \+ depth: u32 \\
      \+ chain: Vec<String> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{cite}{reached.south west}{struct}{core::cite}{Citation}
      \+ file: String \\
      \+ line: u32 \\
      \+ kind: CiteKind \\
      \+ cited: Ident \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{info}{cite.south west}{struct}{core::cite}{MarkerInfo}
      \+ id: Ident \\
      \+ rel: RelKind \\
      \+ note: Option<String> \\
    \end{umlclass}
    \umluses{marks}{down=18mm}{mark}{gives}
    \umlhas{mark}{right=10mm}{alt}{alteration}
    \umlhas{alt}{up=14mm}{akind}{kind}
    \umlhas{mark}{down=14mm}{change}{change\_set}
    \umluses{edits}{down=15mm}{edit}{gives}
    \umluses{impact}{down=15mm}{reached}{gives}
    \umlhas{reached}{down=12mm}{cite}{citations *}
    \umlhas{cite}{down=12mm}{info}{marker 0..1}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: suspect marks, versions and impact.}
  \label{fig:built-changes}
\end{figure}
```

*Figure: Classes: suspect marks, versions and impact.*

**Texts as HTML.** The function `markdown_to_html()` of `core::render` renders the Markdown of a body or of a section's text, for the editor and for `reqman publish`. It hands each formula to the function `html()` of `core::math`, which reads it as TeX does and writes it as MathML ([FDS-VIEW.FORMULA-01](../artifacts/FDS/VIEW.FORMULA.md)): `10^38` is a power of 3, followed by an 8. A formula that holds what the module does not know, such as a macro of the project's, comes back as it is written, in a `code` element whose tip names what it holds. `markdown_to_text()` writes the same formula as a line, `1.7 × 10^38`, with `text()` of `core::math`, for search and for the messages of the checks.

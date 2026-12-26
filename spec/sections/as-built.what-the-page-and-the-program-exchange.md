---
title: What the Page and the Program Exchange
---

The types of `reqman-api` are what the two say to each other, as JSON. Only the PDF goes to the page as the file that it is. When it opens, the page asks for [the specification](as-built.what-the-page-and-the-program-exchange.md): every artifact with its relationships, its obligations and its breaches, and its text to search in. Every two seconds it asks for `Now`, and for the specification again once the revision in it has changed. Both name the `Pdf`, since that comes, grows old and goes without a new revision, and the [`Build`](as-built.the-editor-s-program.md) of it that somebody requested last. The `Base` of the specification names the two sides of the changes: the main line at the commit where the work left it, and the branch or the commit checked out, with the commits of each since then. Where the specification lies in no Git repository, or Git lacks files of its base, `read_only` says so and what to do about it, and the page offers no edit ([FDS-ARCH.NOREPO-02](../artifacts/FDS/ARCH.NOREPO.md)). In the desktop client, `desktop` lists the specifications opened lately, each by its title and the path of its main file, for the menu of the project; the page answers with an `Ask`, which goes to the window and not to the server. A browser, and anybody signed in, receive none ([FDS-EDIT.SWITCH-02](../artifacts/FDS/EDIT.SWITCH.md)). `skills` lists the other releases of reqman that the skills for agents in the repository come from, for the same menu, and is there for the machine's own user alone ([FDS-AGENT.SKILLINSTALL-01](../artifacts/FDS/AGENT.SKILLINSTALL.md)). `packages` names those that the main file loads, from which the page knows the diagrams that an author can insert ([FDS-EDIT.INSERT-01](../artifacts/FDS/EDIT.INSERT.md)), and `help` lists the pages of the help.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{spec}{5.8, 0}{struct}{api}{Spec}
      \+ revision: u64 \\
      \+ title: String \\
      \+ main: String \\
      \+ root: String \\
      \+ base: Option<Base> \\
      \+ trouble: Option<String> \\
      \+ read\_only: Option<String> \\
      \+ statuses: Vec<String> \\
      \+ stereotypes: Vec<String> \\
      \+ packages: Vec<String> \\
      \+ title\_limit: usize \\
      \+ removed: Vec<Named> \\
      \+ problems: Vec<Problem> \\
      \+ undo: Option<String> \\
      \+ redo: Option<String> \\
      \+ build: Option<Build> \\
      \+ desktop: Option<Desktop> \\
      \+ skills: Option<Vec<String>> \\
      \+ help: Help \\
    \end{umlclass}
    \begin{umlclass}{pdf}{5.8, 2.7}{struct}{api}{Pdf}
      \+ name: String \\
      \+ built: u64 \\
    \end{umlclass}
    \begin{umlclass}{pdfstate}{12, 2.7}{enum}{api}{PdfState}
      Current \\
      Behind \\
      Unfinished \\
    \end{umlclass}
    \begin{umlclass}{now}{0, 0}{struct}{api}{Now}
      \+ revision: u64 \\
      \+ build: Option<Build> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-7mm]{user}{now.south west}{struct}{api}{User}
      \+ name: String \\
      \+ role: String \\
      \+ writes: bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-4mm]{type}{user.south west}{struct}{api}{TypeInfo}
      \+ prefix: String \\
      \+ name: String \\
      \+ description: String \\
      \+ stereotype: String \\
      \+ role: String \\
      \+ terminal: bool \\
    \end{umlclass}
    \begin{umlclass}{kind}{12, 0}{struct}{api}{KindInfo}
      \+ name: String \\
      \+ outgoing: String \\
      \+ incoming: String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{section}{kind.south west}{struct}{api}{SectionInfo}
      \+ name: String \\
      \+ title: String \\
      \+ depth: usize \\
      \+ artifacts: Vec<String> \\
      \+ prose: bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{artifact}{spec.south west}{struct}{api}{Artifact}
      \+ key: String \\
      \+ id: String \\
      \+ prefix: String \\
      \+ domain: String \\
      \+ title: String \\
      \+ status: String \\
      \+ stereotype: String \\
      \+ section: String \\
      \+ file: String \\
      \+ line: u32 \\
      \+ terminal: Option<String> \\
      \+ text: String \\
      \+ affected\_by: Vec<String> \\
      \+ citations: usize \\
      \+ formerly: Vec<String> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-4mm]{link}{type.south west}{struct}{api}{Link}
      \+ kind: String \\
      \+ to: String \\
      \+ id: String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{ob}{link.south west}{struct}{api}{Obligation}
      \+ kind: String \\
      \+ target: String \\
      \+ of\_type: bool \\
      \+ note: Option<String> \\
      \+ met: bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{base}{ob.south west}{struct}{api}{Base}
      \+ line: Option<String> \\
      \+ at: String \\
      \+ branch: Option<String> \\
      \+ head: String \\
      \+ ahead: usize \\
      \+ behind: usize \\
      \umlops
      \+ label(): String \\
      \+ work(): String \\
    \end{umlclass}
    \begin{umlclass}{problem}{12, 0 |- artifact.north west}{struct}{api}{Problem}
      \+ rule: String \\
      \+ summary: String \\
      \+ field: Field \\
      \+ message: String \\
      \+ difference: String \\
      \+ span: Option<(usize, usize)> \\
      \+ place: String \\
      \+ new: bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{change}{artifact.south west}{enum}{api}{Change}
      None \\
      New \\
      Altered \\
      Edited \\
    \end{umlclass}
    \begin{umlclass}{severity}{11, 0 |- change.north west}{enum}{api}{Severity}
      Error \\
      Blocking \\
      Breach \\
      Open \\
    \end{umlclass}
    \begin{umlclass}{spot}{13.4, 0 |- change.north west}{enum}{api}{Spot}
      Here \\
      Artifact(String) \\
      Section(String) \\
      File(String, Option<u32>) \\
    \end{umlclass}
    \umlhas{now}{down=10mm}{user}{user 0..1}
    \umlhas[pos=0.75]{now.north}{|-}{pdf.west}{pdf 0..1}
    \umlhas{spec}{up=10mm}{pdf}{pdf 0..1}
    \umlhas{pdf}{right=8mm}{pdfstate}{state}
    \umlhas{spec}{left=32mm}{user}{user 0..1}
    \umlhas{spec}{left=51mm}{type}{types *}
    \umlhas{spec}{right=10mm}{kind}{kinds *}
    \umlhas{spec}{right=40mm}{section}{sections *}
    \umlhas{spec}{down=19mm}{artifact}{artifacts *}
    \umlhas{artifact}{left=15mm}{link}{links *}
    \umlhas{artifact}{left=40mm}{ob}{obligations *}
    \umlhas{artifact}{right=19mm}{problem}{problems *}
    \umlhas{artifact}{down=9mm}{change}{change}
    \umlhas{problem}{down=4mm}{severity}{severity}
    \umlhas{problem}{down=28mm}{spot}{spot}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the specification, as the page receives it.}
  \label{fig:built-api-spec}
\end{figure}
```

*Figure: Classes: the specification, as the page receives it.*

It asks for a [`Document`](as-built.what-the-page-and-the-program-exchange.md) when the user opens an artifact, and sends a `Draft` to have it checked, and a `Save` to have it written. The `stamp` tells the state of the artifact that the edit started from. A `Refusal` holds the artifact as it is now, where that has changed. A `Place` is where a new artifact, or one that moves, is to stand: beside another, or at the end of a section's text.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{refusal}{0, 0}{struct}{api}{Refusal}
      \+ message: String \\
      \+ signed\_out: bool \\
    \end{umlclass}
    \begin{umlclass}{save}{0, -4.2}{struct}{api}{Save}
      \+ stamp: String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{delete}{save.south west}{struct}{api}{Delete}
      \+ key: String \\
      \+ stamp: String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{move}{delete.south west}{struct}{api}{Move}
      \+ key: String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{saved}{move.south west}{struct}{api}{Saved}
      \+ spec: Spec \\
      \+ key: Option<String> \\
      \+ section: Option<String> \\
      \+ renamed: Vec<(String, String)> \\
      \+ message: String \\
      \+ undoable: bool \\
    \end{umlclass}
    \begin{umlclass}{doc}{5.6, 0}{struct}{api}{Document}
      \+ key: String \\
      \+ stamp: String \\
      \+ html: String \\
      \+ externals: Vec<External> \\
      \+ difference: Option<Difference> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{draft}{doc.south west}{struct}{api}{Draft}
      \+ key: Option<String> \\
      \+ prefix: String \\
      \+ subid: String \\
      \+ status: String \\
      \+ stereotype: String \\
      \+ relationships: Vec<Link> \\
      \+ terminal: Option<Words> \\
      \+ body: String \\
      \+ within: Option<Within> \\
    \end{umlclass}
    \begin{umlclass}{cite}{12, 0}{struct}{api}{Citation}
      \+ file: String \\
      \+ line: u32 \\
      \+ cited: String \\
      \+ marker: Option<String> \\
      \+ note: Option<String> \\
    \end{umlclass}
    \begin{umlclass}{words}{12, 0 |- draft.north west}{struct}{api}{Words}
      \+ text: String \\
      \+ latex: bool \\
      \umlops
      \+ plain(text): Words \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{dob}{words.south west}{struct}{api}{DraftObligation}
      \+ kind: String \\
      \+ target: String \\
      \+ of\_type: bool \\
      \+ note: Words \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{place}{draft.south west}{enum}{api}{Place}
      Before(String) \\
      After(String) \\
      In(String) \\
    \end{umlclass}
    \begin{umlclass}{checked}{0, -13.8}{struct}{api}{Checked}
      \+ html: Option<String> \\
      \+ id: String \\
      \+ problems: Vec<Problem> \\
      \+ elsewhere: Vec<Problem> \\
      \+ settled: usize \\
      \+ references: usize \\
      \+ files: usize \\
      \umlops
      \+ saves(): bool \\
    \end{umlclass}
    \begin{umlclass}{sketch}{5.6, -13.8}{struct}{api}{Sketch}
      \+ source: String \\
      \+ line: u32 \\
    \end{umlclass}
    \begin{umlclass}{draw}{5.6, -16}{struct}{api}{Draw}
      \+ source: String \\
      \+ key: Option<String> \\
      \+ help: bool \\
    \end{umlclass}
    \begin{umlclass}{drawing}{10.2, -8.9}{enum}{api}{Drawing}
      Picture \\
      Stopped \{ message: String, line: Option<u32> \} \\
      Unable(String) \\
      Asks(String) \\
    \end{umlclass}
    \begin{umlclass}{picture}{10.2, -12}{struct}{api}{Picture}
      \+ svg: String \\
      \+ width: f64 \\
      \+ height: f64 \\
    \end{umlclass}
    \begin{umlclass}{part}{14.4, -12}{struct}{api}{Part}
      \+ line: u32 \\
      \+ x: f64 \\
      \+ y: f64 \\
      \+ width: f64 \\
      \+ height: f64 \\
    \end{umlclass}
    \umlhas{refusal}{right=8mm}{doc}{current 0..1}
    \umlhas{save}{right=6mm}{draft}{draft}
    \umlhas{doc}{down=20mm}{draft}{draft}
    \umlhas{doc}{right=14mm}{cite}{citations *}
    \umlhas{draft}{right=8mm}{words}{title}
    \umlhas{draft}{right=29mm}{dob}{obligations *}
    \umlhas{draft}{down=9mm}{place}{place 0..1}
    \umlhas{move}{right=8mm}{place}{to}
    \umlhas{checked}{right=8mm}{sketch}{sketches *}
    \umlhas{drawing}{down=9mm}{picture}{Picture}
    \umlhas{picture}{right=10mm}{part}{parts *}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: an edit and a drawing, between the page and the program.}
  \label{fig:built-api-edit}
\end{figure}
```

*Figure: Classes: an edit and a drawing, between the page and the program.*

A [`SectionText`](as-built.what-the-page-and-the-program-exchange.md) is what a section says of its own: its HTML, in which each passage has its number, and a `Document` to start an edit from, for the title and for each `Passage`. The draft of such an edit says `Within` which section it stands, and which passage it is, and uses no more than the title or the body. A passage that something else stands in, such as a list around an artifact, has no document, and so no edit. `Saved` says which sections have another name since, for a section is known by its title.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{text}{0, 0}{struct}{api}{SectionText}
      \+ name: String \\
      \+ title: String \\
      \+ html: String \\
      \+ file: String \\
      \+ line: u32 \\
      \+ heading: Document \\
    \end{umlclass}
    \begin{umlclass}{passage}{5.8, 0}{struct}{api}{Passage}
      \+ file: String \\
      \+ lines: (u32, u32) \\
    \end{umlclass}
    \begin{umlclass}{doc}{12, 0}{struct}{api}{Document}
      \dots \\
    \end{umlclass}
    \begin{umlclass}{draft}{12, -2.4}{struct}{api}{Draft}
      \dots \\
    \end{umlclass}
    \begin{umlclass}{within}{5.8, -2.4}{struct}{api}{Within}
      \+ section: String \\
      \+ passage: Option<usize> \\
    \end{umlclass}
    \umlhas{text}{right=8mm}{passage}{passages *}
    \umlhas{passage}{right=8mm}{doc}{document 0..1}
    \umlhas{doc}{down=8mm}{draft}{draft}
    \umlhas{draft}{left=8mm}{within}{within 0..1}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: a section's own text, between the page and the program.}
  \label{fig:built-api-section}
\end{figure}
```

*Figure: Classes: a section's own text, between the page and the program.*

For the skills for coding agents, the page asks for [each `SkillPlace`](as-built.what-the-page-and-the-program-exchange.md): a directory of the repository where agents look for them, or where some of reqman's lie. A `PutSkills` has the skills installed or updated in one, and `SkillsPut` tells what came of that, as the command does. The module `skills` of the editor puts both into words of [`Skills`](as-built.the-commands-and-the-agents-server.md), which does the work. The server answers neither to anybody signed in ([FDS-AGENT.SKILLINSTALL-01](../artifacts/FDS/AGENT.SKILLINSTALL.md)).

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{skills}{0, 0}{module}{editor}{skills}
      \+ there(repo) \\
      \+ put(repo, wish) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{wish}{skills.south west}{struct}{api}{PutSkills}
      \+ dir: String \\
      \+ update: bool \\
    \end{umlclass}
    \begin{umlclass}{place}{5.2, 0.7}{struct}{api}{SkillPlace}
      \+ dir: String \\
    \end{umlclass}
    \begin{umlclass}[anchor=south west]{agent}{3.9, 1.6}{struct}{api}{SkillAgent}
      \+ title: String \\
      \+ used: bool \\
    \end{umlclass}
    \begin{umlclass}[anchor=south west]{state}{6.4, 1.6}{enum}{api}{SkillState}
      None \\
      Current \\
      Lacks(Vec<String>) \\
      Behind(String) \\
      Ahead(String) \\
    \end{umlclass}
    \begin{umlclass}{done}{10.2, 0.7}{struct}{api}{SkillsPut}
      \+ wrote: Vec<String> \\
      \+ removed: Vec<String> \\
      \+ left: Vec<(String, String)> \\
      \+ ignored: bool \\
      \+ stopped: Option<String> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{kept}{done.south west}{struct}{api}{KeptLines}
      \+ file: String \\
      \+ line: usize \\
      \+ lines: usize \\
      \+ theirs: String \\
    \end{umlclass}
    \umluses{skills}{right=4mm}{place}{there()}
    \umluses{skills}{right=13mm}{done}{put()}
    \umluses{skills}{down=8mm}{wish}{put()}
    \umlhas{place}{up=5mm}{agent}{agents *}
    \umlhas[swap]{place}{up=15mm}{state}{state}
    \umlhas{done}{left=7mm}{place}{now *}
    \umlhas{done}{down=8mm}{kept}{kept *}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the skills for coding agents, between the page and the
  program.}
  \label{fig:built-api-skills}
\end{figure}
```

*Figure: Classes: the skills for coding agents, between the page and the program.*

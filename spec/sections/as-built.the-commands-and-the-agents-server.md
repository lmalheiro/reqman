---
title: The Commands and the Agents' Server
---

**Where a specification lies.** The editor and the program `reqman` find and read a specification through one module, `ops::sources`, so that both see the same one. A [`Site`](as-built.the-commands-and-the-agents-server.md) is its main file, the one that the user named or the nearest to the root of the repository, with that repository. A `Config` is its project file, with the defaults for what that leaves out, and has the sources imported. A `Revision` has the files as a commit holds them: `ahead()` reads many of them in one run of Git.

For the commands, one reading of a specification is a `Reading`: its state, and what is wrong with the files themselves. Its `Sources` know the file and the line of each artifact and of each section. By these, `settle()` gives every breach its place in the sources ([FDS-INTEROP.READ-01](../artifacts/FDS/INTEROP.READ.md)), and `fixed()` writes there what `Successors` says: the versions and the references that a change lacks ([FRE-INTEROP.FIXUP-01](../artifacts/FRE/INTEROP.FIXUP.md)). The commands take a copy in Markdown too, as `reqman import` writes one: where the user names it, starts in its directory, or has nothing else (`Form`). A `Reading` of that has no `Sources`, and the places are the files of the copy.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{site}{0, 0}{struct}{ops::sources}{Site}
      \+ root: PathBuf \\
      \+ main: String \\
      \+ others: Vec<PathBuf> \\
      \dots \\
      \umlops
      \+ find(start, main) \\
      \+ around(start) \\
    \end{umlclass}
    \begin{umlclass}{sources}{5.6, 0}{module}{ops}{sources}
      \+ main\_file(start, main) \\
      \+ holds\_none(dir): bool \\
      \+ list(repo, root) \\
      \+ text\_of(root, path) \\
      \+ put(root, from, to) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{revision}{11.4, 0}{struct}{ops::sources}{Revision}
      \dots \\
      \umlops
      \+ of(repo, name) \\
      \+ paths() \\
      \+ holds(path): bool \\
      \+ ahead(wanted) \\
      \+ read(path) \\
      \+ lacking(): Option<String> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-10mm]{config}{revision.south west}{struct}{ops::sources}{Config}
      \+ file: String \\
      \+ text: Option<String> \\
      \+ converted: String \\
      \dots \\
      \umlops
      \+ read(root, main, files) \\
      \+ at(revision, main) \\
      \+ import(main, read, keep\_labels) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{form}{0, 0 |- config.north west}{enum}{ops}{Form}
      Latex(String) \\
      Markdown(String) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-10mm]{held}{config.south west}{struct}{ops::reading}{Sources}
      \+ main: String \\
      \+ files: Files \\
      \- artifacts: BTreeMap<Key, Place> \\
      \- sections: BTreeMap<String, Place> \\
      \umlops
      \~ fixed(successors) \\
      \~ with(changed, keep\_labels) \\
      \~ record(kind, id): String \\
    \end{umlclass}
    \begin{umlclass}{ws}{0, 0 |- held.north west}{struct}{ops}{Workspace}
      \dots \\
    \end{umlclass}
    \begin{umlclass}{reading}{5.6, 0 |- held.north west}{struct}{ops::reading}{Reading}
      \+ state: State \\
      \+ problems: Vec<Diagnostic> \\
      \umlops
      \~ of\_latex(\dots) \\
      \~ holds(file): bool \\
      \~ settle(diagnostics) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-10mm]{successors}{held.south west}{struct}{core::edits}{Successors}
      \dots \\
      \umlops
      \+ between(base, head) \\
      \+ versions() \\
      \+ of(id): Option<Ident> \\
    \end{umlclass}
    \umluses{sources}{left=12mm}{site}{main\_file()}
    \umluses{revision}{down=12mm}{config}{at()}
    \umlhas{ws}{up=8mm}{form}{form}
    \umluses{ws}{right=8mm}{reading}{load()}
    \umlhas{reading}{right=8mm}{held}{sources 0..1}
    \umlhas{held}{up=12mm}{config}{config}
    \umluses{held}{down=12mm}{successors}{fixed()}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: a specification as it lies on the machine, and as the
  commands read it.}
  \label{fig:built-site}
\end{figure}
```

*Figure: Classes: a specification as it lies on the machine, and as the commands read it.*

**The operations.** [A `Workspace`](as-built.the-commands-and-the-agents-server.md) is a specification with its repository, and its methods are the operations. The commands (`Cmd`) and the tools for agents (`Tool`) call the same methods, and print the same Markdown. A `Repo` runs `git` for each question about the history, and always through `reading()` of `reqman-git`, whose settings keep Git from starting a program that the repository names ([FDS-INTEROP.GITREAD-02](../artifacts/FDS/INTEROP.GITREAD.md)). It is `working_files()`, and not Git, that goes through the directories of the working copy, and `changes()` that compares two revisions, or the files as they stand with one.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{cli}{0, 0}{struct}{cli}{Cli}
      \- spec: Option<PathBuf> \\
      \- dir: PathBuf \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{cmd}{cli.south west}{enum}{cli}{Cmd}
      Import \{ \dots \} \\
      Check \{ \dots \} \\
      Fix \{ \dots \} \\
      Show \{ \dots \} \\
      Search \{ \dots \} \\
      Overview \\
      Impact \{ \dots \} \\
      Suspects \\
      Review \{ \dots \} \\
      Approve \{ \dots \} \\
      Citations \{ \dots \} \\
      Rules \{ \dots \} \\
      History \{ \dots \} \\
      Diff \{ \dots \} \\
      Digest \{ \dots \} \\
      Publish \{ \dots \} \\
      Mcp \\
      Skills \{ \dots \} \\
    \end{umlclass}
    \begin{umlclass}{ws}{6.4, 0}{struct}{ops}{Workspace}
      \+ root: PathBuf \\
      \+ form: Form \\
      \+ others: Vec<String> \\
      \- lacking: String \\
      \umlops
      \+ open(start, spec) \\
      \+ load() \\
      \+ load\_at(rev) \\
      \+ compared(rev) \\
      \+ citations(read, rev) \\
      \+ marks(now) \\
      \+ reviewed(now) \\
      \+ history(key, now) \\
      \+ main\_ref(state) \\
      \+ check(rev) \\
      \+ check\_change(base, head, any\_release) \\
      \+ fix(base, dry\_run) \\
      \+ record(now, kind, id, fields) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[xshift=9mm, yshift=-9mm]{cc}{ws.south west}{struct}{ops}{ChangeCheck}
      \+ base: Option<Report> \\
      \+ head: Report \\
      \+ compared: Vec<Diagnostic> \\
      \+ brought\_in: Vec<Diagnostic> \\
      \umlops
      \+ fails(): bool \\
    \end{umlclass}
    \begin{umlclass}[xshift=-9mm, yshift=-9mm]{version}{cc.south west}{struct}{ops}{Version}
      \+ id: Ident \\
      \+ title: String \\
      \+ body: String \\
      \+ status: String \\
      \+ commit: Commit \\
    \end{umlclass}
    \begin{umlclass}{repo}{13.4, 0}{struct}{git}{Repo}
      \+ root: PathBuf \\
      \umlops
      \+ discover(start) \\
      \+ merge\_base(a, b) \\
      \+ tree(rev) \\
      \+ contents(ids) \\
      \+ dir\_at(rev, dir) \\
      \+ commits(range) \\
      \+ changes(base, head, dir) \\
      \+ first\_parent\_log(rev, paths) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[xshift=9mm, yshift=-9mm]{commit}{repo.south west}{struct}{git}{Commit}
      \+ id: String \\
      \+ parent: Option<String> \\
      \+ author: String \\
      \+ email: String \\
      \+ time: String \\
      \+ message: String \\
      \umlops
      \+ coauthors() \\
    \end{umlclass}
    \begin{umlclass}[xshift=-9mm, yshift=-9mm]{change}{commit.south west}{struct}{git}{Change}
      \+ status: char \\
      \+ path: String \\
      \+ old\_path: Option<String> \\
    \end{umlclass}
    \begin{umlclass}{mcp}{0, -16.4}{module}{mcp}{mcp}
      \+ serve(ws, input, output) \\
      \+ call(ws, name, args) \\
    \end{umlclass}
    \begin{umlclass}{tool}{5.2, -16.4}{struct}{mcp}{Tool}
      \- name: str \\
      \- group: str \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{publish}{9.6, -16.4}{module}{publish}{publish}
      \+ document(\dots) \\
      \+ diagram(state, a) \\
      \+ print\_pdf(\dots) \\
    \end{umlclass}
    \begin{umlclass}{code}{14.6, -16.4}{module}{code}{code}
      \+ scan(\dots) \\
      \+ excluded(\dots) \\
      \dots \\
    \end{umlclass}
    \umlhas{cli}{down=11mm}{cmd}{command}
    \umluses{cli}{right=8mm}{ws}{opens}
    \umlhas{ws}{right=21mm}{repo}{repo 0..1}
    \umluses{ws}{down=14mm}{cc}{check\_change()}
    \umluses[pos=0.88]{ws}{down=4mm}{version}{history()}
    \umluses{repo}{down=14mm}{commit}{commits()}
    \umluses[pos=0.9]{repo}{down=4mm}{change}{changes()}
    \umluses{mcp}{right=8mm}{tool}{offers}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the commands, the agents' server, and the operations.}
  \label{fig:built-commands}
\end{figure}
```

*Figure: Classes: the commands, the agents' server, and the operations.*

**A change.** [The check of a change](as-built.the-commands-and-the-agents-server.md) is what continuous integration runs for each pull request. It checks the specification with the change and without it, and compares the two states: a text that changed under the same version is a breach of the change itself. It fails if a blocking breach is new.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{sequencediagram}
    \umlsequence
    \newinst{cli}{reqman}
    \newinst[4.2]{ws}{Workspace}
    \newinst[4.6]{reading}{Reading}
    \newinst[0.4]{repo}{Repo}
    \newinst[0.4]{code}{code}
    \newinst[0.4]{check}{core::check}
    \begin{call}{cli}{check\_change(base, head, any\_release)}{ws}{ChangeCheck}
      \begin{sdblock}{loop}{[for the working copy, then for the base]}
        \begin{call}{ws}{read(\dots), or read\_at(\dots)}{ws}{the specification as it is there}
        \end{call}
        \postlevel
        \begin{call}{ws}{scan(files, spec\_dir, state)}{code}{the citations in the code}
        \end{call}
        \begin{call}{ws}{reviewed(now)}{ws}{the open suspect marks, if anybody reviews}
        \end{call}
        \postlevel
        \begin{call}{ws}{check(input)}{check}{Report}
        \end{call}
        \begin{call}{ws}{settle(diagnostics)}{reading}{the file and the line of each breach}
        \end{call}
      \end{sdblock}
      \begin{call}{ws}{changes(base, head, dir), commits(range)}{repo}{ChangeFacts}
      \end{call}
      \begin{call}{ws}{compare(base, head, facts)}{check}{the breaches of the change itself}
      \end{call}
      \begin{call}{ws}{brought\_in(base, head)}{check}{the breaches that the base does not have}
      \end{call}
    \end{call}
  \end{sequencediagram}
  \end{adjustbox}
  \caption{Sequence: continuous integration checks a change.}
  \label{fig:built-seq-change}
\end{figure}
```

*Figure: Sequence: continuous integration checks a change.*

**The skills for agents.** [A `Release`](as-built.the-commands-and-the-agents-server.md) holds the skills that one release of reqman brought, whose texts the program takes in when it is built ([SDS-AGENT.SKILLS-01](../artifacts/SDS/AGENT.SKILLS.md)). `Skills` holds them against a repository: which of them lie there, and from which release. An installation and an update both answer with a `Plan`, in which every file to write or to take away is settled before the first is written. `carry_out()` does so, and gives the `Outcome`, which `reqman skills` prints: the files, what stayed as it was and why, and the lines that the project keeps although the release has others (`Kept`). The page of the editor shows the same to the user of the machine. Where the project, the release that a skill names and the new one have three different texts, `merge()` has Git merge them, in a directory outside of every repository ([FDS-AGENT.SKILLINSTALL-01](../artifacts/FDS/AGENT.SKILLINSTALL.md)).

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{agent}{0, 0}{struct}{ops::skills}{Agent}
      \+ name: str \\
      \+ title: str \\
      \+ dir: str \\
      \- traces: [str] \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{place}{agent.south west}{struct}{ops::skills}{Place}
      \+ dir: String \\
      \+ holds: Vec<(String, Vec<String>)> \\
    \end{umlclass}
    \begin{umlclass}{skills}{6.6, 0}{struct}{ops::skills}{Skills}
      \- root: Path \\
      \umlops
      \+ new(root) \\
      \+ latest(): Release \\
      \+ agents(): Vec<Agent> \\
      \+ suggested(): Vec<String> \\
      \+ named(start, place) \\
      \+ installed(listed): Vec<Installed> \\
      \+ places(installed): Vec<Place> \\
      \+ aged(installed): Vec<Aged> \\
      \+ install(dirs) \\
      \+ update(dirs) \\
      \+ ignored(wrote, listed) \\
      \- merged(now, base, new) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{release}{13.4, 0}{struct}{ops::skills}{Release}
      \+ version: String \\
      \+ skills: BTreeMap<String, Texts> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{installed}{release.south west}{struct}{ops::skills}{Installed}
      \+ dir: String \\
      \+ name: String \\
      \+ release: String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{aged}{installed.south west}{struct}{ops::skills}{Aged}
      \+ release: String \\
      \+ later: bool \\
      \+ dirs: Vec<String> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-17mm]{plan}{skills.south west}{struct}{ops::skills}{Plan}
      \- steps: Vec<Step> \\
      \umlops
      \+ is\_empty(): bool \\
      \+ carry\_out() \\
    \end{umlclass}
    \begin{umlclass}{outcome}{0, 0 |- plan.north west}{struct}{ops::skills}{Outcome}
      \+ wrote: Vec<String> \\
      \+ removed: Vec<String> \\
      \+ left: Vec<(String, String)> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{kept}{outcome.south west}{struct}{ops::skills}{Kept}
      \+ file: String \\
      \+ line: usize \\
      \+ lines: usize \\
      \+ theirs: String \\
    \end{umlclass}
    \begin{umlclass}{merge}{10.4, 0 |- plan.north west}{module}{git}{merge}
      \+ merge(ours, base, theirs) \\
    \end{umlclass}
    \begin{umlclass}{merged}{15.6, 0 |- plan.north west}{struct}{git::merge}{Merged}
      \+ text: String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{clash}{merged.south west}{struct}{git::merge}{Clash}
      \+ line: usize \\
      \+ lines: usize \\
      \+ theirs: String \\
    \end{umlclass}
    \umluses{skills}{left=36mm}{place}{places()}
    \umlhas{place}{up=10mm}{agent}{agents *}
    \umlhas{skills}{right=8mm}{release}{carried *}
    \umluses{skills}{right=26mm}{installed}{installed()}
    \umluses{skills}{right=50mm}{aged}{aged()}
    \umluses{skills}{down=10mm}{plan}{install()}
    \umluses{skills}{down=42mm}{merge}{merged()}
    \umlhas{plan}{left=8mm}{outcome}{outcome}
    \umlhas{outcome}{down=10mm}{kept}{kept *}
    \umluses{merge}{right=8mm}{merged}{}
    \umlhas{merged}{down=10mm}{clash}{clashes *}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the skills for coding agents, and how they come into a
  repository.}
  \label{fig:built-skills}
\end{figure}
```

*Figure: Classes: the skills for coding agents, and how they come into a repository.*

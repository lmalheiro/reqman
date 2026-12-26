---
title: The Commands and the Agents' Server
---

The program `reqman` reads a specification from its Markdown copy ([see below](as-built.departures-from-the-design.md)), in the working copy or at any commit. [A `Workspace`](as-built.the-commands-and-the-agents-server.md) is that specification with its repository, and its methods are the operations. The commands (`Cmd`) and the tools for agents (`Tool`) call the same methods, and print the same Markdown. A `Repo` runs `git` for each question about the history, and always through `reading()`, whose settings keep Git from starting a program that the repository names ([FDS-INTEROP.GITREAD-02](../artifacts/FDS/INTEROP.GITREAD.md)). It is `working_files()`, and not Git, that goes through the directories of the working copy, and `changes()` that compares two revisions, or the files as they stand with one.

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
    \end{umlclass}
    \begin{umlclass}{ws}{6.4, 0}{struct}{ops}{Workspace}
      \+ root: PathBuf \\
      \+ spec\_dir: String \\
      \- lacking: String \\
      \umlops
      \+ open(start, spec) \\
      \+ load() \\
      \+ load\_at(rev) \\
      \+ citations(state, rev) \\
      \+ marks(now) \\
      \+ history(key, now) \\
      \+ main\_ref(state) \\
      \+ check(rev) \\
      \+ check\_change(base, head, any\_release) \\
      \+ write\_changed(before, after) \\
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
      \+ first\_parent\_log(rev, dir) \\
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
    \begin{umlclass}{mcp}{0, -14.4}{module}{mcp}{mcp}
      \+ serve(ws, input, output) \\
      \+ call(ws, name, args) \\
    \end{umlclass}
    \begin{umlclass}{tool}{5.2, -14.4}{struct}{mcp}{Tool}
      \- name: str \\
      \- group: str \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{publish}{9.6, -14.4}{module}{publish}{publish}
      \+ document(\dots) \\
      \+ diagram(state, a) \\
      \+ print\_pdf(\dots) \\
    \end{umlclass}
    \begin{umlclass}{code}{14.6, -14.4}{module}{code}{code}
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

[The check of a change](as-built.the-commands-and-the-agents-server.md) is what continuous integration runs for each pull request. It checks the specification with the change and without it, and compares the two states: a text that changed under the same version is a breach of the change itself. It fails if a blocking breach is new.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{sequencediagram}
    \umlsequence
    \newinst{cli}{reqman}
    \newinst[3.6]{ws}{Workspace}
    \newinst[4.0]{repo}{Repo}
    \newinst[0.5]{code}{code}
    \newinst[0.5]{check}{core::check}
    \begin{call}{cli}{check\_change(base, head, any\_release)}{ws}{ChangeCheck}
      \begin{sdblock}{loop}{[for the working copy, then for the base]}
        \begin{call}{ws}{load(), or load\_at(rev)}{ws}{the specification as it is there}
        \end{call}
        \postlevel
        \begin{call}{ws}{scan(files, spec\_dir, state)}{code}{the citations in the code}
        \end{call}
        \begin{call}{ws}{marks(now)}{ws}{the open suspect marks, from the main line}
        \end{call}
        \postlevel
        \begin{call}{ws}{check(input)}{check}{Report}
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

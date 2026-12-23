---
title: Reading and Writing the Sources
---

**Reading.** [The function `import()`](as-built.reading-and-writing-the-sources.md) follows the inputs of the main file, and gives a `State`, with what the sources hold besides it: the place of each artifact, the labels, and each construct that has no counterpart in the model (`Loss`). It gets the texts from a function that its caller passes in, so that a session can have it read files as an edit would leave them.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{options}{0, 0}{struct}{import}{Options}
      \+ project\_id: String \\
      \+ exclude: Vec<String> \\
      \+ agents: Vec<String> \\
      \+ keep\_labels: bool \\
    \end{umlclass}
    \begin{umlclass}{import}{6.4, 0}{module}{import}{import}
      \+ import(main, read, options) \\
      \+ externals\_file(main): String \\
    \end{umlclass}
    \begin{umlclass}{importer}{0, -3.6}{struct}{import}{Importer}
      \- title: String \\
      \- sections: Vec<SectionBuilder> \\
      \- artifacts: BTreeMap<Key, RawArtifact> \\
      \- warnings: Vec<String> \\
      \dots \\
      \umlops
      \- parse\_file(path): Result<(), String> \\
      \- parse\_text(text, file, base\_line) \\
      \- requirement(text, begin, file, line\_of) \\
    \end{umlclass}
    \begin{umlclass}{imported}{6.4, -3.6}{struct}{import}{Imported}
      \+ unknown: BTreeSet<String> \\
      \+ stereotypes: BTreeMap<String, String> \\
      \+ warnings: Vec<String> \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[xshift=34mm, yshift=-9mm]{place}{imported.south west}{struct}{import}{Place}
      \+ file: String \\
      \+ line: u32 \\
    \end{umlclass}
    \begin{umlclass}{state}{13.2, -2.8}{struct}{core::state}{State}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-7mm]{loss}{state.south west}{struct}{import::convert}{Loss}
      \+ place: String \\
      \+ file: String \\
      \+ line: u32 \\
      \+ construct: String \\
      \+ kept: String \\
    \end{umlclass}
    \begin{umlclass}{labels}{6.4, -9.4}{struct}{import::label}{Labels}
      \dots \\
      \umlops
      \+ holds(label): bool \\
      \+ get(label): Option<Label> \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{label}{13.2, -9.4}{struct}{import::label}{Label}
      \+ name: String \\
      \+ float: Option<Float> \\
      \umlops
      \+ words(): String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{home}{label.south west}{enum}{import::label}{Home}
      Artifact(Key) \\
      Section(String) \\
      \umlops
      \+ path(): String \\
    \end{umlclass}
    \begin{umlclass}{conv}{0, -9.4}{struct}{import::convert}{Converter}
      \+ from: String \\
      \+ mark\_captions: bool \\
      \+ linked: bool \\
      \+ losses: Vec<Loss> \\
      \+ unknown: BTreeSet<String> \\
      \dots \\
      \umlops
      \+ blocks(text, base\_line): String \\
      \+ inline(text, plain): String \\
      \dots \\
    \end{umlclass}
    \umluses{import}{left=6mm}{options}{takes}
    \umluses{import}{down=20mm}{imported}{gives}
    \umlhas{imported}{right=2mm}{state}{state}
    \umlhas{imported}{right=17mm}{loss}{losses *}
    \umlhas{imported}{down=4mm}{labels}{labels}
    \umlhas{imported}{down=45mm}{place}{artifact\_places *}
    \umlhas{label}{down=15mm}{home}{home}
    \umluses{labels}{right=10mm}{label}{get()}
    \umluses{importer}{down=22mm}{conv}{converts with}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the import of the LaTeX sources.}
  \label{fig:built-import}
\end{figure}
```

*Figure: Classes: the import of the LaTeX sources.*

**The file of external links.** The function `import()` also reads `NAME-externals.csv` beside the main file, the predecessor's file of the links between artifacts and what the repository does not hold ([FDS-INTEROP.EXTERNALS-01](../artifacts/FDS/INTEROP.EXTERNALS.md)). [The state keeps it](as-built.reading-and-writing-the-sources.md) as `Externals`: its text, which `files()` of `State` writes back as it is, its rows, and what breaks its format, by line. The function `check()` reports a row's ends as it reports the targets of relationships, and counts the row toward the obligations of the artifact that it leads to. When an edit renames an artifact or gives it a new version, the session rewrites the file with `follow_externals()`, which changes the identifiers at the ends of the rows and no other byte.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{format}{0, 0}{module}{core}{format}
      \+ parse\_externals(text): Externals \\
      \+ follow\_externals(text, successor) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{end}{format.south west}{enum}{core::format}{End}
      Source \\
      Target \\
    \end{umlclass}
    \begin{umlclass}{exts}{8, 0}{struct}{core::model}{Externals}
      \+ text: String \\
      \+ broken: Vec<(u32, String)> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{ext}{exts.south west}{struct}{core::model}{External}
      \+ source: String \\
      \+ target: String \\
      \+ kind: String \\
      \+ address: String \\
      \+ words: String \\
      \+ line: u32 \\
      \umlops
      \+ other\_end(into): str \\
    \end{umlclass}
    \umluses{format}{right=6mm}{exts}{gives}
    \umluses{format}{down=14mm}{end}{names}
    \umlhas{exts}{down=14mm}{ext}{rows *}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the file of external links.}
  \label{fig:built-externals}
\end{figure}
```

*Figure: Classes: the file of external links.*

**Writing.** [The module `source`](as-built.reading-and-writing-the-sources.md) knows where each part of an artifact stands in its file (`Found`). It replaces the parts that an edit alters, and leaves every other byte as it is. What it adds follows the way in which the file is written (`Layout`): the indentation, the order of the macros, and the folding of long lines. The module `arrange` says where in the files an artifact can go: at the end of a section's text (`section_ends()`), or beside another artifact (`before()`, `after()`). It moves an artifact there by its lines, within a file (`shift()`) or into another (`transfer()`).

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{source}{0, 0}{module}{import}{source}
      \+ find(text) \\
      \+ rewrite(text, found, parts, layout) \\
      \+ insert(text, at, parts, layout) \\
      \+ remove(text, found) \\
      \+ rename(text, successor) \\
      \+ lint(body): Vec<Lint> \\
      \+ mask\_comments(text): String \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{found}{7.2, 0}{struct}{import::source}{Found}
      \+ line: u32 \\
      \+ span: Range<usize> \\
      \- id: Range<usize> \\
      \- title: Range<usize> \\
      \- body: Range<usize> \\
      \- lead: String \\
      \+ scattered: bool \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[xshift=9mm, yshift=-9mm]{parts}{found.south west}{struct}{import::source}{Parts}
      \+ id: String \\
      \+ status: String \\
      \+ stereotype: String \\
      \+ title: String \\
      \+ body: String \\
      \+ formerly: Vec<String> \\
      \umlops
      \+ latex(layout): String \\
    \end{umlclass}
    \begin{umlclass}{layout}{0, -5}{struct}{import::source}{Layout}
      \+ indent: String \\
      \+ obligations\_first: bool \\
      \+ apart: bool \\
      \+ folded: bool \\
      \umlops
      \+ of(all): Layout \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{lint}{layout.south west}{struct}{import::source}{Lint}
      \+ span: Range<usize> \\
      \+ message: String \\
      \+ breaks: bool \\
    \end{umlclass}
    \begin{umlclass}{arrange}{13, 0}{module}{import}{arrange}
      \+ section\_ends(main, files) \\
      \+ before(text, found) \\
      \+ after(text, found) \\
      \+ shift(text, found, at) \\
      \+ transfer(from, found, to, at) \\
    \end{umlclass}
    \begin{umlclass}{placed}{13, -3.4}{struct}{import::source}{Placed}
      \- span: Range<usize> \\
      \- at: Range<usize> \\
    \end{umlclass}
    \begin{umlclass}{statement}{10, -8.7}{enum}{import::source}{Statement}
      Relationship \{ kind: String, target: String \} \\
      Cover \{ kind: String, prefix: String \} \\
      Expect \{ kind: String, target: String, note: String \} \\
      Terminal \{ reason: String \} \\
      \umlops
      \+ latex(): String \\
    \end{umlclass}
    \begin{umlclass}{group}{5, -8.7}{enum}{import::source}{Group}
      Relationships \\
      Obligations \\
      Terminal \\
    \end{umlclass}
    \umluses{source}{right=18mm}{found}{finds}
    \umluses{source}{down=16mm}{layout}{follows}
    \umlhas{found}{down=20mm}{parts}{parts}
    \umlhas{found}{right=36mm}{placed}{statements *}
    \umluses{arrange}{left=12mm}{found}{moves}
    \umlhas{placed}{down=16mm}{statement}{statement}
    \umlhas{parts}{down=26mm}{statement}{statements *}
    \umluses{statement}{left=10mm}{group}{group()}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: an artifact in its source, and its rewriting.}
  \label{fig:built-sources}
\end{figure}
```

*Figure: Classes: an artifact in its source, and its rewriting.*

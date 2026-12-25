# Artifacts and relationships

An artifact is an environment `requirement` in one of the `.tex` files of the
specification. The form of an artifact writes this LaTeX for you. This page
shows what it writes, so that you can read it, and write it in the code editor
of your choice. What the artifacts are for stands under
[The model](model.md).

The examples are about a program that keeps notes, as the sample of a new
specification is.

## An artifact

```latex
\begin{requirement}{HLR-FIND.WORD-01}[draft][stakeholderRequirement]{Notes found by a word}
A writer shall find a note by a word that it holds.

\emph{Rationale:} writers remember what a note says, and forget its title.

\reqcover{refine}{UC}
\reqcover{deriveReqt}{FRE}
\end{requirement}
```

The first line holds four things:

- **The identifier**, `TYPE-SUBID-VERSION`, with exactly two hyphens. The SUBID
  takes capital letters, digits and dots, and what comes before its first dot
  is the domain of the artifact: `FIND` here. The version starts at `01`.
- **The status**: `draft`, `proposed`, `accepted`, `implemented` or
  `deprecated`.
- **The stereotype**, the word that the document prints in guillemets. Give it
  always: without one, the document takes the artifact for a plain requirement.
- **The title**. Keep it to 36 characters: the cards of the diagrams wrap
  nothing.

The body follows. In it, `\reqid` stands for the artifact's own identifier, and
`\reqdesc` for its title.

## The types

The main file declares each type before its first artifact, with the prefix of
its identifiers, the stereotype of its artifacts and a description:

```latex
\reqmantype{RSK}{risk}{Risk: what may go wrong, and what limits the harm.}
\reqmantype{CHK}{verify}{Test by hand: verifies what no program can judge.}[terminal]
```

The words before the colon tell reqman the role of the type, on which the rules
of the relationships depend. A description that opens with “Use case”, “Test”,
“Implementation”, “Decision” or “Design”, or holds that word before its colon,
gives that role. Any other is a requirement. `[terminal]` marks a type that ends
the refinement: its artifacts need declare no obligation.

## The relationships

A relationship stands in the body of its source, and points at its target. Each
takes the whole identifier of the target, its version included. In the form,
“Add a relationship” writes them.

### deriveReqt

A requirement derives from the requirement, or the decision, that it adds detail
to.

```latex
\begin{requirement}{FRE-FIND.LIST-01}[draft][functionalRequirement]{Notes listed by a word}
WHEN the writer asks for a word, the program shall list the notes that hold it.

\deriveReqt{HLR-FIND.WORD-01}
\reqcover{satisfy}{ADR}
\reqcover{verify}{TC}
\end{requirement}
```

### refine

A use case refines a requirement: it works out how somebody reaches the goal.
A decision may refine a broader decision, and a design another design.

```latex
\begin{requirement}{UC-FIND.WORD-01}[draft][useCase]{Find a note of last month}
A writer looks for the note that names a customer.

\textbf{Main flow:}
\begin{enumerate}
  \item The writer types the name of the customer.
  \item The program lists the notes that hold it. The writer opens one.
\end{enumerate}

\refine{HLR-FIND.WORD-01}
\reqcover{verify}{TC}
\end{requirement}
```

### satisfy

A decision satisfies requirements, a design satisfies decisions, and the code
satisfies designs.

```latex
\begin{requirement}{ADR-FIND.SCAN-01}[draft][designConstraint]{Notes read at each search}
\textbf{Decision:} the program reads every note at each search, and keeps no
index.

\textbf{Alternatives:} an index beside the notes: faster, but one more file that
may differ from them.

\satisfy{FRE-FIND.LIST-01}
\refine{ADR-NOTES.STORE-01}
\reqcover{satisfy}{FDS}
\end{requirement}
```

### verify

A test case verifies what its steps show to hold.

```latex
\begin{requirement}{TC-FIND.LIST-01}[draft][verify]{Searching three notes}
\textbf{Steps:} write three notes, two of which hold the word ``invoice''. Search
for that word. Expect those two, and no other.

\verify{FRE-FIND.LIST-01}
\verify{UC-FIND.WORD-01}
\end{requirement}
```

### trace

A trace is a dependency that no other kind describes. Prefer another kind
where one fits: no obligation counts a trace.

```latex
\begin{requirement}{FDS-FIND.SCAN-01}[draft][functionalRequirement]{Searching the notes}
The program asks the notebook for its notes, reads each, and keeps those that
hold the word.

\satisfy{ADR-FIND.SCAN-01}
\trace{SDS-NOTES.MODEL-01}
\reqcover{satisfy}{IMP}
\end{requirement}
```

### copies

A copy repeats the title and the text of its master, word for word, where a
contract or another document needs them. Change the master, and the copy follows.

```latex
\begin{requirement}{REQ-FIND.SIZE-01}[draft][requirement]{Size of a note}
The program shall accept a note of up to 1\,MiB of text.

\emph{Rationale:} the longest notes that writers keep are minutes of meetings,
of some hundred kilobytes.

\copies{REQ-NOTES.SIZE-01}
\reqterminal[Its master carries the obligations.]
\end{requirement}
```

### conflictsWith

Two artifacts that cannot both hold say so until somebody settles which one
does.

```latex
\begin{requirement}{REQ-FIND.SPEED-01}[draft][requirement]{Time of a search}
The program shall list the notes that hold a word within 100\,ms.

\conflictsWith{ADR-FIND.SCAN-01}
\deriveReqt{HLR-FIND.WORD-01}
\reqcover{verify}{TC}
\end{requirement}
```

## The obligations

An artifact says what must still be related to it. reqman lists each obligation
that nothing meets yet. In the form, they stand under “Coverage”.

- `\reqcover{refine}{UC}` asks for any artifact of a type that points at this one
  with the relationship named.
- `\reqexpect{satisfy}{FDS-FIND.PRINT-01}{…}` asks for one artifact, which may
  not be written yet, and says what it must hold.
- `\reqterminal[…]` says that nothing further is needed, and why.

Every artifact needs one of them, unless its type is terminal. The name of the
relationship is the macro's, without its backslash: `deriveReqt`, `refine`,
`satisfy` or `verify`.

```latex
\begin{requirement}{ADR-FIND.PRINT-01}[draft][designConstraint]{List printed as PDF}
\textbf{Decision:} the program prints the list of a search through a PDF.

\satisfy{FRE-FIND.LIST-01}
\reqexpect{satisfy}{FDS-FIND.PRINT-01}{Says how a long list breaks into pages.}
\end{requirement}
```

```latex
\begin{requirement}{REQ-FIND.WORDS-01}[draft][requirement]{Own texts in English}
The program shall show its own texts in English.

\deriveReqt{HLR-FIND.WORD-01}
\reqterminal[A reviewer reads the texts.]
\end{requirement}
```

## The code

A comment in the source code, alone on its line, says which design the code
implements:

```rust
// IMP-STORE.SEARCH-01: satisfy FDS-FIND.SCAN-01 without the time limit
fn search(notebook: &Notebook, word: &str) -> Vec<Note> {
```

It opens with an identifier of its own, whose type is the one of
implementations, then names the relationship and the target. A note may follow.
The comment starts with `//`, `#`, `--`, `;` or `%`. reqman reads every text file
that Git knows outside the directory of the specification, and counts each such
marker as an artifact that satisfies its target.

## A changed name

An artifact that is renamed keeps its earlier key in a comment right under its
first line, by which reqman finds its history, its pins and old links:

```tex
\begin{requirement}{FRE-FIND.LIST-01}[draft][functionalRequirement]{Notes listed by a word}
% formerly FRE-FIND.RESULTS
```

The form writes it. Renaming by hand, write it yourself.

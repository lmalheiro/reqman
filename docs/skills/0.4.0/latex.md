# How an artifact is written in LaTeX

Each artifact is an environment `requirement` in one of the `.tex` files that
the main file takes in. The main file is the one that declares the types.

```latex
\begin{requirement}{FUNC-FIND.LIST-01}[draft][functionalRequirement]{Notes listed by a word}
WHEN the writer asks for a word, the program shall list the notes that hold it.

\emph{Rationale:} writers remember what a note says, and forget its title.

\deriveReqt{NEED-FIND.WORD-01}
\reqcover{satisfy}{CHOICE}
\reqcover{verify}{PROOF}
\end{requirement}
```

The types on this page (`NEED`, `FUNC`, `STORY`, `CHOICE`, `PLAN`, `PROOF`,
`CODE`) are examples. Use those that the project declares.

## The first line

- **The identifier** is `TYPE-SUBID-VERSION`, with exactly two hyphens. The
  SUBID takes capital letters, digits and dots. The part before its first dot is
  the domain: `FIND` here. A new artifact takes the version `01`.
- **The status** is `draft`, `proposed`, `accepted`, `implemented` or
  `deprecated`. A new artifact is a `draft`.
- **The stereotype** is the one that the project's other artifacts of the type
  have. Never leave it out: the document would take the artifact for a plain
  requirement.
- **The title** is short, 36 characters unless the project allows more. The
  cards of the diagrams wrap nothing.

## The types

The main file declares each type, with the prefix of its identifiers, its
stereotype and a description:

```latex
\reqmantype{FUNC}{functionalRequirement}{Function: something that the program does.}
\reqmantype{PROOF}{verify}{Test case: steps that show that something holds.}[terminal]
```

A type has a role: requirement, use case, decision, design, test case or
implementation. The rules on relationships speak of roles. An artifact of a type
marked `[terminal]` needs no obligation.

## Relationships

A relationship stands in the body of its source, after the text, and names its
target by its whole identifier, with the version. It is not repeated in the
target.

| Macro | The source | Usually from, to |
|---|---|---|
| `\deriveReqt{ID}` | adds detail or a constraint to the target | requirement to a broader requirement, or to a decision |
| `\refine{ID}` | works the target out | use case to requirement; decision to requirement or broader decision; design to requirement, decision or broader design |
| `\satisfy{ID}` | fulfils the target | decision to requirement; design to requirement or decision |
| `\verify{ID}` | shows that the target holds | test case to anything |
| `\trace{ID}` | depends on the target in a way that no other macro says | anything to anything |
| `\copies{ID}` | repeats the title and the text of the target, word for word | anything to anything |
| `\conflictsWith{ID}` | cannot hold together with the target | anything to anything |

Between two requirements, it is `\deriveReqt`, and not `\refine`. Take `\trace`
only where no other one fits: no obligation counts it.

## Obligations

An artifact says what must still be related to it:

- `\reqcover{verify}{PROOF}`: some artifact of the type `PROOF` has to verify
  this one. The first word is one of `deriveReqt`, `refine`, `satisfy` and
  `verify`, spelled so.
- `\reqexpect{satisfy}{PLAN-FIND.INDEX-01}{Says how the index is brought up to date.}`:
  this one artifact has to, which may not be written yet, and here is what it
  must hold.
- `\reqterminal[The licence text settles it.]`: nothing further is needed, and
  why.

Each artifact needs at least one, unless its type is terminal. An obligation
that nothing meets yet is work to do, and no mistake.

## The text

- The statement comes first. What explains it follows, and binds nothing.
- Name another artifact with `\reqref{NEED-FIND.WORD-01}`, by its whole
  identifier.
- A blank line ends a paragraph. `\textbf{…}` opens a part of the text,
  `\emph{…}` marks a term, and `\texttt{…}` is for code.
- Lists are `itemize` and `enumerate`, with an `\item` for each entry.
- A formula stands between `\(` and `\)`: `\(t \leq 5\,\mathrm{ms}\)`. A power
  of more than one character takes braces: `10^{38}`.
- These characters mean something to LaTeX. Outside a formula, write
  `\_ \& \% \# \$ \{ \}` to print them. A `%` alone starts a comment, which
  hides the rest of its line.
- Write `200~ms`, so that no line breaks between a number and its unit, and
  ``` ``word'' ``` for a word in quotation marks.
- The body holds no `\verb` and no `verbatim`: LaTeX stops there.
- Keep every brace and every environment closed.

## Other lines that reqman reads

- A renamed artifact keeps its earlier key, the identifier without its version,
  in a comment right under its first line:
  `% formerly FUNC-FIND.RESULTS`. Leave such lines as they are.
- A comment in the source code, alone on its line, says what the code
  implements: `// CODE-STORE.SEARCH-01: satisfy PLAN-FIND.SCAN-01`. It opens
  with an identifier of its own, whose type is the project's one for
  implementations. It starts with `//`, `#`, `--`, `;` or `%`.
- A file beside the main one whose name ends in `-externals.csv` holds
  relationships with artifacts elsewhere, one on each line.

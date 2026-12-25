# Text, formulas and references

The body of an artifact and the text of a section are LaTeX. Beside the form,
“As it reads” shows what they become. Each example below shows the same: its
source, and what the document makes of it.

## Paragraphs and emphasis

```latex
An empty line ends a paragraph. \textbf{Bold words} open a part of the text, and
\emph{emphasis} marks a term.

Some characters are commands to LaTeX. Give them a backslash to print them:
100\,\%, R\&D, \$5, \#1, a\_b.
```

The buttons **B** and **I** over the text write the first two around what is
selected. A `%` without its backslash hides the rest of its line: it starts a
comment.

## Lists

```latex
\begin{itemize}
  \item A list with bullets.
  \item Its order says nothing.
\end{itemize}
\begin{enumerate}
  \item A list with numbers.
  \item Its order counts, as in the steps of a use case.
\end{enumerate}
\begin{description}
  \item[Notebook] A directory of notes.
  \item[Note] One file in it.
\end{description}
```

## Tables

```latex
\begin{table}[tb]
\centering
\begin{tabular}{lll}
\hline
Operation & Key & Undone \\
\hline
Save & Ctrl S & no \\
Delete & Del & yes \\
\hline
\end{tabular}
\caption{The keys of the program.}
\label{tab:program-keys}
\end{table}
```

Each letter of `lll` is a column, `&` parts two cells, and `\\` ends a row. For
cells that wrap, write `\begin{tabularx}{\linewidth}{lX}`, where each `X` is a
column that takes the room that is left.

## Source code

```latex
The method \texttt{save(note)} writes to \texttt{notes/today.txt}.
```

In the text of a section, code of several lines goes into `verbatim`, where no
character is a command. The body of an artifact cannot hold it.

```latex
\begin{verbatim}
notes add "Call the printer" --title Today
notes find invoice
\end{verbatim}
```

## Formulas

A formula within a sentence stands between `\(` and `\)`. A power or an index
takes one character, or a group in braces.

```latex
A file name is one of \(1.7 \times 10^{38}\), and a search of \(n\) notes takes
\(t \leq n \cdot t_{\mathrm{read}}\).
```

One on a line of its own stands between `\[` and `\]`, and one of several lines
in `align*`:

```latex
\[
  t_{\mathrm{search}} = \sum_{i=1}^{n} \frac{s_i}{r}
\]
\begin{align*}
  s &= \sqrt{a^2 + b^2} \\
    &\geq \max(a, b)
\end{align*}
```

`$…$` does the same as `\(…\)`. Outside a formula, `^` and `_` stop LaTeX: write
the formula, or `\_` for the character. `align*` comes with the package
`amsmath`, which the main file of a new specification loads.

## References

### To an artifact

```latex
The program saves a note as \reqref{FRE-NOTES.SAVE-01} says.
```

Type `@` in the text to choose the artifact from a list. When the artifact takes
another version or another name, reqman's editor writes it here too.

### To a figure, a table or a section

What has a `\label` can be referred to. `\ref` gives its number in the PDF, and
`\hyperref` makes a link of words of yours. reqman's pages have no numbers: they
show the opening words of the caption, or the title.

```latex
Section~\ref{sec:conventions} gives the patterns of a requirement, and
Table~\ref{tab:relationships} the relationships.
\hyperref[tab:relationships]{The same table} says what they join.
Figure~\ref{fig:sds-notes-model} shows the classes.
```

Labels are often named `fig:`, `tab:` or `sec:` and a word. The label of an
artifact is `req:` and its identifier, but `\reqref` is the way to write it.

### To the web, and a note at the foot

```latex
See \href{https://www.omg.org/spec/SysML}{the specification of
SysML}.\footnote{Its chapter on requirements.}
```

## What stops LaTeX

The form says what the document would stop at, and at which line: a brace or an
environment that nothing closes, a `^` outside a formula, a macro that no package
brings. An edit with such an error is not saved. A comment, which starts with
`%`, is no error, and stays in the file when you edit around it.

# Diagrams

The body of an artifact and the text of a section can hold diagrams. LaTeX draws
them from their source, in the PDF and here, so that they change line by line as
any text does.

While you edit, “Diagram”, in the bar over the text, inserts one at the cursor.
The keys do the same:

| Diagram | Key |
|---|---|
| Local diagram | `Alt Shift L` |
| Diagram of the domain | `Alt Shift D` |
| Class diagram | `Alt Shift C` |
| Package diagram | `Alt Shift P` |
| Sequence diagram | `Alt Shift S` |

What it inserts is a whole diagram, with its first name selected: type over it,
and go on. The diagram at the cursor shows in the middle of the page, and follows
what you type. A click on a word in the picture leads to the line that writes it.

## Diagrams of the artifacts

These three draw what the specification holds. They follow it: nothing in them
is written by hand.

### Around an artifact

```latex
\localreqdiagram*{find-list-around}{FRE-FIND.LIST-01}{The artifacts around FRE-FIND.LIST-01.}
```

The first argument is a label, for `\ref` and for a file: use letters, digits and
hyphens. The second is the artifact in the middle, and the third the caption. In
the body of an artifact, write `\reqid` for its own identifier. Without the star,
the diagram shows only the artifacts named, whose identifiers a semicolon parts.

### A domain

```latex
\reqdomaindiagram{FIND}{What a search answers to.}
```

It shows every artifact of the domain `FIND`, with what the others answer on the
left. Without a caption, `\reqdomaindiagram{FIND}{}`, it says which domain it is.
A wide one takes a width: `\reqdomaindiagram[1.3\linewidth]{FIND}{}`.

### All the domains

```latex
\reqoverviewdiagram
```

Each box is a domain, with how many artifacts of each type it holds. The arrows
count the relationships between two domains.

## Classes

The other diagrams are drawn by hand, in a `figure` with a caption and a label.
`adjustbox` shrinks what is wider than the text.

```latex
\begin{figure}[H]
  \centering
  \begin{adjustbox}{max width=\linewidth}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{notebook}{0, 0}{class}{notes}{Notebook}
      \- directory: Path \\
      \umlops
      \+ find(word): Note[*] \\
      \+ save(note) \\
    \end{umlclass}
    \begin{umlclass}[xshift=28mm]{note}{notebook.north east}{class}{notes}{Note}
      \+ title: String \\
      \- changed: bool \\
      \umlops
      \+ write(text) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-12mm]{saved}{note.south west}{interface}{store}{Saved}
      \+ save() \\
    \end{umlclass}
    \umlhas{notebook}{right=9mm}{note}{notes *}
    \umlis{note}{down=12mm}{saved}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: a notebook has notes, and a note can be saved.}
  \label{fig:help-classes}
\end{figure}
```

- `umlclass` takes a name for the arrows, a place, the kind (`class`,
  `interface`, `enum`, `struct`, `trait` or `module`), the package and the name
  of the class. The place is that of its upper left corner: `0, 0`, or a corner
  of another class, which `xshift` and `yshift` move.
- Each member ends with `\\`. `\+` opens a public one, `\-` a private one and `\~`
  one that its package sees. `\umlops` draws the line before the operations.
- `\umlhas` is a field of another class, `\umluses` a dependency, and `\umlis`
  the realization of an interface. `right=9mm` leads to the right, from 9 mm
  below the upper corner. `left`, `down` and `up` lead the other ways.

## Packages

```latex
\begin{figure}[H]
  \centering
  \begin{adjustbox}{max width=\linewidth}
  \begin{tikzpicture}[uml]
    \umlpackage[minimum width=34mm, minimum height=14mm]{editor}{0, 0}{editor}{what the writer sees}
    \umlpackage[minimum width=34mm, minimum height=14mm]{store}{6.2, 0}{store}{the files of the notes}
    \umlaround{program}{program}{(editor)(store)}
    \umluses{editor}{right=7mm}{store}{save(), load()}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Packages: the editor uses the store.}
  \label{fig:help-packages}
\end{figure}
```

`\umlpackage` takes a name for the arrows, a place, the name of the package and
what it holds. `\umlaround` draws a package around others.

## Sequences

```latex
\begin{figure}[H]
  \centering
  \begin{adjustbox}{max width=\linewidth}
  \begin{sequencediagram}
    \newthread{writer}{Writer}
    \newinst[2]{editor}{Editor}
    \newinst[2]{store}{Store}
    \begin{call}{writer}{save()}{editor}{saved}
      \begin{callself}{editor}{check()}{no problem}
      \end{callself}
      \mess{editor}{write the note}{store}
    \end{call}
    \begin{sdblock}{loop}{each file}
      \begin{callself}{store}{write()}{}
      \end{callself}
    \end{sdblock}
    \mess{store}{written}{editor}
  \end{sequencediagram}
  \end{adjustbox}
  \caption{Sequence: a note saved while the writer goes on.}
  \label{fig:help-sequence}
\end{figure}
```

- `\newthread` is an object that is active all the time, and `\newinst` one that
  is active while it is called. The number is the room before it.
- `call` is a call that waits: who calls, the message, who answers, and the
  answer. What stands within happens meanwhile. `callself` calls the object
  itself.
- `\mess` is an asynchronous message: its sender goes on. Its words may hold no
  parentheses. `\umlmess{editor}{write(note)}{store}` takes them.
- `sdblock` frames a loop or a condition.

## States

```latex
\begin{figure}[H]
  \centering
  \begin{adjustbox}{max width=\linewidth}
  \begin{tikzpicture}[uml]
    \umlstart{start}{0, 0}
    \umlstate[anchor=west]{saved}{1.4, 0}{Saved}
    \umlstate[anchor=west]{changed}{6.2, 0}{Changed}
    \umlgoes{start}{--}{saved}{}
    \umlgoes{saved}{to[bend left]}{changed}{the writer types}
    \umlgoes{changed}{to[bend left]}{saved}{save()}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{States of a note.}
  \label{fig:help-states}
\end{figure}
```

`\umlgoes` takes any path of TikZ: `--` for a straight line, `|-` for one with a
corner, `to[bend left]` for a curve. `\umlend` is where a machine ends, and
`\umlstates` a state that holds others.

## Machines

```latex
\begin{figure}[H]
  \centering
  \begin{adjustbox}{max width=\linewidth}
  \begin{tikzpicture}[uml]
    \umlnode{program}{0, 0}{program}{notes}{the editor and the store}
    \umlnode{files}{6, 0}{files}{\textasciitilde/notes}{one file for each note}
    \umlnodes{machine}{device}{The writer's computer}{(program)(files)}
    \umluses{program}{right=5mm}{files}{reads, writes}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Where the program runs, and where the notes lie.}
  \label{fig:help-machines}
\end{figure}
```

The kind of a node is `device`, `program` or `files`.

## Flowcharts, and anything else

A body can hold any picture of TikZ, such as a flowchart. Its diamond comes with
`\usetikzlibrary{shapes.geometric}`, which the main file of a new specification
holds.

```latex
\begin{figure}[H]
  \centering
  \begin{tikzpicture}[
      box/.style={draw, rounded corners, inner sep=6pt},
      ask/.style={draw, diamond, aspect=2.2, inner sep=1pt}]
    \node[box] (search) at (0, 0) {Search};
    \node[ask] (found) at (3.6, 0) {Found?};
    \node[box] (list) at (7.4, 0) {List the notes};
    \node[box] (tell) at (3.6, -1.9) {Say that there is none};
    \draw[->] (search) -- (found);
    \draw[->] (found) -- node[above] {yes} (list);
    \draw[->] (found) -- node[right] {no} (tell);
  \end{tikzpicture}
  \caption{Flowchart of a search.}
  \label{fig:help-flow}
\end{figure}
```

## What they take

LaTeX draws the diagrams on your machine, with the packages that the main file
loads: `reqman` for those of the artifacts, `reqman-uml` for classes, packages,
states and machines, and `pgf-umlsd` for sequences. The menu offers no diagram
whose package the main file does not load, and says so. Without LaTeX, reqman
shows the source of a diagram, and everything else works.

When LaTeX stops at an error, the form marks the line, and the last good picture
stays.

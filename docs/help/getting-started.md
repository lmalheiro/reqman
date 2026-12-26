# Getting started

reqman edits a specification that is written in LaTeX: a main `.tex` file, and a
file for each chapter. It shows the artifacts of the specification, which are its
requirements, decisions, designs and test cases, as a graph, and lets you write
each in a form. What it saves goes into your `.tex` files, and nowhere else.

## The window

- **On the left**, the document by its chapters and sections, the changes, and the
  problems.
- **In the middle**, the graph. A diagram that you enlarge, or a page of this
  help, takes its place for a while.
- **On the right**, what is open: an artifact or a section, to read or to edit.

A click on an artifact opens it, wherever it is named. A window too narrow for
three parts shows one at a time, and the bar at its foot switches between them.

## A first specification

The desktop client starts with a page that offers a new specification and one
that exists. Choose “New specification…”, and a folder. The menu “Project” has
the same choice later, and on the command line `reqman-editor new FOLDER` does
the same. reqman writes the files under `docs` in that folder, and makes the
folder a Git repository where it is in none.

The new specification holds a sample about a program that keeps notes. Each
chapter shows what belongs in it: the need of a stakeholder, a use case, two
requirements, a decision, two designs with their diagrams, and a test case. Read
“The Refinement Model” and “Conventions” in its first chapter: they are worth
keeping.

Make it yours in three steps:

1. **Write your first need.** Press `N`, choose the type `HLR`, and give it a
   domain and a name, such as `SALES.INVOICE`. State what the stakeholder needs,
   then save with `Ctrl S`.
2. **Work it out.** The artifact that you saved lists what it still needs, such as
   a use case that refines it. “Write it” starts that one, already related.
3. **Remove the sample.** reqman deletes an artifact only where no other refers to
   it, so start with the test case and go up to `HLR-NOTES.KEEP-01`. The texts of
   the sections change under “Edit”, beside each.

## A specification that exists

Choose “Open specification…” as the desktop client starts, or in its menu
“Project”, and the main `.tex` file. On the command line, name the file or a
folder of its project: `reqman-editor FOLDER`. reqman opens any specification that
is written with `reqman.sty`, whatever its types are called.

LaTeX draws the diagrams of a specification and builds its PDF, and runs its
macros for that. On Linux, the system keeps those macros to the files of the
specification. Windows does not: there they could read any file of yours. So on
Windows reqman asks you before LaTeX runs on a specification that you did not
start with it. Until you agree, the diagrams show as their LaTeX, there is no new
PDF, and everything else works. Agree only if you trust the people who wrote the
specification.

reqman asks once for each specification. It lists those that you agreed to in
the file `trusted.toml`, in the folder `%LOCALAPPDATA%\reqman`. Take one out of
the list, and reqman asks again.

A specification in no Git repository opens for reading alone. Run `git init` in
its folder, and the edits come without a restart.

A Git repository can name programs in its settings, and Git runs them, at
`git status` already. In a folder that somebody else gave you, they are that
person's. reqman runs none of them. Before you run Git there yourself, copy the
folder with `git clone --no-local FOLDER COPY`: the copy leaves them out.

All the files of a specification lie in its repository, or in the folder of its
main file where it has none. reqman opens no other, neither for an `\input` nor
behind a link: such an `\input` stops the reading, and reqman names its line.

On Windows, reqman does not read a repository whose settings name another
machine, such as `\\server\share`: as Git looks there, Windows gives that machine
your name. The specification then opens for reading alone, and the notice names
the setting. If it is yours, take it out of the repository's settings, and set
it in your own with `git config --global`.

## The document

“Build the PDF” in the menu “Project” makes the document from the files as you
saved them, with the diagrams, the tables and the report that reqman's toolchain
adds. “Download the PDF” in the same menu gives it to you.
[Using the clients](clients.md) says how to follow a build, and how to stop it.

reqman runs pdfLaTeX for that, and no program that comes with the specification.
A document that takes more, such as BibTeX for its bibliography, has a build of
its own, which you run in the folder of the main file:

```sh
latexmk -pdf NAME
```

`latexmk` comes with reqman's package for Debian and Ubuntu. On Windows, install
TeX Live for it. Its PDF lies in the same place, so the menu offers that one, too.

## Your work in Git

reqman commits nothing. `git diff` shows what you saved, and you commit it as you
do any other change. The versions of the artifacts count from the last commit
that your branch shares with the main one: however often you save, a change
raises a version once.

## Licences

reqman is free software, under the Apache License 2.0. Its packages also hold
libraries and programs of others, each under a licence of its own. You find all
of these in `/usr/share/doc/reqman` on Debian and Ubuntu, and on Windows in the
folder `licenses` where reqman is installed: `%LOCALAPPDATA%\Programs\reqman`,
unless you chose another.

## Where to go on

- [Using the clients](clients.md): every operation, with its controls and keys.
- [The model](model.md): the types, the relationships, and the rules.
- [Artifacts and relationships](artifacts.md): their LaTeX.
- [Text, formulas and references](text.md): the LaTeX of a body.
- [Diagrams](diagrams.md): the LaTeX of each kind.
- [Working with coding agents](agents.md): the skills with which yours works on
  the specification.

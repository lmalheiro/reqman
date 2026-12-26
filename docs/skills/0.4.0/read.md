---
name: reqman-read-requirements
description: Read this project's requirements specification, which reqman keeps in LaTeX. Finds an artifact (requirement, use case, decision, design or test case) by its identifier or by words, with what it rests on, what rests on it and the code that cites it. Use it when a task or a code comment names an identifier of the form TYPE-NAME.PART-01, when you need to know what the system must do or why, or before you change code that implements a requirement. Use it instead of searching the .tex files.
license: Apache-2.0
compatibility: Runs the reqman program, 0.4.0 or later, in a Git repository. Without it, the skill says how to read the LaTeX sources.
metadata:
  reqman-release: "0.4.0"
---

# Reading requirements

This project's specification is a set of artifacts: requirements, use cases,
decisions, designs and test cases. They are written in LaTeX, and each names the
artifacts that it rests on. The program `reqman` reads the sources and gives you
an artifact with its neighbours, as Markdown.

A search through the `.tex` files shows you less: an artifact there does not say
what rests on it, whether a test case verifies it, or where the code implements
it.

## Before you start

Run `reqman --version`. On Windows, the program may not be on the `PATH`: look
for `%LOCALAPPDATA%\Programs\reqman\reqman.exe`. If this machine has no reqman,
go on at [Without reqman](#without-reqman).

The commands work from any directory of the repository. They read the files as
they are now, with every edit that nobody has committed, and need no build of the
document. If they take another specification than the one you mean, name its main
file: `reqman --spec docs/main.tex overview`.

## The commands

| You want to know | Run |
|---|---|
| what an artifact says, with the text of its neighbours | `reqman show FUNC-FIND.LIST-01` |
| why it is there: what it rests on, two steps up | `reqman show FUNC-FIND.LIST-01 --direction up --depth 2` |
| what came of it: its designs and its test cases | `reqman show FUNC-FIND.LIST-01 --direction down` |
| which artifacts speak of something | `reqman search search index` |
| what the specification holds, by type and domain | `reqman overview` |
| what a change to it would reach, with the code | `reqman impact FUNC-FIND.LIST-01 --depth 1` |

- An identifier is `TYPE-SUBID-VERSION`. The part of the SUBID before its first
  dot is the domain, such as `FIND`. A comment in the code may name an earlier
  version: `show` finds the artifact all the same, and gives you the present one.
- `search` gives the artifacts that hold every one of the words, in any order.
  Take few words, and those that the text would use.
- `--depth` counts the steps from the artifact. Stay at 1 unless you follow a
  need through several levels: a second step can bring dozens of artifacts.
- `show FUNC-FIND.LIST-01 --max-bytes 20000` cuts a long answer into pages. Its
  last line says how to get the next one.

## How to go about it

1. With an identifier, start with `show`. Without one, start with `search`, or
   with `overview` when you do not know the words that the project uses.
2. Go up to learn why something is asked for, and which decision settled it. Go
   down to learn how it is built and tested.
3. Read the statement of a requirement as it stands: the sentence with “shall”
   binds, and what follows it explains. Do not add to it what you would expect.
4. Before you change code that cites an artifact, read that artifact and the
   decision above it. If your change and the text cannot both be right, say so.
   Do not settle it silently in either place.

## What the answer tells you

- **Status**: `draft` and `proposed` may still change, `accepted` binds,
  `implemented` is done, and `deprecated` holds no longer.
- **Derives from, Refines, Satisfies, Verifies**: what the artifact rests on.
- **Derived by, Refined by, Satisfied by, Verified by**: what rests on it.
- **Implemented in code** and **Mentioned in code**: the files and lines that
  cite it.
- **Required coverage**: what it still needs. `[ ]` stands before an obligation
  that nothing meets yet: work to do, and no mistake.
- **Expected of**: what another artifact asks of this one, also when this one is
  not written yet. The words after the colon say what it has to hold.

## In your answer

Name each artifact by its whole identifier, with its version, and say what its
text says apart from what you conclude from it. If the specification does not
answer the question, say that.

## Without reqman

Read the sources as they are. [references/latex.md](references/latex.md) says
how an artifact is written.

1. Find its text: search the `.tex` files for `\begin{requirement}{FUNC-FIND.LIST-`.
   What it rests on stands at the end of its body, in macros such as
   `\deriveReqt{…}`.
2. Find what rests on it: search the same files, and the code, for
   `FUNC-FIND.LIST-` everywhere else.
3. Say in your answer that you read the sources without reqman, so that something
   that rests on the artifact may be missing.

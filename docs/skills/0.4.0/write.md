---
name: reqman-write-requirements
description: Write new artifacts for this project's requirements specification, which reqman keeps in LaTeX. Covers requirements in EARS patterns, use cases, architecture decisions (ADRs), designs and test cases, with their identifiers, relationships and coverage obligations. Use it when you are asked to write, draft, add, derive, split or break down requirements, to specify a feature, or to record a decision, a design or a test case, even if nobody names the specification.
license: Apache-2.0
compatibility: Runs the reqman program, 0.4.0 or later, in a Git repository. Without it, the skill's references hold the format and reqman's default rules.
metadata:
  reqman-release: "0.4.0"
---

# Writing requirements

An artifact of the specification is more than a sentence. It has a type and an
identifier, it names the artifacts that it rests on, and it says what is still
needed for it. The program `reqman` tells you the rules of this project, shows
you what is there already, and checks what you write into the LaTeX sources.

## Before you start

Run `reqman --version`. On Windows, the program may not be on the `PATH`: look
for `%LOCALAPPDATA%\Programs\reqman\reqman.exe`. If this machine has no reqman,
go on at [Without reqman](#without-reqman).

The commands work from any directory of the repository, and read the files as
they are now. If they take another specification than the one you mean, name its
main file: `reqman --spec docs/main.tex rules`.

## 1. Take the project's rules

Run `reqman rules`. It prints the artifact types with their roles and
stereotypes, the roles that each relationship may join, and every rule on the
text, with a breach and its fix. These are the rules that this project has
adopted. Where they differ from this skill, or from what you know of
requirements, follow the project's.

## 2. Read what the new artifact answers to

- `reqman show NEED-FIND.WORD-01` gives the artifact that yours will rest on,
  with everything that rests on it already. Read its **Required coverage**: an
  obligation may name your artifact, and say after the dash what it has to hold.
  That is its scope.
- `reqman show FUNC-FIND.LIST-01`, with the identifier that you mean to give it,
  shows who expects it, although it is not written yet.
- `reqman search note word list`, with the words of your statement, shows whether
  the specification says it already, or says the opposite. Then tell the user,
  and do not write it a second time.
- Read two or three artifacts of the type that you will write. Follow their
  structure, their terms and their length.

## 3. Choose the type

| The artifact says | Role of its type |
|---|---|
| what somebody needs, or what the system must do as seen from outside | requirement |
| how somebody reaches a goal, step by step | use case |
| which of several ways is taken, and why | decision |
| what the parts are, or what they do in which order | design |
| the steps that show that something holds | test case |

One artifact holds one thought. If a test could pass for one half and fail for
the other, write two. If a requirement as you worded it can be met in one way
only, a decision hides in it: state the outcome, and leave the way to a decision
that satisfies the requirement.

Do not add a type to the specification without asking.

## 4. Write the text

### A requirement

Its first sentence is the statement, in one of these patterns:

| For | Pattern |
|---|---|
| what always holds | The *system* shall *response*. |
| an event | WHEN *it happens*, the *system* shall *response*. |
| a state that lasts | WHILE *it is so*, the *system* shall *response*. |
| what goes wrong | IF *it occurs*, THEN the *system* shall *response*. |
| a part that only some systems have | WHERE *it is there*, the *system* shall *response*. |

WHILE and WHEN may stand together: WHILE *it is so*, WHEN *it happens*, the
*system* shall *response*.

- Write one “shall”, in the statement alone, and no “should”, “must” or “will”
  in its place.
- Name who does it. “The archive shall refuse the file”, and not “the file shall
  be refused”.
- Say what a test can observe. A number has a unit, and says whether it is the
  most, the least or a tolerance.
- Leave out words that nobody can measure, such as fast, easy or robust, and
  ways out, such as “where possible”.
- Take the words of the artifact that yours rests on, and one word for each
  thing.
- Put the reason after the statement, as `\emph{Rationale:}`, with the origin of
  each number.
- Do not invent a number or a need. Ask, or write the assumption down as one.

Take this draft: “The program should quickly find notes and show them if
possible.” It holds two thoughts, a “should”, a word without a measure and a way
out. One of its requirements becomes:

```latex
\begin{requirement}{FUNC-FIND.TIME-01}[draft][performanceRequirement]{Time of a search}
WHEN the writer asks for a word, the program shall list the notes that hold it
within 200~ms, in a notebook of up to 10\,000 notes.

\emph{Rationale:} the notebooks of the pilot group hold up to 8\,000 notes. The
time is an assumption, which the group has not confirmed yet.

\deriveReqt{NEED-FIND.WORD-01}
\reqcover{satisfy}{CHOICE}
\reqcover{verify}{PROOF}
\end{requirement}
```

### The other types

- **A use case** names who acts and what they want. Then come the steps of the
  main flow, numbered, each with who does it, the alternative flows, each with
  the step where it leaves the main one, and the outcome.
- **A decision** says in its first sentence what is decided. Then come the
  context, the alternatives, each with the reason against it, and the
  consequences, the unwelcome ones too.
- **A design** says what the parts are, or what they do in which order, so that
  somebody can build it and test it. It carries a decision out, and hides no new
  one.
- **A test case** gives the setup, the steps, and after each step what is
  expected, with the artifact from which the expectation comes. It must be able
  to fail.

Where the project's own artifacts are built otherwise, follow them.

## 5. Give it an identifier

- `TYPE-SUBID-VERSION`: the domain and the name in capital letters, such as
  `FIND.TIME`, and the version `01`. `reqman overview` lists the domains. Take
  one of them if it fits.
- The status is `draft`, unless the user says otherwise.
- The stereotype is that of the type, as `reqman rules` gives it in guillemets,
  or the one that the neighbours have.
- The title says the subject in a few words: 36 characters, unless the project's
  rules allow more.

## 6. Relate it, and say what it needs

- Each relationship stands in your artifact, and names its target with the
  version. `reqman rules` says which roles each may join. Between two
  requirements, it is `\deriveReqt`.
- State one obligation for each thing that is still missing: `\reqcover` for any
  artifact of a type, `\reqexpect` for one that you can name already, with what
  it must hold. If nothing is missing, write `\reqterminal` with the reason. A
  requirement that a test can show needs a test case.

[references/latex.md](references/latex.md) says how to write all this.

## 7. Put it into the sources

Search the `.tex` files for `\begin{requirement}` to see where the artifacts of
the same type and domain stand. Put yours after the last one that belongs with
it, in the same section, and lay it out as they are. Change nothing else in the
file. Where several places fit, take one, and say which.

## 8. Check it

Run `reqman check --base`. It compares the files with the main line, and lists
only what the change brings in, each with its rule, its file and its line. Mend
what it reports, the blocking breaches first, and run it again.

An unmet obligation of a new artifact is the work that comes next. Leave it, and
never take an obligation away to silence the list.

Then read your text once more as the person who has to test it. If you cannot
say in one sentence what that test does, the statement is not finished.

## In your answer

Name the artifacts that you wrote, with their identifiers and files, what they
rest on, what is still needed for them, and each assumption that you made. Do
not commit, unless you were asked to.

## Without reqman

1. Read the project's types in the main `.tex` file, the one with
   `\reqmantype`, and its own rules, if there is a `reqman.toml`: the roles under
   `[rules.roles…]`, and the rules under `[rules.override…]`.
2. For the rest, follow [references/default-rules.md](references/default-rules.md),
   which reqman takes where a project sets nothing else, and
   [references/latex.md](references/latex.md).
3. Find what your artifact answers to by searching the `.tex` files for its
   identifier.
4. Say in your answer that reqman has not checked the text, and that you followed
   its default rules.

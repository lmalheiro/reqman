---
name: reqman-edit-requirements
description: Change artifacts that this project's requirements specification holds already, which reqman keeps in LaTeX, and carry the change through. Covers the next version, every reference to it, the artifacts and the code that no longer hold, renames and removals. Use it when you are asked to change, correct, reword, tighten, rename, deprecate or remove a requirement, use case, decision, design or test case, or when a change to the system makes one of them wrong.
license: Apache-2.0
compatibility: Runs the reqman program, 0.4.0 or later, in a Git repository. Without it, the skill says which steps to do by hand.
metadata:
  reqman-release: "0.4.0"
---

# Editing requirements

A change to an artifact reaches further than its words. It takes a new version,
each reference to it has to follow, and what rests on it may no longer hold.
Here is the order in which nothing is missed. The program `reqman` does the
mechanical part. What still holds is for you to judge.

## Before you start

Run `reqman --version`. On Windows, the program may not be on the `PATH`: look
for `%LOCALAPPDATA%\Programs\reqman\reqman.exe`. If this machine has no reqman,
go on at [Without reqman](#without-reqman).

The commands work from any directory of the repository, and read the files as
they are now. If they take another specification than the one you mean, name its
main file: `reqman --spec docs/main.tex check`.

## 1. See what the change will reach

- `reqman show FUNC-FIND.LIST-01` gives the present text, with the text of its
  neighbours.
- `reqman impact FUNC-FIND.LIST-01 --depth 1` lists what rests on it directly,
  and the lines of code that cite it or any of these. Without `--depth`, it
  follows the chain to its end, which can take in most of the specification.
- `reqman rules` prints the rules that this project has adopted. The new text
  has to keep them.

If the change turns the artifact into something else, ask whether a new artifact
would serve better, with the old one deprecated.

## 2. Know what kind of change it is

| You change | What follows |
|---|---|
| the title or the text | The artifact takes its next version, once for the whole change, however many edits that has. Every reference names the new version. |
| only the status, a relationship or an obligation | No new version. |
| the type or the SUBID | The version stays. The artifact keeps its earlier key in a comment right under its first line, `% formerly FUNC-FIND.RESULTS`, and every reference takes the new name. |
| nothing should be left of it | Give it the status `deprecated` if others still name it, with a sentence on what holds instead. Remove it only once nothing rests on it. |

Change a status only when you were asked to. That something is accepted is for a
person to say.

## 3. Change the text

Search the `.tex` files for `\begin{requirement}{FUNC-FIND.LIST-01}`, and change
the lines concerned. Leave its version as it is, and every reference to it: the
next step writes both.

Keep one “shall”, in the first sentence, and the terms that the artifact and its
neighbours use. If the reason has changed with the text, change the reason too.
[references/latex.md](references/latex.md) says how to write the LaTeX.

## 4. Let reqman write the versions

`reqman fix --dry-run` lists what it would do: the next version of each artifact
whose title or text differs from the main line, and each reference that follows.
If the list names an artifact that you did not mean to change, look at your
edits first. Then run `reqman fix`, which writes these identifiers into the
sources and changes nothing else.

After an edit that you make later in the same change, run it again. It gives no
second version.

## 5. Go through what rests on it

Take each artifact that step 1 listed, and read it with `reqman show` beside the
new text:

- **It still holds.** Leave it. Its reference is up to date already.
- **It no longer holds.** Change it as well, from step 1 on, since others may
  rest on it in turn.
- **You cannot tell.** Leave it, and name it in your answer.

Then look the other way. Does the new text still give what the artifacts that it
rests on ask for? If it gives less, say so before you go on.

An artifact may also repeat the old text without naming it. Search for the words
that you replaced, with `reqman search`, and bring such places into line.

## 6. Look at the code

`reqman check --base` lists the comments in the code that still cite the earlier
version. Go through them one at a time:

- If the code does what the new text says, write the new identifier into the
  comment.
- If it does not, change the code if that is a part of your task. Otherwise
  leave the comment as it is, and say so in your answer.

An outdated comment is how reqman shows that nobody has looked at that code
since. So never replace them all at once.

## 7. Check it

Run `reqman check --base`. It compares the files with the main line, and lists
only what the change brings in, each with its rule, its file and its line. Mend
what it reports, the blocking breaches first, and run it again.

## In your answer

Say for each artifact that you changed what it says now that it did not say
before, with its old and its new identifier. List what rests on it: what still
holds, what you changed too, and what somebody has to decide. Name the code that
does not do yet what the text says. Do not commit, unless you were asked to.

## Without reqman

Do by hand what the program does:

1. Search the `.tex` files and the code for the identifier without its version,
   `FUNC-FIND.LIST-`. That gives you the text, and everything that names it.
2. Ask Git whether the main line holds the artifact as it was before your change.
   If it does, and if its title or its text has changed, raise the version by
   one: `01` becomes `02`. An artifact that is new since then keeps its version,
   and so does one that has taken the next version in this change already.
3. Write the new identifier into every place in the `.tex` files that names the
   old one.
4. Follow [references/default-rules.md](references/default-rules.md), and what the
   project's `reqman.toml` sets otherwise, if there is one.
5. Say in your answer that reqman has not checked the change.

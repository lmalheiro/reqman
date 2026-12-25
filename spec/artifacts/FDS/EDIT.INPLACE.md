---
version: 4
status: draft
title: Rewriting an artifact in place
relationships:
  satisfy:
  - ADR-EDIT.INPLACE-01
  trace:
  - SDS-INTEROP.LAYOUT-03
  - FDS-INTEROP.READ-01
  - FDS-IMPACT.GENERATE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman writes an edit into the LaTeX sources by replacing the passages that state what the edit changes ([ADR-EDIT.INPLACE-01](../ADR/EDIT.INPLACE.md)). The core library computes the new texts. The service writes them, and so does the program `reqman` in a working copy.

**Steps:**

1. Find the passages. Comments are blanked at equal length, so that no macro is found in them and every position holds in the file. For each `requirement` environment, note where its identifier, status, stereotype, title and body stand, and each of its statements. A comment above a statement, or at the end of its line, belongs to the statement.
2. Replace each argument whose value changes, and the body if it changes. The indentation of the file is taken off the body's lines for the author, and put back.
3. Match the old statements with the new ones by their longest common subsequence, relationships and obligations apart. One that stays keeps its bytes. One that changes keeps its place and its comments. One that is removed takes its comments with it. One that is added follows those of its group.
4. Lay out what is added as most artifacts of the specification are ([FRE-EDIT.ADDITIONS-01](../FRE/EDIT.ADDITIONS.md)). A new line longer than 78 characters is folded at a blank, unless it holds a comment.
5. Add a new artifact at the place that the author chose, and move one that is there already to another with its lines as they are ([FDS-EDIT.ARRANGE-01](EDIT.ARRANGE.md), steps 1 to 3). Take one out only if nothing refers to it.
6. Read the changed texts in memory ([FDS-INTEROP.READ-01](INTEROP.READ.md)). If the artifact's title or body now differs from the main line's, give the artifact its next version, and write the new identifier wherever the files refer to the artifact ([FDS-IMPACT.GENERATE-01](IMPACT.GENERATE.md)).
7. Check the result, and show the breaches that the edit brings in ([FDS-EDIT.VALIDATE-03](EDIT.VALIDATE.md)).
8. Compare each file with the text from which the edit started, then write each changed text to a new file beside the old one and put it in the old one's place: all of them, or none. Where every line of a file ends in a carriage return and a line feed, as Git checks files out on Windows, the text is read without the carriage returns, and written with them.

**Refusals:** an edit is not written if it brings one of these into a title, a body, a note or a reason ([FRE-EDIT.BROKEN-01](../FRE/EDIT.BROKEN.md)):

- a brace, an environment or a formula left open, or closed without being open;
- verbatim text, another requirement, a heading, an input, or one of the statements within the body;
- one of the signs that LaTeX reserves, such as an underscore or an ampersand, where nothing takes it as such; or, in a title, a note or a reason, a percent sign that starts a comment.

Nor is an edit written that gives a type, a status, a stereotype or a kind of relationship that the specification does not know, or an identifier that is not well formed, since what stands there could be any LaTeX. A macro, an environment or a character that reqman does not know is shown as a doubt.

**Failures:** if the artifact's text is no longer the one from which the edit started, updates of references aside, reqman refuses the edit and shows the author the current text beside theirs. If another part of a file has changed, the edit applies to the file as it now is.

**Invariants:** an edit that changes nothing writes nothing. Each of the last hundred edits can be taken back while the files are as it left them, which gives their earlier bytes.

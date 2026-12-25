---
version: 1
status: draft
title: Look up the LaTeX of a diagram
relationships:
  refine:
  - HLR-EDIT.HELP-01
coverage:
  verify:
  - TC
---

An author who edits an artifact looks up, in the client, how a sequence diagram is written, and goes back to the edit.

**Actor:** an author, a human user.

**Preconditions:** a client displays a specification. The author edits the body of an artifact, and has not saved.

**Main flow:**

1. The author opens the menu of help, in the bar at the top of the page, and chooses the page on diagrams.
2. The page of help takes the place of the graph. The form stays in the panel as the author left it.
3. The author finds the sequence diagram: its LaTeX, and beside it the picture that the LaTeX draws. The author copies a message from it into the body.
4. The author closes the help. The graph comes back, and the author saves the edit.

**Alternative flows:**

- At step 1, the author opens the page on relationships instead, and reads how an obligation is declared.
- At step 1, the author opens the list of keys from the menu of help.
- The author reads the help in the desktop client, on a machine without a network. It shows all the same, its pictures included.
- The author is signed in to a shared editor, as a reader. The help shows as it does to the machine's own user.

**Outcome:** the author writes the diagram without leaving the client, or losing the edit.

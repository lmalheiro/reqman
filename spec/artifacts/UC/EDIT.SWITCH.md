---
version: 2
status: draft
title: Go from one specification to another
relationships:
  refine:
  - HLR-EDIT.SWITCH-01
coverage:
  verify:
  - TC
---

An author goes from one specification to another in the desktop client, and back, without losing an unsaved edit.

**Actor:** an author, a human user.

**Preconditions:** reqman's desktop client displays a specification, in which the author has an edit that they have not saved. The author has opened another specification in the client before.

**Main flow:**

1. The author opens the menu of the project, in the bar at the top of the page. It lists the specifications that the client opened lately, the latest first, without the one on display.
2. The author chooses the other specification. The client displays it in the same window, which takes its title. reqman asks nothing about the unsaved edit.
3. The author edits an artifact there, and saves it.
4. The author opens the menu again, and chooses the first specification, which the list now holds. The client displays it, with the unsaved edit as the author left it.

**Alternative flows:**

- At step 2, the specification chosen has been moved or deleted since. reqman says why it cannot be opened, and takes it off the list. The first specification stays on display.
- At step 1, the author chooses to open a specification that the list does not hold. A dialog of the system asks for its main file, and the flow goes on at step 2 with that specification.
- At step 1, the author chooses to start a specification. A dialog asks for the directory, and [UC-EDIT.NEWSPEC-03](EDIT.NEWSPEC.md) goes on from its step 3, in the same window.
- After step 4, the author closes the specification. The client offers, as at its start, to start a specification, to open one, or to open one of those that it opened lately, the one just closed among them. The author wants none, and closes the window, which ends the client.
- The author reads a specification in a web browser, or signed in to a shared editor. The menu of the project offers its PDF, and no other specification.

**Outcome:** the author works on two specifications in turn in one window, and loses no edit on the way.

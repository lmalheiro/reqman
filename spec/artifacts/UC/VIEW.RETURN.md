---
version: 1
status: draft
title: Return to what was read
relationships:
  refine:
  - HLR-VIEW.VISITS-01
  - HLR-VIEW.PINS-01
coverage:
  verify:
  - TC
---

A reader keeps their bearings among the artifacts and sections that they read: they go back to those that they left, and pin those that they come back to.

**Actor:** a reader, a human user.

**Main flow:**

1. The reader opens a section in the outline, then an artifact that the section places, then one that the artifact derives from. reqman displays each in turn.
2. The reader goes back. reqman displays the artifact before, with the graph as it was beside it. The reader goes back again, and reqman displays the section.
3. The reader goes forward twice. reqman displays the artifact, then the one that it derives from.
4. The reader pins the section and the artifact. reqman shows a pin of each, the artifact's with the colour of its type.
5. The reader opens other artifacts, one after another, then selects a pin. reqman displays its artifact or its section.
6. The reader removes the section's pin by its cross. reqman takes the pin away, and goes on displaying what it displayed.
7. The reader closes the client, and opens it again another day. reqman shows the artifact's pin.

**Alternative flows:**

- The reader reads on a phone. The pins stand in a line of their own, and going back brings the text to the front.
- After going back, the reader opens another artifact. reqman has nothing to go forward to any more.
- An artifact that a pin names is removed from the specification. Its pin says so until the reader removes it.

**Outcome:** the reader returns to what they read without searching for it again.

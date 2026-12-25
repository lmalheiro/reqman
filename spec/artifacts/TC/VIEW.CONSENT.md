---
version: 1
status: draft
title: The question before LaTeX draws
relationships:
  verify:
  - REQ-VIEW.CONSENT-01
  - FDS-VIEW.CONSENT-01
  - FDS-EDIT.NEWSPEC-02
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of the editor; client, on Windows 11, and on Debian 13 for the last step.

**Setup:** a clone of a specification that somebody else wrote, with a diagram in an artifact and another in a section.

**Steps:**

1. On a system that does not hold LaTeX, open the clone, and show the artifact. Expect the diagram's source with a note that reqman asks first, and LaTeX not started ([REQ-VIEW.CONSENT-01](../REQ/VIEW.CONSENT.md)). Check an edit of the artifact, and save it. Expect no question.
2. Open the question. Expect it to say what the macros can read, and why. Leave it, and expect nothing drawn. Open it again, and agree. Expect the diagram on display drawn, and that of the section once it shows ([FDS-VIEW.CONSENT-01](../FDS/VIEW.CONSENT.md)).
3. End reqman, and open the clone again. Expect its diagrams drawn, and no question. Open a copy of it in another directory. Expect the question.
4. Start a specification with reqman. Expect its diagrams drawn, and no question ([REQ-VIEW.CONSENT-01](../REQ/VIEW.CONSENT.md), [FDS-EDIT.NEWSPEC-02](../FDS/EDIT.NEWSPEC.md)).
5. Take the clone's line out of the list, and alter its diagram. Expect the question.
6. Make the list a file that reqman can neither read nor write, and agree. Expect the diagrams drawn, and a notice that the answer counts until reqman ends.
7. Share the editor, and sign in as an author. Expect no picture and no question, and the request that allows the drawings refused.
8. On such a system without LaTeX, open the clone. Expect the name of what is missing, and no question.
9. On a system that holds LaTeX, open the clone. Expect its diagrams drawn, no question, and no list written.

---
version: 3
status: draft
title: Passages drawn by LaTeX
relationships:
  verify:
  - FDS-VIEW.PICTURE-03
  - REQ-INTEROP.SANDBOX-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; client, for the display; on a machine with LaTeX, and on one without it.

**Steps:**

1. Draw each diagram and each formula of this specification. Expect each drawn as the published PDF shows it ([FDS-VIEW.PICTURE-03](../FDS/VIEW.PICTURE.md)).
2. Draw a diagram again, then once a comment in its source has changed, then once the preamble has. Expect LaTeX run for the last alone ([FDS-VIEW.PICTURE-03](../FDS/VIEW.PICTURE.md)).
3. Pick a text of a sequence diagram. Expect the line of the source that writes it shown ([FDS-VIEW.PICTURE-03](../FDS/VIEW.PICTURE.md)).
4. Draw a diagram whose third line uses a macro that nothing defines. Expect LaTeX's message with line 3, and the diagram's source in the place of the picture ([FDS-VIEW.PICTURE-03](../FDS/VIEW.PICTURE.md)).
5. Draw, in turn, a passage that reads a file outside the specification, one that has pdfTeX embed such a file in the PDF, one that writes a file outside the directory of its run, one that starts a program, and one that never ends. Expect the first four refused, the last stopped after 20 seconds, and nothing of the runs left on the machine ([REQ-INTEROP.SANDBOX-01](../REQ/INTEROP.SANDBOX.md)).
6. In a service that holds two accounts, draw in one a passage that reads a file of the other's specification. Expect it refused, and the run without a network ([REQ-INTEROP.SANDBOX-01](../REQ/INTEROP.SANDBOX.md)).
7. On the machine without LaTeX, open the specification. Expect each diagram as its source, with the name of what is missing, and all else displayed, edited and checked as on the other machine ([FDS-VIEW.PICTURE-03](../FDS/VIEW.PICTURE.md)).
8. On a system that cannot confine LaTeX, draw a diagram for the user of the workstation, who allowed it ([FDS-VIEW.CONSENT-01](../FDS/VIEW.CONSENT.md)), and for a person whom that user let in. Expect the first drawn, and the second refused, with the reason ([FDS-VIEW.PICTURE-03](../FDS/VIEW.PICTURE.md)).

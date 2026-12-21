---
version: 1
status: draft
title: Take a specification along
relationships:
  refine:
  - HLR-VIEW.DOWNLOAD-01
coverage:
  verify:
  - TC
---

A reader downloads the PDF of a specification from the client in which they read it, and knows whether it is as new as what the client displays.

**Actors:** a reader, a human user; an author, who edits the specification and has LaTeX build its PDF.

**Main flow:**

1. The author has LaTeX build the PDF, with the tools that they also use without reqman.
2. The reader has the specification open in a client. reqman shows that its PDF can be downloaded, and when it was built.
3. The reader downloads the PDF. reqman gives them the file that LaTeX built, and the reader prints it or sends it to a colleague.
4. The author edits an artifact. reqman shows the reader that the sources have changed since the PDF was built.
5. The author has the PDF built again. reqman shows the reader the new time, without a request of theirs.

**Alternative flows:**

- At step 2, no PDF has been built yet. reqman says so in the place where it would offer one.
- At step 3, LaTeX is at work on the next PDF. reqman says that it is not finished, and offers it as soon as it is.
- The reader reads on another machine, in an editor that the author shares ([HLR-TENANT.REMOTE-01](../HLR/TENANT.REMOTE.md)). They download the PDF as on the author's machine.

**Outcome:** the reader has the specification as a document, and knows whether it still says what the sources say.

---
version: 1
status: draft
title: Taking a specification along
relationships:
  verify:
  - UC-VIEW.DOWNLOAD-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; client, for the display.

**Setup:** the sample project on a workstation, open in a client, with no PDF built.

**Steps:**

1. First alternative flow: expect the client to say, where it offers the PDF, that there is none yet.
2. Main flow, steps 1 and 2: have LaTeX build the PDF. Expect the client to offer it, with the time at which it was built, without a request of its user.
3. Main flow, step 3: download the PDF. Expect the file that LaTeX built.
4. Main flow, step 4: edit an artifact. Expect the client to say that the files are newer than the PDF.
5. Main flow, step 5: have the PDF built again. Expect its new time, and the files said to be newer no longer.
6. Second alternative flow: have LaTeX build the PDF of a specification of several hundred pages. Expect the client to say that it is not finished while LaTeX writes it, and to offer it afterwards.
7. Third alternative flow: share the editor, and download the PDF as a reader on another machine. Expect the same file.

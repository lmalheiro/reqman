---
version: 1
status: draft
title: Building the PDF after an edit
relationships:
  verify:
  - UC-VIEW.BUILD-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; desktop client, on Windows 11 and on Debian 13.

**Setup:** a machine where nothing but reqman has been installed for the specification; a clone of the sample project, open in the client.

**Steps:**

1. Main flow, steps 1 and 2: edit an artifact, save the edit, and request a build from the menu of the project. On Windows, expect the question of the first alternative flow, agree, and expect the build to start without another request. Expect the pass and the page that it has come to.
2. Main flow, step 3, and second alternative flow: show other artifacts, and save an edit of another one. Expect neither to wait for the build.
3. Main flow, step 4: wait. Expect the new time of the PDF, without a request, and the sources said to be newer.
4. Main flow, step 5: download the PDF. Expect the first edit in it, and not the second one, with the diagrams of the artifacts and the tracing report.
5. Third alternative flow: request a build, and stop it. Expect the PDF of step 3.
6. Fourth alternative flow: write a macro that LaTeX does not know into the text of an artifact, save it, and request a build. Expect the message of the error, the artifact's name, and the PDF of step 3. Follow the name to the artifact, take the macro out, and request a build. Expect a new PDF.
7. Fifth alternative flow: share the editor. As an author on another machine, request a build. Expect it under way there, and on the screen of a reader who signed in, to whom no build is offered. Download the PDF as the reader.

---
version: 1
status: draft
title: PDF built, stopped and refused
relationships:
  verify:
  - FRE-VIEW.BUILDSAME-01
  - FRE-VIEW.BUILDSTATE-01
  - FRE-VIEW.BUILDFAIL-01
  - FRE-VIEW.BUILDKEEP-01
  - FRE-VIEW.BUILDSTOP-01
  - FRE-VIEW.BUILDWHO-01
  - REQ-VIEW.BUILDOWN-01
  - FDS-VIEW.BUILD-01
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of the editor; client, for what the page shows, and for step 11 on Windows 11.

**Setup:** a specification that reqman has started, with its sample, in a repository whose origin is on GitHub, and a file of code with two implementation markers.

**Steps:**

1. Build its PDF with `latexmk`, as its own build file has it. Keep the text of each page, and take away what the build left. Request a build from reqman. Expect the same text on each page, links from the markers to the code host ([FRE-VIEW.BUILDSAME-01](../FRE/VIEW.BUILDSAME.md)), and no other file of the project new or changed ([FDS-VIEW.BUILD-01](../FDS/VIEW.BUILD.md)).
2. Request the same build again. Expect a single pass, and the same text. Change the title of a chapter and that of an artifact, and request another. Expect the text that the first build of the changed sources gives ([FDS-VIEW.BUILD-01](../FDS/VIEW.BUILD.md)).
3. Put beside the main file a table of contents and fragments of the post-processor in which LaTeX stops. Request a build. Expect the same PDF ([FDS-VIEW.BUILD-01](../FDS/VIEW.BUILD.md)).
4. Put in the place of the project's build file and of its post-processor programs that leave a file behind. Name another such program in the settings of the repository, and have a macro start one. Request a build. Expect no file of theirs ([REQ-VIEW.BUILDOWN-01](../REQ/VIEW.BUILDOWN.md)).
5. On a system that holds LaTeX, have the document take in a file from outside the project. Expect no build to give a PDF that shows it ([REQ-INTEROP.SANDBOX-01](../REQ/INTEROP.SANDBOX.md)).
6. Ask for the state of the build while it is under way. Expect its pass and its page, which rise ([FRE-VIEW.BUILDSTATE-01](../FRE/VIEW.BUILDSTATE.md)). Request another. Expect no other started. Save an edit. Expect it saved meanwhile, and the PDF behind the sources once it is there ([FDS-VIEW.BUILD-01](../FDS/VIEW.BUILD.md)).
7. Write a macro that LaTeX does not know into an artifact, then into the text of a section, then into the preamble, and request a build each time. Expect the message of the error with the artifact, with the section, and with the file and the line ([FRE-VIEW.BUILDFAIL-01](../FRE/VIEW.BUILDFAIL.md)), and the PDF as it was ([FRE-VIEW.BUILDKEEP-01](../FRE/VIEW.BUILDKEEP.md)).
8. Stop a build. Expect its programs and its directory gone, and the PDF as it was ([FRE-VIEW.BUILDSTOP-01](../FRE/VIEW.BUILDSTOP.md), [FRE-VIEW.BUILDKEEP-01](../FRE/VIEW.BUILDKEEP.md)). End the service during another. Expect the same.
9. Share the editor. Request a build, and that it stop, without a session, as a reader and as an author. Expect the first two refused ([FRE-VIEW.BUILDWHO-01](../FRE/VIEW.BUILDWHO.md)).
10. On a system that does not hold LaTeX, request a build of a clone. Expect the question, and no program run. Agree. Expect the PDF. Share the editor there. Expect the request refused ([FDS-VIEW.BUILD-01](../FDS/VIEW.BUILD.md)).
11. On Windows, open the PDF in a program that keeps it from being replaced, and request a build. Expect the client to ask to have it closed there. Close it. Expect the new PDF, without another request ([FDS-VIEW.BUILD-01](../FDS/VIEW.BUILD.md)).
12. Refer to a label that the document does not have, and request a build. Expect the PDF, and the label in the notice ([FDS-VIEW.BUILD-01](../FDS/VIEW.BUILD.md)).

---
version: 1
status: draft
title: Names that lead out of a project
relationships:
  verify:
  - REQ-INTEROP.BOUNDS-01
  - REQ-INTEROP.ELSEWHERE-01
  - FDS-INTEROP.ELSEWHERE-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of `reqman-git`, of the import, of the core library and of the editor's session, and surfaces, for the commands; on Linux and on Windows, but for the links where a system lets no test make them.

**Setup:** a project with a small specification and, outside of its directory, files of the user's. No machine has the name that the project gives to another one.

**Steps:**

1. Name an input in each form that leads out: with more steps up than there are directories, from the root, on a drive, and on another machine, with slashes and with backslashes. Expect the reading stopped, with the file, the line and the name, and nothing looked for. Name one that lies beside the directory of the main file, within the project. Expect it read, and edited in its place ([REQ-INTEROP.BOUNDS-01](../REQ/INTEROP.BOUNDS.md)).
2. Put links in the place of an input, of the project file, of a file of source code, of the PDF, of an artifact in Markdown and of a file that a drawing takes in, which lead to a file of the user's, to another machine, into `.git`, in a circle, and a directory up behind another link. Expect none of them followed, neither as the editor opens the project, nor while it has the project open, nor by the commands, also where one starts in the directory above the project's. Put links that stay in the project. Expect them followed ([REQ-INTEROP.BOUNDS-01](../REQ/INTEROP.BOUNDS.md)).
3. Put links to the user's files where reqman is to write: beside a source, under the name that earlier releases gave to a new text; for the directory of a new specification; for that of the records; for that of an import and for that of its artifacts; and under the names of a published document, of its PDF and of the breaches as SARIF. Save an edit, start a specification, record a review, import, publish, and check. Expect the user's files as they were. Publish through a link of the user's own, outside of the project. Expect it followed ([REQ-INTEROP.BOUNDS-01](../REQ/INTEROP.BOUNDS.md)).
4. Have a setting of a repository, a setting in a file that it includes, its `.git`, its `commondir` and its list of shared objects name another machine, in each form that Windows takes, by themselves, through a link, and beside a byte that is no UTF-8. Have a link lead there from each of Git's directories. On Windows, expect Git not run there, and the reason. On another system, expect the repository read, since the name is one of its own files there. Have a project on a server name that server. Expect it read ([REQ-INTEROP.ELSEWHERE-01](../REQ/INTEROP.ELSEWHERE.md)).
5. In the body of an artifact, link to another machine and show a picture from there, with slashes and with backslashes. Expect their words in the HTML, without a link and without a picture ([FDS-INTEROP.ELSEWHERE-01](../FDS/INTEROP.ELSEWHERE.md)).
6. On Linux, trace what the editor and each command ask of the system for a project that names another machine wherever it can, and with a link to there in the place of each of its files and directories in turn. Expect no path among the requests that leads there, neither by its words nor through a link on its way ([REQ-INTEROP.ELSEWHERE-01](../REQ/INTEROP.ELSEWHERE.md)).

---
version: 1
status: draft
title: Following the names of a project
relationships:
  satisfy:
  - ADR-INTEROP.ELSEWHERE-01
  - REQ-INTEROP.BOUNDS-01
  - REQ-INTEROP.ELSEWHERE-01
  trace:
  - FDS-INTEROP.READ-01
  - FDS-INTEROP.GITREAD-02
  - FDS-ARCH.NOREPO-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman opens a file under a name that a project holds only once it knows that the name stays within the project's directory ([ADR-INTEROP.ELSEWHERE-01](../ADR/INTEROP.ELSEWHERE.md)).

**Steps:**

1. Inputs: put the name of an input behind the directory of the main file, and go through its steps as words, where `..` goes a directory up. If it goes above the project's directory, or starts at the root, at a drive or at another machine, stop the reading, and look for nothing ([FDS-INTEROP.READ-01](INTEROP.READ.md)).
2. Links: before opening a file of the project, go along its path from the project's directory, step by step. Where a step is a link, go on with what the link says, from where it stands, through 40 links at most. Take the file where this ends. Refuse it where that is outside of the directory, or in what Git keeps in `.git`. Refuse a path that goes a directory up behind a link, too: Windows takes `link/../x` for `x`, while other systems go through the link first. On Windows, refuse a step that holds a colon: it names a drive, or a stream beside the text of a file.
3. Files: do so for every file that reqman reads, watches or writes for the project: the sources, the project file, the file of external links, the source code with its citations, the PDF, the specification converted to Markdown with its records, and the files of a new specification. Do so for those that the system lets LaTeX read ([FDS-VIEW.PICTURE-03](VIEW.PICTURE.md)). Go into no directory that is a link to list the files in it. A command writes some files where its user says or, if they say nothing, under a name of its own, such as the published document. Go along these paths too, and follow a link that lies in the project only as far as it stays there. The links outside of the project are the user's own.
4. Repositories: on Windows, before Git runs in a repository, go along each name by which Git finds the rest of it: in `.git`, where that is a file, in `commondir`, and in the list of the objects that it shares with others. Read these files byte by byte, as Git does. Read out its settings, and those that they include, and go along the value of each as if it were a path. Do not run Git there in any of these cases:

   - A name is of another machine than the project's own, or goes through a link that leads to one.
   - A link stands in the place of `.gitmodules`, or anywhere among the files of Git's: a reference can name each of these.
   - Git could find another file than reqman does: under a name that is no text in UTF-8 or that goes a directory up behind a link; behind a link, for settings that are included and for shared objects; among the files of Git's installation; or with a user whom the name gives.
   - The references, or the tables that hold them, lie outside of the repository.

   Have Git pass over an index of several packs, which could name other files. The address of another repository does not count, since Git fetches nothing ([FDS-INTEROP.GITREAD-02](INTEROP.GITREAD.md)), and neither does the name or the mail address of a person. Go along a path that the user gives in the same way, and refuse it if a link on it leads to another machine.
5. Saving: write a text into a new file, in the directory of the one that it replaces and under a name drawn at random. Give it the rights of the other, and have it take its place.
6. Addresses: in the HTML of a text, make a link of an address of the web, of a mail address, and of a place near the document's own. Make none of an address that starts with two slashes, whichever way they lean: for a document on the disk, a browser takes it for a file of another machine. Show the words of a picture in its place where its address is such a one.

**Failures:** an input that leads out stops the reading, with the file and the line, and so does a source or a project file behind a link that leads out, with its name. A file of source code or a PDF behind such a link counts as missing. Where LaTeX ends at one, the message names it. Where a file to be written lies behind one, the operation stops before it writes anything. Where Git does not run in a repository, the specification is for reading alone ([FDS-ARCH.NOREPO-02](ARCH.NOREPO.md)), and the reason names what leads elsewhere.

**Invariants:** reqman asks the system for nothing under a name before it knows where the name leads. But for step 4, every system takes the same steps.

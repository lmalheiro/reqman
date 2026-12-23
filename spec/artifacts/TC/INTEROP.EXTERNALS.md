---
version: 1
status: draft
title: Links outside the repository
relationships:
  verify:
  - FDS-INTEROP.EXTERNALS-01
  - FRE-VIEW.EXTERNAL-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library, of the command `reqman` and of the editor's session, and a run of the editor in a browser.

**Setup:** a small specification in LaTeX, whose file of external links holds a row from an implementation's identifier to a design that asks for an implementation, a row from a requirement to a standard with the address of its web page, and a row whose kind is no relationship kind.

**Steps:**

1. Read the specification. Expect the design's obligation met by the first row, and the third row reported at its line ([FDS-INTEROP.EXTERNALS-01](../FDS/INTEROP.EXTERNALS.md)).
2. Let the first row name an earlier version of the design, then an artifact that does not exist. Expect each reported as a reference would be, the first with the current identifier, and the obligation unmet.
3. Display the design and the requirement. Expect each with its row, the row's kind and the other end's words, and the standard's words leading to its page ([FRE-VIEW.EXTERNAL-01](../FRE/VIEW.EXTERNAL.md)).
4. Rename the design in the editor. Expect the first row to name it by its new key, at its version. Alter the design's text. Expect the row to keep the version that it named, and to be reported. Alter the requirement's text, and expect the second row to follow it.
5. Import the specification into Markdown. Expect the rows in the copy, and the commands' checks to count them as the editor does.

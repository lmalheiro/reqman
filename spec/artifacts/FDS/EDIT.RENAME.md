---
version: 2
status: draft
title: Renaming an artifact
relationships:
  satisfy:
  - ADR-EDIT.RENAME-01
  trace:
  - FDS-EDIT.INPLACE-04
  - FDS-IMPACT.GENERATE-01
  - FDS-INTEROP.READ-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A renamed artifact keeps its former keys in a line of comment, through which reqman pairs it with what it was ([ADR-EDIT.RENAME-01](../ADR/EDIT.RENAME.md)).

**Steps:**

1. The record: the line right under the header of an environment, where nothing follows the title, that holds `%`, the word `formerly` and keys apart by commas, the earliest first. Any other line there belongs to the body. The reading takes the keys as the artifact's former keys ([FDS-INTEROP.READ-01](INTEROP.READ.md)), and the copy in Markdown writes them as the list `formerly` of the front matter.
2. The form: the type and the SUBID are fields of every artifact's form. The check of a draft that changes them gives the identifier that the artifact would take, and how many references, in how many files, would follow ([FDS-EDIT.VALIDATE-03](EDIT.VALIDATE.md)). A key that another artifact has, or keeps as a former key, is refused at the field of the identifier.
3. Writing: the service writes the header with the new identifier, at the version of step 5. It adds the earlier key to the record if the main line holds it, takes out of the record the key that the artifact takes back, and removes a record that keeps no key. What stood after the title on the header's line goes under the record. Every reference to the earlier identifier, or to an earlier version of the artifact, takes the new one, in every file, in the same edit ([FDS-EDIT.INPLACE-04](EDIT.INPLACE.md)).
4. Pairing: each artifact of a change set's head is paired with the one of its base that has its key or, failing that, with the one that has the latest of its former keys that the head leaves free. An artifact of the base that none pairs with was removed.
5. Comparing: the title and the body are compared with each reference reduced to its target's key, and each key of the base to the one of the artifact paired with it. An artifact that differs takes the version after its base's, and one that does not keeps its base's ([FDS-IMPACT.GENERATE-01](IMPACT.GENERATE.md)). The marks compare the states of the log in the same way ([FDS-IMPACT.MARKS-01](IMPACT.MARKS.md)): a rename marks no dependent, and a mark or a review that names an earlier key holds for the artifact.
6. Checking: an artifact of the head that pairs with none of the base, and has the title and the body of one that the head no longer holds, was renamed by hand; so was one whose file in the copy in Markdown was renamed. Without the earlier key in its record, each is a breach. So are a former key that an artifact has as its key or that two keep, and a reference or a citation that names a former key. The last two say the current identifier.
7. Following: the history of an artifact follows its former keys back through the log. The commands and the tools that take an identifier, and the page, take a former key for the artifact that keeps it, and the page writes the current key into an address or a pin that names a former one.

**Invariants:** a rename changes the header, the record and the references, and nothing else. Undoing it gives the files their earlier bytes.

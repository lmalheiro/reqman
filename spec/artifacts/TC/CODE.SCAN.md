---
version: 4
status: draft
title: Scanning for citations
relationships:
  verify:
  - FRE-CODE.MARKERS-01
  - FRE-CODE.TESTNAMES-01
  - FRE-CODE.TRANSMARK-01
  - FRE-CODE.CITEFILES-04
  - FDS-CODE.SCAN-04
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; surfaces, for the scan of `reqman check`.

**Setup:** a repository that holds implementation markers, with and without a note, in Rust, Python and YAML files; a line that holds a marker after code; a test named after a test case in the project's form; a transition marker; identifiers in a Markdown file and in a file without an extension; a binary file; a directory that the project excludes; directories `.claude` and `.agents` at the root and others in a subdirectory, each with a skill whose examples cite identifiers that no artifact bears; the specification's directory, whose files name artifacts and earlier versions; and, in the working copy, a file that Git ignores.

**Steps:**

1. Scan the repository. Expect each artifact that a marker names linked with the relationship that the marker declares, and the line with code before its marker taken as a mention, not as a marker ([FRE-CODE.MARKERS-01](../FRE/CODE.MARKERS.md)).
2. Expect the test case linked as verified by the test ([FRE-CODE.TESTNAMES-01](../FRE/CODE.TESTNAMES.md)).
3. Expect the transition marker taken as a transition, with its state before, its state after and its function ([FRE-CODE.TRANSMARK-01](../FRE/CODE.TRANSMARK.md)).
4. Expect citations found in every text file, whatever its extension, and none in the excluded directory, in the directories `.claude` and `.agents`, in the specification's directory, in the ignored file or in the binary file ([FRE-CODE.CITEFILES-04](../FRE/CODE.CITEFILES.md), [FDS-CODE.SCAN-04](../FDS/CODE.SCAN.md)).
5. Commit a change to two files, and scan again. Expect only those two files read, and an index equal to that of a full scan ([FDS-CODE.SCAN-04](../FDS/CODE.SCAN.md)).

---
version: 1
status: draft
title: Moving to a later release
relationships:
  satisfy:
  - ADR-SCOPE.MIGRATION-01
  trace:
  - SDS-MODEL.STORE-02
  - SDS-INTEROP.LAYOUT-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A project moves to a later release of reqman through the command `reqman migrate`, which converts its files or its store's data, checks the result, and changes nothing unless the check passes ([ADR-SCOPE.MIGRATION-01](../ADR/SCOPE.MIGRATION.md)).

**Steps:**

1. In a repository: the command reads every file of the specification with the reader of the format version that the project file names, and writes it in the later release's format, the project file naming the new format version and the later release.
2. In the store: the command runs, under a role of its own, one transaction that changes the tables and converts every log entry, change set, release and record of every project to the later release's format.
3. Before it commits, the command compares the result with the earlier state: the numbers of artifact versions, section states, change sets, releases and records, and each project's report of checks, must be equal.
4. If they are, the files are committed on a new branch, to be merged as any other, and the store's transaction commits. Otherwise no branch is written, the transaction is rolled back, and the command names the element whose conversion or comparison failed ([FRE-SCOPE.ROLLBACK-01](../FRE/SCOPE.ROLLBACK.md)).

**Invariants:** the repository's history is never rewritten: earlier versions stay in the formats they were written in, which the later release reads ([FRE-SCOPE.CARRY-01](../FRE/SCOPE.CARRY.md)). The core library holds a sample specification in each format that a release has written, and its tests read each one.

---
version: 1
status: draft
title: Old formats read, history kept
relationships:
  satisfy:
  - FRE-SCOPE.CARRY-01
  - FRE-SCOPE.ROLLBACK-01
  trace:
  - ADR-MODEL.LOG-02
  - ADR-INTEROP.FORMAT-02
coverage:
  satisfy:
  - FDS
---

**Decision:** each release of reqman reads every format that the releases before it wrote. The project file names the version of the format of its files, and each record and each entry of the log carries the version in which it was written. A move to a later release converts the current files and the store's data, and never rewrites the repository's history.

- In the repository, the move is one change set that writes the files in the new format, on a branch merged like any other. Earlier versions stay in their own formats, which the later release reads ([FRE-SCOPE.CARRY-01](../FRE/SCOPE.CARRY.md)).
- In the store, the move converts every version of every artifact, every state of every section, the change sets with their authors, provenance and times, the releases and the records, in one transaction, as PostgreSQL's transactional changes of schema allow ([FRE-SCOPE.CARRY-01](../FRE/SCOPE.CARRY.md)).
- Before it takes effect, the move checks its result: the numbers of versions, change sets, releases and records, and the report of the checks, must equal those of the earlier release. If a conversion or the comparison fails, nothing takes effect: the branch is not merged, or the transaction is rolled back, and reqman names the element that failed ([FRE-SCOPE.ROLLBACK-01](../FRE/SCOPE.ROLLBACK.md)).

**Context:** [HLR-SCOPE.MIGRATE-01](../HLR/SCOPE.MIGRATE.md) carries a project into a later release without loss, and reqman's own specification moves with each release ([HLR-SCOPE.SELFHOST-01](../HLR/SCOPE.SELFHOST.md)).

**Alternatives:**

- Rewriting the repository's history in the new format: one format to read, but every commit of the project would change, and every clone with it.
- A format that never changes: nothing to move, but nothing could be added to it.

**Consequences:** the readers of old formats stay in the core library, tested against samples of every format released. reqman's own specification is the first to move, at each release.

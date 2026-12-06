---
version: 1
status: draft
title: Converting files and stored data
relationships:
  verify:
  - FDS-SCOPE.MIGRATE-01
  - FRE-SCOPE.CARRY-01
  - FRE-SCOPE.ROLLBACK-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; surfaces, for the command `reqman migrate`, with a repository and with a store on PostgreSQL and on SQLite.

**Setup:** the core library's sample specifications, one in each format that a release has written; the sample project in a repository, in the format of the release before the one under test, with earlier commits in older formats; and a store that holds the sample project in two accounts.

**Steps:**

1. Read each sample specification. Expect each read without a breach, and each to yield the same state as the sample in the latest format ([FDS-SCOPE.MIGRATE-01](../FDS/SCOPE.MIGRATE.md)).
2. Run the command in the repository. Expect a new branch whose files are in the later format, whose project file names that format and the later release, and on which no earlier commit is rewritten ([FDS-SCOPE.MIGRATE-01](../FDS/SCOPE.MIGRATE.md)).
3. On that branch, compare each version of each artifact, each earlier state of each section, each change set with its author, provenance and time, each release, and each suspect mark, review, conflict, finding and thread with those before the move. Expect them equal ([FRE-SCOPE.CARRY-01](../FRE/SCOPE.CARRY.md)).
4. Run the command on the store. Expect, in each project, the same numbers of artifact versions, section states, change sets, releases and records as before, and the same report of checks ([FRE-SCOPE.CARRY-01](../FRE/SCOPE.CARRY.md)).
5. Repeat steps 2 and 4 with one record altered so that it cannot be converted. Expect no branch written, the store's transaction rolled back, the project unchanged in the earlier release, and the record named ([FRE-SCOPE.ROLLBACK-01](../FRE/SCOPE.ROLLBACK.md)).
6. Repeat step 4 with a build of the command, for tests only, whose conversion drops one log entry. Expect the comparison to fail, the transaction rolled back, and the log entry named ([FRE-SCOPE.ROLLBACK-01](../FRE/SCOPE.ROLLBACK.md)).

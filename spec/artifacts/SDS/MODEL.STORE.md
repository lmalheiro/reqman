---
version: 3
status: draft
title: Log and records in the store
relationships:
  satisfy:
  - ADR-MODEL.LOG-02
  - ADR-MODEL.RECORDS-01
  trace:
  - SDS-TENANT.SCHEMA-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

From the release after the bootstrap release, the store holds each specification as the log of its accepted change sets, with its records beside it ([ADR-MODEL.LOG-02](../ADR/MODEL.LOG.md), [ADR-MODEL.RECORDS-01](../ADR/MODEL.RECORDS.md)). The same tables serve PostgreSQL in a cloud and SQLite on a workstation, and each row of an account's data carries its account ([SDS-TENANT.SCHEMA-02](TENANT.SCHEMA.md)).

**Elements:**

- `change_sets`: each change set's author, the agent and the user on whose behalf it acted, a description, the times of its submission and of its acceptance or rejection, the position of the log from which it started, and the digest of its revision.
- `change_set_edits`: the edits of each change set, each marked as its author's or as generated, with the version or state from which it started.
- `log_entries`: one row per artifact or section that an accepted change set changes, numbered in sequence within its project, with the change set, the key, the version, the complete text as it then reads, and the version of its format.
- `source_files`: one row per source file that an accepted change set changes, with its path, the position of the log and its complete text. It keeps what stands outside the artifacts and the sections, such as the preamble and the comments, and is what the sync commits ([FDS-INTEROP.SYNC-02](../FDS/INTEROP.SYNC.md)).
- `records`: one row per record, with its identifier, its kind, the record it follows, the artifacts it concerns by key and version, its author, its time, its content and the version of its format.
- `releases`: each release's label, its tag, and the position of the log that it marks.
- Indexes that the service derives from the log and the records, and can drop and build again: the current version of each artifact, the open suspect marks, the open items, and the citations of each artifact.
- `jobs`, `events` and `leases`, for the job queue, the event channel and the sync workers.

**Invariants:** the instances may insert rows into `log_entries`, `source_files` and `records`, but neither update nor delete them: in PostgreSQL, by the grants of the role with which they reach the database; in SQLite, by triggers that abort an update or a delete. Only a migration converts them ([FDS-SCOPE.MIGRATE-01](../FDS/SCOPE.MIGRATE.md)), in PostgreSQL under a role of its own, and in SQLite with the triggers dropped while it runs. The derived indexes, built again from the log and the records, equal those that the service has kept current. In the bootstrap release, the store holds no log and no records, which the repository holds ([SDS-INTEROP.LAYOUT-03](INTEROP.LAYOUT.md)), but only what it can derive from them, besides its queue, its events and the agents' tokens.

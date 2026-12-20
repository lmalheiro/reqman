---
version: 2
status: draft
title: History as a log of change sets
relationships:
  satisfy:
  - FRE-MODEL.PAST-01
  - FRE-MODEL.UNDONE-02
  - FRE-COLLAB.ATOMIC-01
  - FRE-COLLAB.RECORD-01
  - FRE-IMPACT.REFPAST-01
  trace:
  - ADR-ARCH.STORAGE-03
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** every accepted change set is appended, whole, to a log that is never rewritten: its author, provenance, description and times, the complete new state of each artifact and narrative section that it changes, and the new text of each source file that holds one of them. The current state of a specification is derived from the log. In the bootstrap release, the history of the repository's main line is the log, and an earlier version is read from the revision that produced it.

- A change set is accepted in one transaction, which applies all its edits or none ([FRE-COLLAB.ATOMIC-01](../FRE/COLLAB.ATOMIC.md)), and records its author, description and times ([FRE-COLLAB.RECORD-01](../FRE/COLLAB.RECORD.md)).
- At acceptance, an artifact whose title and body equal those of the version it started from keeps that version ([FRE-MODEL.UNDONE-02](../FRE/MODEL.UNDONE.md)).
- An earlier version or section state is read from the log, with the change set that produced it ([FRE-MODEL.PAST-01](../FRE/MODEL.PAST.md)).
- An update of references writes the referencing artifact's new state as a new entry; no entry is ever changed, so the history keeps its references ([FRE-IMPACT.REFPAST-01](../FRE/IMPACT.REFPAST.md)).

**Context:** the history of every artifact must stay readable ([HLR-MODEL.HISTORY-01](../HLR/MODEL.HISTORY.md)), change sets apply as a whole ([HLR-COLLAB.CHANGESET-01](../HLR/COLLAB.CHANGESET.md)), and an accepted change set must survive failures ([HLR-ARCH.DURABLE-01](../HLR/ARCH.DURABLE.md)).

**Alternatives:**

- The current state, with a trail of differences: smaller, but an old version is rebuilt by replaying differences, and an error in one spoils all that follow.
- Git as the log in every release: right for the bootstrap release, but at service scale every history query would go to Git, and records do not fit its model.

**Consequences:** storage grows with each version; artifacts are short texts, and the log stays small beside the code it governs. The log is what a move to a later release converts ([ADR-SCOPE.MIGRATION-01](SCOPE.MIGRATION.md)) and what the two copies of a specification exchange ([ADR-INTEROP.SYNC-01](INTEROP.SYNC.md)). Its invariants under concurrent acceptance are a candidate for a TLA+ model ([the TLA+ appendix](../../sections/formal-verification-with-tla.md)).

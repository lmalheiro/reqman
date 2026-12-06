---
version: 1
status: draft
title: Records beside the text
relationships:
  satisfy:
  - FRE-CHECK.FINDING-01
  - FRE-CHECK.RESOLVE-01
  - FRE-CHECK.OUTDATED-01
  - FRE-CONFLICT.REPORTED-01
  - FRE-CONFLICT.DISMISS-01
  - FRE-CONFLICT.RESOLVE-01
  - FRE-CONFLICT.CLOSE-01
  trace:
  - ADR-ARCH.STORAGE-02
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** what a specification holds besides its text is kept as records: the reviews of suspect artifacts, findings and their resolutions, candidate conflicts and their confirmation or dismissal, the resolutions of conflicts, threads and their messages, and the runs of tests. A record is written once and never changed. It names the artifacts it concerns by key and version, and the record it follows, if any. A later state, such as a resolution, a dismissal, an approval or the reopening of a thread, is a further record that follows the first. What is open, such as an open finding, an unconfirmed candidate or an open conflict, is derived from the records.

- A finding records the artifact and the version it is made on, the rule breached, the words concerned, the fix proposed if any, its author and the time ([FRE-CHECK.FINDING-01](../FRE/CHECK.FINDING.md)). Its resolution, a record that follows it, names the change set that removes the breach or the reason that the statement stands, the user and the time ([FRE-CHECK.RESOLVE-01](../FRE/CHECK.RESOLVE.md)). A finding names the version it was made on, so it stays open, shown as made on that version, when the artifact takes a new one ([FRE-CHECK.OUTDATED-01](../FRE/CHECK.OUTDATED.md)).
- A candidate conflict records its two artifacts and their versions, the user or the check that reported it, and the reason given ([FRE-CONFLICT.REPORTED-01](../FRE/CONFLICT.REPORTED.md)). A dismissal names both versions; a check leaves unreported a candidate whose two artifacts a dismissal names at their current versions ([FRE-CONFLICT.DISMISS-01](../FRE/CONFLICT.DISMISS.md)).
- The resolution of a conflict records the user, the time, and either the change set that removes the conflict or the decision that accepts it, with its reasons ([FRE-CONFLICT.RESOLVE-01](../FRE/CONFLICT.RESOLVE.md)). A resolution that names a change set closes the conflict only once that change set is accepted ([FRE-CONFLICT.CLOSE-01](../FRE/CONFLICT.CLOSE.md)).

In the bootstrap release, records are files in the specification's directory, one per record, each under a name that no other record takes. From a later release, they are rows of the store, which cross to the repository as files ([ADR-INTEROP.SYNC-01](INTEROP.SYNC.md)); test runs stay in the store only. Suspect marks are not records: they are derived from the log and the reviews ([ADR-IMPACT.SUSPECT-02](IMPACT.SUSPECT.md)), and so are the candidate conflicts that checks detect, until a user confirms or dismisses them ([ADR-MODEL.PARAMETERS-01](MODEL.PARAMETERS.md)).

**Context:** the note of [HLR-INTEROP.VCS-01](../HLR/INTEROP.VCS.md) asks how reqman keeps, while the repository holds the only copy, what is not text of the specification: suspect marks, conflicts, reviews, findings, threads and provenance. [HLR-CHECK.FINDINGS-01](../HLR/CHECK.FINDINGS.md), [HLR-CONFLICT.CANDIDATE-01](../HLR/CONFLICT.CANDIDATE.md) and [HLR-CONFLICT.RECORD-01](../HLR/CONFLICT.RECORD.md) keep items open until a user closes them.

**Alternatives:**

- Records that change in place, such as a finding with a status: fewer files, but two users who act on one finding on two branches make a merge conflict, and the record's history is lost.
- One file per artifact holding all its records: easy to find, but every review and every message would edit a shared file.
- Records in a database of the workstation: rejected with the storage of the bootstrap release ([ADR-ARCH.STORAGE-02](ARCH.STORAGE.md)).

**Consequences:** records are only ever added, so branches that add records merge without conflict, and a record's history is its chain of followers. Deriving what is open means reading every record of a project, so the service keeps an index, which it can rebuild from the records. Provenance is not a record: it belongs to the change set ([ADR-MODEL.LOG-01](MODEL.LOG.md)).

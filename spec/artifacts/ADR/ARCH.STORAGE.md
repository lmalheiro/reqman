---
version: 3
status: draft
title: Repository first, then a store
relationships:
  satisfy:
  - HLR-INTEROP.VCS-01
  - HLR-INTEROP.EXTERNAL-01
  - HLR-INTEROP.SYNC-01
  - HLR-ARCH.TIERS-01
  - HLR-ARCH.DURABLE-01
  - FRE-AGENT.REPOPROV-01
  - FRE-INTEROP.NOTICED-01
  trace:
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:**

- In the bootstrap release, a specification's repository is its only store. Its artifacts and narrative sections stand in files in the format of [ADR-INTEROP.FORMAT-02](INTEROP.FORMAT.md). Its records, such as reviews, findings and conflicts, are files too, one per record, and its suspect marks are derived from its history and its reviews ([ADR-MODEL.RECORDS-01](MODEL.RECORDS.md)). The service runs on the developer's workstation and reads and writes a clone of the repository.
- A change made in the repository becomes one change set when it reaches the main line: the merge of a pull request, or a commit made on the main line itself. The change set's provenance comes from those commits: their authors, and the agents that the commits name as co-authors.
- From a later release, the service also holds each specification in its store, as the log of accepted change sets ([ADR-MODEL.LOG-02](MODEL.LOG.md)), and keeps it in step with the repository ([ADR-INTEROP.SYNC-01](INTEROP.SYNC.md)). The repository remains the copy that code reviews and releases see.

**Context:** [HLR-INTEROP.VCS-01](../HLR/INTEROP.VCS.md) keeps a specification in its repository, [HLR-INTEROP.EXTERNAL-01](../HLR/INTEROP.EXTERNAL.md) takes changes made there as change sets, and [HLR-INTEROP.SYNC-01](../HLR/INTEROP.SYNC.md) keeps a second copy in the service from a later release. [HLR-ARCH.DURABLE-01](../HLR/ARCH.DURABLE.md) forbids losing an accepted change set.

**Alternatives:**

- The repository as the only store in every release: nothing to keep in step, but every request of every user would go to Git, and so would every record.
- Records in a database on the workstation in the bootstrap release: simpler, but lost with the workstation, unseen in review, and not shared by two developers.
- Each commit as a change set: a finer history, but the commits inside a pull request are work in progress. Review and approval apply to the pull request, so its merge matches acceptance.
- Records beside the artifacts, in the same files: fewer files, but each review would edit the text of the specification, and two reviews of one artifact would conflict.

**Consequences:** a change set counts as accepted once the main line that holds it is pushed to the repository's origin, or, from the later release, once the store's transaction commits ([REQ-ARCH.COMMIT-01](../REQ/ARCH.COMMIT.md)). Merges and squashed merges are both one change set: the difference between the main line before and after. Agents must name themselves in their commits, as the commits of reqman's own repository do. The desktop client works on a local clone ([REQ-ARCH.LOCALREPO-01](../REQ/ARCH.LOCALREPO.md)).

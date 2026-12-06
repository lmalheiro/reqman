---
version: 1
status: draft
title: Threads keyed by artifact
relationships:
  satisfy:
  - FRE-COLLAB.THREADVERSIONS-01
  - FRE-COLLAB.THREADRESOLVE-01
  - FRE-COLLAB.MENTION-01
  trace:
  - ADR-MODEL.RECORDS-01
coverage:
  satisfy:
  - FDS
---

**Decision:** a thread and each of its messages are records ([ADR-MODEL.RECORDS-01](MODEL.RECORDS.md)). A thread names its artifact by key, not by version, so it follows the artifact through its versions; each message records the version on which it was posted, which the thread shows ([FRE-COLLAB.THREADVERSIONS-01](../FRE/COLLAB.THREADVERSIONS.md)). Resolving a thread, and reopening it, are records that follow it ([FRE-COLLAB.THREADRESOLVE-01](../FRE/COLLAB.THREADRESOLVE.md)). A message mentions users by name, after an at sign. reqman notifies those users, and those who have posted in the thread, in the clients, through the event channel and a list of notifications, and by e-mail where the operator sets it up and the user wishes ([FRE-COLLAB.MENTION-01](../FRE/COLLAB.MENTION.md)). Messages are plain text, as the stakeholder wants at first.

**Context:** [HLR-COLLAB.DISCUSS-01](../HLR/COLLAB.DISCUSS.md).

**Alternatives:**

- The code host's discussions: nothing to build, but they attach to pull requests, not to artifacts, and do not exist where the service holds the specification.
- Threads keyed by version: exact, but the discussion of an artifact would scatter over its versions.

**Consequences:** notifications are records too, kept until their reader has seen them.

---
version: 1
status: draft
title: Jobs of a failed instance rerun
relationships:
  deriveReqt:
  - HLR-ARCH.FAULT-01
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

IF an instance of the reqman service fails while it runs a job, THEN the service shall run the job on another instance.

A job is work that the service does apart from the request that asked for it, such as the checks of a large specification, the layout of a graph, the reading of source code, or a publication.

*Rationale:* [HLR-ARCH.FAULT-01](../HLR/ARCH.FAULT.md) serves the requests sent after a failure; a job that the failure interrupted is part of the answer to an earlier one. [ADR-ARCH.TIERS-01](../ADR/ARCH.TIERS.md) takes jobs from a queue in the store, from which another instance can take them again.

---
version: 2
status: draft
title: Running the checks
relationships:
  satisfy:
  - ADR-CHECK.RULES-01
  trace:
  - SDS-CHECK.REGISTRY-02
  - SDS-CHECK.DIAGNOSTIC-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The checks of a specification take the same steps in the service, in the reqman program and in the clients ([ADR-CHECK.RULES-01](../ADR/CHECK.RULES.md)).

**Steps:**

1. Read the state: from the store's log, from a revision of the repository, or from a working copy. The reading reports each file that breaks its schema.
2. Resolve the project's rules from the registry and the project file ([SDS-CHECK.REGISTRY-02](../SDS/CHECK.REGISTRY.md)).
3. Run each rule that is on. The rules are independent: the service and the program run them in parallel, and a client runs them in turn.
4. Evaluate the coverage obligations as [FRE-MODEL.MET-01](../FRE/MODEL.MET.md) defines them, and list the unaccounted artifacts and the orphans.
5. Add the open items ([FDS-MODEL.OPENITEMS-02](MODEL.OPENITEMS.md), [FDS-IMPACT.MARKS-01](IMPACT.MARKS.md)) and the breaches that the citation index yields ([FDS-CODE.SCAN-03](CODE.SCAN.md)).
6. Mark each diagnostic as blocking or not, as the project sets, compute its fingerprint, and assemble the report ([SDS-CHECK.DIAGNOSTIC-01](../SDS/CHECK.DIAGNOSTIC.md)).

**Invariants:** the same state and the same rules give the same report in every tier. In the service, each request for checks runs as a job ([FDS-ARCH.JOBQUEUE-01](ARCH.JOBQUEUE.md)), whose result the user receives when it ends.

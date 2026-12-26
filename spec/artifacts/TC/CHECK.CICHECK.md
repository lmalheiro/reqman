---
version: 3
status: draft
title: The CI check, base and head
relationships:
  verify:
  - FRE-CHECK.BASELINE-01
  - FRE-CHECK.CIREPORT-01
  - FRE-CHECK.LOCAL-01
  - FRE-CONFLICT.HUMAN-01
  - FDS-CHECK.CICHECK-03
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces, for `reqman check`, with a repository in the fixtures.

**Steps:**

1. Run the command at a release other than the one that the project file pins. Expect it stopped, naming both releases ([FDS-CHECK.CICHECK-03](../FDS/CHECK.CICHECK.md)).
2. On a base that holds one breach, check a change that brings in two others, one of them blocking. Expect the two reported, with the artifact or the source location of each, the base's breach not reported, and the command failed ([FRE-CHECK.CIREPORT-01](../FRE/CHECK.CIREPORT.md), [FRE-CHECK.BASELINE-01](../FRE/CHECK.BASELINE.md)).
3. Check a change that moves the lines of the base's breach without altering it, one that gives an artifact that the breach names its next version, one that renames such an artifact, and one that brings in a second breach with the same rule, artifact and words as the base's. Expect nothing brought in by the first three, and one breach by the last ([FRE-CHECK.BASELINE-01](../FRE/CHECK.BASELINE.md), [FDS-CHECK.CICHECK-03](../FDS/CHECK.CICHECK.md)).
4. Check the same change twice. Expect the second run to take the base from the cache, and to read only the files that the change alters ([FDS-CHECK.CICHECK-03](../FDS/CHECK.CICHECK.md)).
5. Validate the SARIF output against the schema of SARIF 2.1.0. Expect it valid ([FDS-CHECK.CICHECK-03](../FDS/CHECK.CICHECK.md)).
6. Check a change whose commits name an agent as co-author and that adds the resolution of a conflict, and the same change without the agent. Expect the first failed, naming the record, and the second passed ([FRE-CONFLICT.HUMAN-01](../FRE/CONFLICT.HUMAN.md)).
7. Run the command at the same release, with the same two revisions, on a developer's workstation under each supported system. Expect the breaches and the result that continuous integration reported ([FRE-CHECK.LOCAL-01](../FRE/CHECK.LOCAL.md)).

---
version: 1
status: draft
title: Findings and their resolution
relationships:
  verify:
  - FRE-CHECK.FINDING-01
  - FRE-CHECK.OUTDATED-01
  - FRE-CHECK.RESOLVE-01
coverage:
  satisfy:
  - IMP
---

**Method:** API.

**Steps:**

1. Record a finding with its rule, its words and a fix. Expect it read back with the artifact and version it is made on, the rule, the words, the fix, its author and its time ([FRE-CHECK.FINDING-01](../FRE/CHECK.FINDING.md)).
2. Give the artifact a new version. Expect the finding open, shown as made on the earlier version ([FRE-CHECK.OUTDATED-01](../FRE/CHECK.OUTDATED.md)).
3. Resolve one finding with the change set that removes the breach, and another with a reason. Expect each resolution read back with its change set or reason, the user who resolved it, and the time ([FRE-CHECK.RESOLVE-01](../FRE/CHECK.RESOLVE.md)).

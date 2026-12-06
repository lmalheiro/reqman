---
version: 1
status: draft
title: Adopting rules and settings
relationships:
  verify:
  - FRE-CHECK.ADOPT-01
  - FRE-CHECK.SETTINGS-01
  - FRE-CHECK.RULECHANGE-01
  - SDS-CHECK.REGISTRY-02
coverage:
  satisfy:
  - IMP
---

**Method:** API; crate tests of the core library.

**Steps:**

1. Create a project. Expect its rules to be those of the registry, each in its default state ([SDS-CHECK.REGISTRY-02](../SDS/CHECK.REGISTRY.md)).
2. In a change set, turn a rule off, turn another on, mark one blocking and another not, and change the list of vague terms, the list of escape clauses, the longest title and the roles allowed at an end of a relationship kind. Expect the checks unchanged while the change set is under review ([FRE-CHECK.RULECHANGE-01](../FRE/CHECK.RULECHANGE.md)), and, once it is accepted, following each change ([FRE-CHECK.ADOPT-01](../FRE/CHECK.ADOPT.md), [FRE-CHECK.SETTINGS-01](../FRE/CHECK.SETTINGS.md)).
3. List the operations of the API. Expect none that changes a project's rules or settings other than through a change set ([FRE-CHECK.RULECHANGE-01](../FRE/CHECK.RULECHANGE.md)).
4. Check a project whose project file records an earlier release than the one under test. Expect each default rule that a later release added to be off ([SDS-CHECK.REGISTRY-02](../SDS/CHECK.REGISTRY.md)).
5. For each rule of the registry, check its example of a breach and its example of a fix. Expect the rule to report the first and not the second, and each rule to have an identifier, a kind, a default state, the release that added it, and its settings with their types and defaults ([SDS-CHECK.REGISTRY-02](../SDS/CHECK.REGISTRY.md)).

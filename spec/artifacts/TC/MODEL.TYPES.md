---
version: 1
status: draft
title: Artifact types and stereotypes
relationships:
  verify:
  - FRE-MODEL.TYPEROLE-01
  - FRE-MODEL.STEREOTYPE-01
  - FRE-MODEL.UNDECLARED-01
  - FRE-MODEL.TYPEINUSE-02
coverage:
  satisfy:
  - IMP
---

**Method:** API; crate tests of the core library.

**Steps:**

1. As a maintainer, declare six types, one with each of the roles requirement, use case, decision, design, test case and implementation. Expect each declared with its role ([FRE-MODEL.TYPEROLE-01](../FRE/MODEL.TYPEROLE.md)).
2. Add an artifact of a type whose stereotype is `performanceRequirement` that states no stereotype, and one that states `interfaceRequirement`. Expect the first to take its type's stereotype and the second to keep its own ([FRE-MODEL.STEREOTYPE-01](../FRE/MODEL.STEREOTYPE.md)).
3. Commit to the repository the file of an artifact whose prefix names no declared type, and request the checks. Expect the artifact reported ([FRE-MODEL.UNDECLARED-01](../FRE/MODEL.UNDECLARED.md)).
4. Submit a change set that removes the type FRE, and one that changes its prefix, while the project holds an FRE artifact. Expect each rejected. Remove a type that no artifact has, and expect the change set accepted ([FRE-MODEL.TYPEINUSE-02](../FRE/MODEL.TYPEINUSE.md)).

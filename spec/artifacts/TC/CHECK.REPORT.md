---
version: 1
status: draft
title: The report of the checks
relationships:
  verify:
  - FRE-CHECK.UNMET-01
  - FRE-CHECK.PLAN-01
  - FRE-CHECK.ACCOUNT-01
  - FRE-CHECK.ORPHAN-01
  - FRE-CHECK.OPEN-01
  - SDS-CHECK.DIAGNOSTIC-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; crate tests of the core library.

**Setup:** the sample project with an unmet obligation of a deprecated artifact, two obligations with notes that name the same unwritten artifact, an artifact whose prefix the project does not declare, an orphan, an artifact that declares only a terminal marker, a suspect artifact, an open finding, an unconfirmed candidate conflict and an open conflict.

**Steps:**

1. Request the checks. Expect the report's sections in the order of the design: unmet obligations with the plan, unaccounted artifacts, orphans, open items, then other breaches by rule ([SDS-CHECK.DIAGNOSTIC-01](../SDS/CHECK.DIAGNOSTIC.md)).
2. Expect each unmet obligation listed with the artifact that declares it, its kind, and the type or identifier that it requires, and that of the deprecated artifact not listed ([FRE-CHECK.UNMET-01](../FRE/CHECK.UNMET.md)).
3. Expect the unwritten artifact in the plan, once, with both obligations and their notes ([FRE-CHECK.PLAN-01](../FRE/CHECK.PLAN.md)).
4. Expect each unaccounted artifact with its type, or with its prefix for the undeclared one, and its section ([FRE-CHECK.ACCOUNT-01](../FRE/CHECK.ACCOUNT.md)).
5. Expect the orphan reported, and not the artifact with the terminal marker ([FRE-CHECK.ORPHAN-01](../FRE/CHECK.ORPHAN.md)).
6. Expect the suspect artifact, the open finding, the candidate and the conflict among the open items ([FRE-CHECK.OPEN-01](../FRE/CHECK.OPEN.md)).
7. Validate the report against the JSON Schema of the release, and its SARIF rendering against the schema of SARIF 2.1.0. Expect both valid, each rule a rule of the tool, and each diagnostic a result with its file, span, artifact and fingerprint ([SDS-CHECK.DIAGNOSTIC-01](../SDS/CHECK.DIAGNOSTIC.md)).

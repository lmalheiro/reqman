---
version: 1
status: draft
title: Untracked releases block
relationships:
  deriveReqt:
  - HLR-MODULE.UNTRACKED-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall provide a default rule, blocking a change by default, that a release of the governed system's source project breaches when it tracks no earlier release of the specification.

*Rationale:* the stakeholder's answer: a release of the specification comes before the release of the code that tracks it. A project may make the rule non-blocking ([FRE-CHECK.ADOPT-01](CHECK.ADOPT.md)).

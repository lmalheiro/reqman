---
version: 1
status: draft
title: Untracked code releases
coverage:
  deriveReqt:
  - FRE-MODULE.UNTRACKEDRULE-01: "Settle the question the high-level requirement leaves open: an untracked release of the code breaches a rule that blocks a change by default, which a project may make non-blocking."
---

WHEN a user requests the checks of a project's specification, reqman shall report every release of the governed system's source project that tracks no earlier release of the specification.

*Rationale:* the stakeholder wants each release of a specification to come before the release of the code that tracks it. A release of the code that tracks no release of the specification, or tracks one made only afterwards, ships code against requirements that nobody had released. Whether such a release fails the project's continuous integration, as a breach of a blocking rule does ([HLR-CHECK.CI-01](CHECK.CI.md)), is for the derived requirements to settle.

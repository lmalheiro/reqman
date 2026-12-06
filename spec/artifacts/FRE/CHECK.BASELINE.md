---
version: 1
status: draft
title: Only breaches brought in fail
relationships:
  deriveReqt:
  - HLR-CHECK.CI-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall count as brought in by a change each breach that the specification, or its traceability to source code, holds after the change and did not hold before it.

*Rationale:* breaches already in the specification then fail no unrelated change. A project that adopts a new blocking rule can clear the breaches it finds at its own pace.

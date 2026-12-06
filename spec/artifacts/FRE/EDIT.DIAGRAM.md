---
version: 1
status: draft
title: Diagrams written as text
relationships:
  deriveReqt:
  - HLR-EDIT.RICH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let an artifact's body hold sequence diagrams, state machine diagrams, class diagrams and flowcharts, each written as text within the body.

*Rationale:* written as text, a diagram changes as the rest of the body does: line by line in the repository ([HLR-INTEROP.VCS-01](../HLR/INTEROP.VCS.md)), and readable by agents ([FRE-AGENT.DIAGRAMS-01](AGENT.DIAGRAMS.md)).

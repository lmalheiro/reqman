---
version: 1
status: draft
title: Artifacts with no tie
relationships:
  deriveReqt:
  - HLR-CHECK.STRUCTURE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the checks of a project's specification, reqman shall report each artifact that is the source of no relationship and the target of none, and that declares neither a coverage obligation nor a terminal marker.

*Rationale:* this is the predecessor's orphan report. Such an artifact takes no part in the traceability of the specification, and nothing shows whether one is planned for it.

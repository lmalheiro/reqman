---
version: 1
status: draft
title: Declared coverage obligations
coverage:
  deriveReqt:
  - FRE-MODEL.MET-01: "Define when each form of obligation is met: by a relationship of its kind from any artifact of its type, or only from the artifact it names; and settle that a deprecated source meets none."
  - FRE-MODEL.MEETABLE-02: "Refuse an obligation that no relationship could ever meet: one whose kind is not a relationship kind, or whose type the project does not declare."
---

reqman shall let a user declare, on each artifact, the downstream coverage it requires, in one of three forms: a relationship kind with an artifact type; a relationship kind with the identifier of one artifact, existing or not yet written, and a note of what that artifact must specify; or a terminal marker with its reason.

*Rationale:* declared obligations let reqman compute coverage gaps instead of leaving readers to guess them ([HLR-CHECK.COVERAGE-01](CHECK.COVERAGE.md)).

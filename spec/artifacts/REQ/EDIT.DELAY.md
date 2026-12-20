---
version: 1
status: draft
title: Delay before breaches show
relationships:
  deriveReqt:
  - HLR-EDIT.VALIDATE-01
  - ADR-EDIT.EDITOR-02
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

WHILE a human user edits an artifact of a specification of up to *A* artifacts, reqman shall display the breaches that each edit brings in within *V* milliseconds of the edit.

*V*, and the workstation on which the delay is measured, are for the stakeholder to give; *A* is that of [REQ-SCOPE.VOLUME-01](SCOPE.VOLUME.md).

*Rationale:* [HLR-EDIT.VALIDATE-01](../HLR/EDIT.VALIDATE.md) leaves this delay to a derived requirement. The client checks each edit itself ([ADR-EDIT.EDITOR-02](../ADR/EDIT.EDITOR.md)), so the delay depends on the size of the specification and on the workstation, not on the network.

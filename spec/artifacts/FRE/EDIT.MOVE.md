---
version: 1
status: draft
title: Artifact moved unaltered
relationships:
  deriveReqt:
  - HLR-EDIT.PLACE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user moves an artifact to another place in the document, reqman shall place it there with the identifier, the attributes, the body, the relationships and the obligations that it had.

The place may lie in another section, and in another file. A move is no alteration of the artifact, so its version stays, and so does each reference to it. A move is an edit, which its user can undo ([HLR-EDIT.UNDO-01](../HLR/EDIT.UNDO.md)).

*Rationale:* a version tells whoever relies on an artifact that what it says has changed ([HLR-MODEL.VERSION-01](../HLR/MODEL.VERSION.md)). Where it stands in the document tells them nothing of the kind, and a new version for a move would have each dependent reviewed for nothing.

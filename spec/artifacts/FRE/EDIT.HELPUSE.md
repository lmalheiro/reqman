---
version: 1
status: draft
title: Use of the clients documented
relationships:
  deriveReqt:
  - HLR-EDIT.HELP-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman's help shall document each operation that a client offers, with the controls and the keys that start it.

The operations include opening, starting and switching specifications; reading, searching and following the graph; editing, moving, renaming and deleting an artifact; editing a section; saving, undoing, and the unsaved edits kept; the changes and the breaches; the PDF; and signing in to a shared editor. Where an operation differs from one client to another, the help says how.

*Rationale:* the clients offer more than their controls show. An operation that a user does not know of is one that they do not have.

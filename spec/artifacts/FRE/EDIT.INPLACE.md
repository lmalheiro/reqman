---
version: 1
status: draft
title: Edits keep the rest of the text
relationships:
  deriveReqt:
  - HLR-INTEROP.VCS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman writes an edit of an artifact to the specification's files, reqman shall change in those files only the passages that state what the edit changes.

A passage states one attribute, one relationship or one obligation of an artifact, or is one line of its body. What reqman generates for an edit, such as the artifact's next version and the updates of the references to it, is part of the edit.

*Rationale:* authors lay out and comment the text of a specification, and reviewers read its differences in pull requests. An edit made in reqman must read there as one made by hand. [FRE-INTEROP.STABLE-01](INTEROP.STABLE.md) keeps the artifacts that a change set leaves unaltered; this requirement keeps the rest of an artifact that it alters.

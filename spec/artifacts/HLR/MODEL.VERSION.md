---
version: 1
status: draft
title: Versions on changed text
coverage:
  deriveReqt:
  - FRE-MODEL.NEXTVERSION-01: "Define the next version: the version number plus one, written with at least two digits."
  - FRE-MODEL.UNDONE-02: "Settle the case of a change set whose alterations of an artifact cancel out: the artifact keeps its version."
---

WHEN a user adds to a change set the first alteration of an existing artifact, reqman shall give that artifact, within the change set, its next version.

Alterations are those of the Definitions: a change of status is not one, nor is the update of a reference to another artifact's new version ([HLR-IMPACT.REFERENCES-01](IMPACT.REFERENCES.md)).

*Rationale:* the version tells every reader, and every artifact or line of code that cites the artifact, that what they rely on has changed. Given within the change set, the new identifier is the one that the change set's other edits, and its reviewers, see.

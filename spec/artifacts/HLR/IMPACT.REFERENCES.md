---
version: 1
status: draft
title: Reference propagation
coverage:
  deriveReqt:
  - FRE-IMPACT.REFSHOWN-01: Show the reference updates that reqman makes in a change set apart from the edits of its author, so that a reviewer can tell the two apart.
  - FRE-IMPACT.REFPAST-01: "Settle that earlier versions and releases keep the references they held: only the current state of the specification is updated."
  - FRE-EDIT.EFFECT-01: Tell the author, before the edit is saved, how many references would follow it.
---

WHEN an artifact takes a new version, reqman shall update every reference to it within its project's specification to the new identifier, within the change set that gives it the new version.

References include relationships, mentions in the titles and bodies of other artifacts and in the narrative sections, and coverage obligations that name the artifact. A project that depends on another learns which of its artifacts to review when it moves to a release that holds the new identifiers ([HLR-MODULE.UPGRADE-01](MODULE.UPGRADE.md)).

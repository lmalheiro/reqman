---
version: 1
status: draft
title: Saved edits undone
coverage:
  refine:
  - UC-EDIT.RECOVER-01: Show an author finding that an edit they saved was a mistake, and undoing it.
  deriveReqt:
  - FRE-EDIT.UNDODEPTH-01: "Settle how far back an author can go: through the last hundred edits that they saved, the latest first."
  - FRE-EDIT.REDO-01: Let an author make again the edit that they undid, as long as they have saved no other.
  - FRE-EDIT.UNDOGUARD-01: "Settle what happens when somebody has changed since what the edit wrote: reqman refuses to undo it, and overwrites nothing."
---

WHEN a human user undoes an edit that they saved, reqman shall give the specification back what it held before the edit, the updates that the edit brought to other artifacts included.

An edit can be undone until the change set that holds it is submitted. What an accepted change set altered, a later one alters again.

*Rationale:* one edit can change several files, since the references to an altered artifact follow its new version ([HLR-IMPACT.REFERENCES-01](IMPACT.REFERENCES.md)). An author who takes an edit back by hand leaves some of them behind. One who can undo it dares to try.

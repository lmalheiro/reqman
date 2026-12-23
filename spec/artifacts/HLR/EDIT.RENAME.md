---
version: 1
status: draft
title: Artifact renamed unaltered
coverage:
  refine:
  - UC-EDIT.RENAME-01: Show an author giving an artifact a name that fits it, and the specification taking the new name everywhere.
  deriveReqt:
  - FRE-EDIT.RENAME-01: Let an author give an artifact another type or SUBID in its form.
  - FRE-EDIT.RENAMEREFS-01: Settle what becomes of the references to a renamed artifact.
  - FRE-MODEL.RENAMED-01: Settle that neither a rename nor the references that follow it alter anything.
  - FRE-MODEL.FORMERKEY-02: Keep with a renamed artifact the key that it had, on which its history, its reviews and its citations rest.
  - FRE-MODEL.FORMERTAKEN-01: Keep each former key to its artifact.
  - FRE-MODEL.FORMERFOUND-01: Lead whoever names the earlier key to the artifact.
---

reqman shall let a human user give an artifact another type or SUBID, as an edit that alters neither that artifact nor any artifact that refers to it.

The artifact keeps its version, its history and the reviews of it, and the references to it follow it.

*Rationale:* the stakeholder asks for a way to rename the identifiers of requirements, and that a rename not count as a change of the requirements. A SUBID names a domain and a concern ([HLR-MODEL.IDENTIFIER-01](MODEL.IDENTIFIER.md)), and both get other names as a specification grows. A rename says nothing new: as an alteration, it would have every artifact that relies on the renamed one reviewed again ([HLR-IMPACT.SUSPECT-01](IMPACT.SUSPECT.md)), for a text that has not changed.

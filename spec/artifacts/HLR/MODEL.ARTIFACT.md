---
version: 1
status: draft
title: Identified, typed artifacts
coverage:
  deriveReqt:
  - FRE-MODEL.UNIQUE-01: "Settle what unique means once identifiers carry versions: no two artifacts of a project share a type prefix and SUBID, under any version."
  - FRE-MODEL.STEREOTYPE-01: "Settle the override: an artifact that states no stereotype takes its type's."
---

reqman shall hold each artifact of a specification with an identifier unique within its project, an artifact type, an optional stereotype that overrides its type's, a title, a body, and a status that is one of draft, proposed, accepted, implemented and deprecated.

*Rationale:* these are the attributes the predecessor toolchain gives an artifact; keeping them lets a specification move to reqman unchanged ([HLR-INTEROP.IMPORT-01](INTEROP.IMPORT.md)).

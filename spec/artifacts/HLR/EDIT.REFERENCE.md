---
version: 1
status: draft
title: Assisted references
coverage:
  refine:
  - UC-EDIT.ARTIFACT-02: Show the author referring to other artifacts, helped by the artifacts reqman offers as they type.
  deriveReqt:
  - FRE-EDIT.OFFER-01: Specify what each offered artifact shows (identifier, title, type and status), and settle that matching ignores letter case.
  - FRE-EDIT.PICK-01: "Settle what picking an offered artifact inserts: a reference to its current version."
---

WHEN a human user starts a reference to another artifact, reqman shall offer the artifacts of the project, and of the public interfaces of the releases it depends on, whose identifier or title contains the text typed so far.

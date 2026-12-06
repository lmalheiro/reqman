---
version: 1
status: draft
title: Unaccounted artifacts report
coverage:
  deriveReqt:
  - FRE-CHECK.ACCOUNT-01: "Specify the entry for each unaccounted artifact, and settle the case of an artifact whose prefix names no declared type: it counts as of a non-terminal type."
---

WHEN a user requests the checks of a project's specification, reqman shall report every artifact that is not deprecated, is of a non-terminal type, and declares neither a coverage obligation nor a terminal marker.

---
version: 1
status: draft
title: Who may build the PDF
relationships:
  deriveReqt:
  - HLR-VIEW.BUILD-01
  trace:
  - FRE-TENANT.ROLES-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHERE the user of a workstation shares an editor, reqman shall build the PDF of the specification only at the request of a user whose role allows them to edit the specification.

Whoever may read the specification sees that a build is under way ([FRE-VIEW.BUILDSTATE-01](VIEW.BUILDSTATE.md)), and downloads the PDF that it gives ([FRE-VIEW.PDFSENT-01](VIEW.PDFSENT.md)).

*Rationale:* a build occupies the workstation for minutes, and writes a file beside the sources. The role of a reader changes nothing there ([FRE-TENANT.ROLES-01](TENANT.ROLES.md)).

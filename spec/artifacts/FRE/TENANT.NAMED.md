---
version: 1
status: draft
title: Only named people let in
relationships:
  deriveReqt:
  - HLR-TENANT.REMOTE-01
  - HLR-TENANT.AUTH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF somebody whom the user of a workstation has not named sends its service a request from another machine, THEN reqman shall refuse the request without telling anything of the specification.

*Rationale:* an address on the internet is soon found by people whom nobody gave it to. The title of a specification, or the name of one of its artifacts, can already tell them what a project is about.

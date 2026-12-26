---
version: 1
status: draft
title: Build of the PDF stopped
relationships:
  deriveReqt:
  - HLR-VIEW.BUILD-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user who may request a build of the PDF requests that the build under way stop, reqman shall end that build.

*Rationale:* an author who notices a mistake right after the request would otherwise wait for minutes, for a PDF that they do not want, before they can request the next one.

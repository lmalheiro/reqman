---
version: 1
status: draft
title: No change set lost on failure
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR
---

IF a service instance fails, THEN the reqman service shall keep every change set accepted before the failure.

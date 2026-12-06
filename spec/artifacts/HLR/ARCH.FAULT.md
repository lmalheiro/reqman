---
version: 1
status: draft
title: Tolerance of instance failure
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR
---

WHILE the reqman service runs as several instances, IF one of them fails, THEN the service shall serve every request sent after the failure from its remaining instances.

---
version: 1
status: draft
stereotype: performanceRequirement
title: Horizontal scaling
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR
---

The reqman service shall sustain a request rate that rises by at least *N* per cent of one instance's rate with each service instance its operator adds, up to *M* instances.

*N* and *M* are for the stakeholder to set before this requirement moves to `proposed`. The mix of requests they apply to is left to a derived performance requirement.

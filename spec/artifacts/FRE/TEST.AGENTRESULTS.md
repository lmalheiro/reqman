---
version: 1
status: draft
title: Results returned to agents
relationships:
  deriveReqt:
  - HLR-TEST.STATUS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN an agent requests a test case, or an artifact with a combined result ([FRE-TEST.ROLLUP-01](TEST.ROLLUP.md)), reqman shall return with it the results that a client shows for it.

*Rationale:* an agent asked to fix a failure then learns from reqman which requirements the failure concerns, and the failure messages of the tests.

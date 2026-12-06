---
version: 1
status: draft
title: Results for earlier versions
relationships:
  deriveReqt:
  - HLR-TEST.RESULTS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a test cites a version of a test case that a later version supersedes, THEN reqman shall show the test's result with the test case, marked as obtained for the earlier version.

*Rationale:* the test may no longer carry out what the test case now says, so its result does not count towards the test case's ([FRE-TEST.CASERESULT-01](TEST.CASERESULT.md)). Updating the citation, which the checks report ([HLR-CODE.CITATIONS-01](../HLR/CODE.CITATIONS.md)), clears the mark.

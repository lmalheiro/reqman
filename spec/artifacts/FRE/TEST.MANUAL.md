---
version: 1
status: draft
title: Results recorded by hand
relationships:
  deriveReqt:
  - HLR-TEST.RESULTS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let a user record, as a run, the result of a test case that the user carried out by hand, with the revision of the source code tested.

*Rationale:* some test cases cannot be automated, such as those that need hardware or a person's judgement. Their results then show beside those of the automated tests.

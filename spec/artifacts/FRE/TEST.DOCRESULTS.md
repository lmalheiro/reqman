---
version: 1
status: draft
title: Results in published documents
relationships:
  deriveReqt:
  - HLR-TEST.STATUS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman publishes a specification, reqman shall publish with each test case its latest result at the time of publication, naming the revision and time of the run.

*Rationale:* a published document can then serve as a report of verification, for an audit for instance.

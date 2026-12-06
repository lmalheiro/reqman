---
version: 1
status: draft
title: Results marked on the graph
relationships:
  deriveReqt:
  - HLR-TEST.STATUS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall mark each test case on the graph with its latest result: passed, failed or not run.

*Rationale:* as every mark is, this one is readable without colour ([FRE-VIEW.NOCOLOUR-01](VIEW.NOCOLOUR.md)).

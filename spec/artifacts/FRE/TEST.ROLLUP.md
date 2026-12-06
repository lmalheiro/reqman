---
version: 1
status: draft
title: Results of verified artifacts
relationships:
  deriveReqt:
  - HLR-TEST.STATUS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall show, with each artifact that test cases verify or to which tests are linked directly, a result combined from their latest results: failed if any of them failed, passed if all of them passed, and incomplete otherwise.

*Rationale:* a reader of a requirement sees at once whether it holds in the code, without opening each of its test cases. Tests may cite a requirement directly, as in [UC-CODE.CITE-01](../UC/CODE.CITE.md).

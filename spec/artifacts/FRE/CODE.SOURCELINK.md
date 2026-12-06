---
version: 1
status: draft
title: Where a link to code leads
relationships:
  deriveReqt:
  - HLR-CODE.TRACE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall make each link to a location in the source code lead to its file and line at the revision that reqman read, in the repository's web view where the project sets one.

*Rationale:* a link to the line of a later revision may land on other code. The predecessor builds such links from a template that names the revision.

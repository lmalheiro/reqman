---
version: 1
status: draft
title: Additions laid out like the rest
relationships:
  deriveReqt:
  - HLR-INTEROP.VCS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman adds an artifact, a relationship or an obligation to the specification's files, reqman shall lay the addition out as most artifacts of that specification lay out theirs.

The layout is the order of relationships and obligations, whether a blank line stands between the two, the space that starts each line, and whether long statements take several lines.

*Rationale:* each project writes its specification in a way of its own. An addition laid out in another way would stand out in every review, and have its readers look for a meaning that it does not have.

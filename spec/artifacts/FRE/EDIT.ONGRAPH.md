---
version: 1
status: draft
title: Relationship drawn on the graph
relationships:
  deriveReqt:
  - HLR-EDIT.STRUCTURED-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user draws a line on a graph from one artifact to another, reqman shall propose a relationship between the two, in the artifact that is to hold it, open for editing.

reqman proposes the kind and the direction that most relationships of the project between artifacts of those two types have. Where there is none, the relationship points from the first artifact to the second.

*Rationale:* an author sees on the graph which two artifacts belong together. Which of the two holds the relationship, and of what kind it is, follows from their types nearly every time.

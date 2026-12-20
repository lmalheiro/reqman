---
version: 1
status: draft
title: No edit that breaks the document
relationships:
  deriveReqt:
  - HLR-EDIT.VALIDATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF an edit brings into an artifact a construct that would keep the specification from being read or published, THEN reqman shall refuse to write the edit, naming the construct and its place.

Such constructs are those that reqman can tell for certain, a list that its designs give. One that only LaTeX can judge, such as a macro that reqman does not know, is not among them, and is shown as a doubt. Nor is one that the artifact held before the edit.

*Rationale:* one mistake in one artifact can stop the publication of the whole specification, and today an author finds it only when the document is built ([HLR-EDIT.STRUCTURED-01](../HLR/EDIT.STRUCTURED.md)).

---
version: 1
status: draft
title: Relationship rule violations
coverage:
  refine:
  - UC-CHECK.MEND-01: Show an author going from the list of the breaches to one of them, seeing the artifacts that it lies between, and removing it.
  deriveReqt:
  - FRE-CHECK.ROLES-01: Report each relationship whose source or target plays a role that the rules do not allow for its kind, the role of an artifact being that of its type (FRE-MODEL.TYPEROLE-01).
  - FRE-CHECK.CYCLE-01: "Specify how a cycle of deriveReqt and refine relationships is reported: with the artifacts and relationships along it."
  - FRE-CHECK.COPYDIFF-01: "Specify how a copy that differs from its master is reported: with the differences."
  - FRE-CHECK.ORPHAN-01: "Settle what an artifact with neither a relationship nor a coverage obligation is: the source of no relationship, the target of none, and without an obligation or a terminal marker."
  - FRE-CHECK.INVOLVED-01: Name in each breach every artifact that has a part in it, since an author can only mend what lies between artifacts that they know.
  - FRE-CHECK.GOTO-01: Lead from a breach in a list to the place where it lies.
---

WHEN a user requests the checks of a project's specification, reqman shall report every breach of the relationship rules the project adopts.

The default rules restrict the source and target roles of each relationship kind as the Refinement Model describes, and forbid a cycle of deriveReqt and refine relationships, a copy whose title or body differs from its master's, and an artifact with neither a relationship nor a coverage obligation.

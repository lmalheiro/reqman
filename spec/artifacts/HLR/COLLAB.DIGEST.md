---
version: 1
status: draft
title: Change sets reviewed by artifact
coverage:
  refine:
  - UC-COLLAB.REVIEW-01: Show a reviewer reading a large change set artifact by artifact, with the breaches it brings in and the dependents it would make suspect.
  deriveReqt:
  - FRE-COLLAB.DIGESTPR-01: Attach the same account, artifact by artifact, to the pull request that carries a change of the specification in its repository.
  - FRE-COLLAB.DIGESTORDER-01: "Settle the order of the account: along the refinement chain, the most abstract artifact first."
  - FRE-COLLAB.DIGESTPARTS-01: Show apart, for each artifact, the changes of its status, relationships and obligations, and those of its text.
  - FRE-VIEW.CHANGEMARKS-01: "Show on a graph too what a change set does: what it adds and alters, the breaches that it brings in, and the dependents that it would make suspect."
  - FRE-VIEW.CHANGEBASE-01: Say which two states the changes shown are the differences between.
---

WHEN a user opens a change set for review, reqman shall present it artifact by artifact: each artifact it adds, alters or removes, with the artifact's differences, the rule breaches the change set brings into it, and the dependents it would make suspect.

*Rationale:* a change set that an agent writes may alter many artifacts. Read as line differences of text, it costs a reviewer in proportion to its length; read by artifact, with its consequences, in proportion to what it changes in meaning. In requirements as code, the same account can accompany the pull request that carries the change ([HLR-INTEROP.EXTERNAL-01](INTEROP.EXTERNAL.md)).

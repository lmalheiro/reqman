---
version: 2
status: draft
title: Outside edits fully versioned
relationships:
  deriveReqt:
  - HLR-INTEROP.EXTERNAL-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall provide a default rule, blocking a change by default, that a change made outside reqman breaches when it lacks an edit that reqman would have generated for it: the next version of an artifact whose title or body it alters, or the update of a reference, in a title, a body or a narrative section, to an artifact to which it gives a new version.

*Rationale:* reqman cannot make these edits itself in a change that it did not make, and a reference left at an earlier version would mislead its readers ([HLR-IMPACT.REFERENCES-01](../HLR/IMPACT.REFERENCES.md)). Continuous integration reports the breach ([HLR-CHECK.CI-01](../HLR/CHECK.CI.md)), and the author fixes it in the working copy ([FRE-INTEROP.FIXUP-01](INTEROP.FIXUP.md)).

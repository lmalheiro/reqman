---
version: 1
status: draft
title: Artifacts of a breach named
relationships:
  deriveReqt:
  - HLR-CHECK.STRUCTURE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall name, in each breach that it reports, every artifact that has a part in the breach, by its identifier with its version.

*Rationale:* a relationship that a rule does not allow, a cycle or a copy that differs lies between artifacts. An artifact can have twenty relationships, so a breach reported on the artifact alone leaves its author to search for the one at fault. The stakeholder could not mend such a breach of another project's specification until the message named both ends.

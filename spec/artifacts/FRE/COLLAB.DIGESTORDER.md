---
version: 1
status: draft
title: Most abstract artifact first
relationships:
  deriveReqt:
  - HLR-COLLAB.DIGEST-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall present the artifacts of a change set in an order in which each artifact comes after the targets of its relationships that the change set also holds.

*Rationale:* a reviewer then reads a requirement before what derives from it, refines it or satisfies it, and judges each against what is already read.

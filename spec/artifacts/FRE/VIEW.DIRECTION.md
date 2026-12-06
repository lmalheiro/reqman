---
version: 1
status: draft
title: Focus up, down or both
relationships:
  deriveReqt:
  - HLR-VIEW.FOCUS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let a human user restrict a focus on an artifact to the artifacts up the chain from it, to those down the chain, or to both.

Up the chain from an artifact lie the targets of its relationships other than conflicts, and their targets in turn. Down the chain lie its dependents, and their dependents in turn.

*Rationale:* the `reqman-context` skill offers agents the same choice. Up the chain, a reader finds why an artifact exists; down it, what depends on the artifact.

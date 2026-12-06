---
version: 1
status: draft
title: Declaring what is formalised
relationships:
  deriveReqt:
  - HLR-FORMAL.TRACE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall link each property and each theorem to every artifact that a marker beside it in the formal text names.

A marker is a comment of the formal language, next to the property or the theorem, that gives the identifiers of the artifacts it formalises, as an implementation marker does in code ([FRE-CODE.MARKERS-01](CODE.MARKERS.md)).

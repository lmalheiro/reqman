---
version: 1
status: draft
title: Implementation markers read
relationships:
  deriveReqt:
  - HLR-CODE.TRACE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall link each artifact, with the relationship that the marker declares, to every implementation marker in the governed system's source code that names the artifact.

An implementation marker is a comment on a line of its own that gives an identifier of the implementation type, a colon, a relationship kind, the identifier of the target artifact and, optionally, a note.

*Rationale:* this is the form of the markers that the predecessor reads, so the code of its projects keeps its links.

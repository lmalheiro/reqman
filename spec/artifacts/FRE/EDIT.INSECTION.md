---
version: 1
status: draft
title: New artifact started in a section
relationships:
  deriveReqt:
  - HLR-EDIT.PLACE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user starts a new artifact from a narrative section, reqman shall propose the end of that section's text as its place, and the type and the domain of most artifacts that stand there as its own.

Where none stands there, the type is that of most artifacts in the sections under it or, failing those, in the nearest section around it that holds some. Where its whole chapter holds none, the type is the first one that the project declares. In both cases, reqman proposes no domain.

*Rationale:* an author sees what a chapter lacks as they read it. The first type that a project declares is mostly that of its highest requirements, with which a specification begins.

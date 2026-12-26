---
version: 1
status: draft
title: Same PDF as the toolchain's build
relationships:
  deriveReqt:
  - HLR-VIEW.BUILD-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman builds the PDF of a specification, reqman shall give that PDF the text, the figures and the tables that the predecessor's toolchain gives the one that it builds from the same sources, except a bibliography and an index.

They include what the toolchain computes from the specification: the diagrams of its artifacts, their coverage, and the tracing report. The toolchain that counts is the one that a new specification starts with ([FRE-EDIT.NEWFILES-02](EDIT.NEWFILES.md)). The PDF is the same on each system for which reqman has a version. LaTeX makes the table of contents itself. A bibliography and an index come from other programs, such as BibTeX, which reqman does not run.

*Rationale:* the authors of a specification also build it without reqman, as on a server for continuous integration. The people to whom they send the PDF should find the same document in it, whichever program built it. On 26 December 2026, the stakeholder settled that the table of contents is enough for now.

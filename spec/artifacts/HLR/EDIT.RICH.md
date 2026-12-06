---
version: 1
status: draft
title: Rich artifact bodies
coverage:
  deriveReqt:
  - FRE-EDIT.FORMAT-01: "Settle the kinds of formatting a body holds: emphasis, monospaced text, links, ordered and unordered lists that nest, tables, and source-code excerpts that keep their layout."
  - FRE-EDIT.MATH-01: "Settle the mathematical notation a body holds: enough to carry, on import, the formulas of the bodies of reqman.sty specifications."
  - FRE-EDIT.DIAGRAM-01: Settle the kinds of diagram a body holds, sequence and state machine diagrams among them, and that each is written as text, so that a change to it alters only its own lines (HLR-INTEROP.VCS-01).
---

reqman shall let the body of an artifact contain formatted text, lists, tables, mathematical notation, source-code excerpts and diagrams.

*Rationale:* design artifacts in particular carry tables and sequence diagrams, which the predecessor toolchain already renders. The kinds of formatting and of diagram are left to derived requirements.

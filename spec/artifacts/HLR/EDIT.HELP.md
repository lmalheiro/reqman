---
version: 1
status: draft
title: Help on reqman and its LaTeX
coverage:
  refine:
  - UC
  deriveReqt:
  - FRE
---

reqman shall let a human user read, in each client, documentation of how to use reqman and of the LaTeX in which a specification is written.

The documentation is written for the author of a specification, not for whoever works on reqman's code. It covers what the clients show and do; the model of a specification: its types, relationships, coverage obligations and versions; and the LaTeX that an author writes: an artifact with its relationships and obligations, the formatting of a body, formulas, references, and each kind of diagram that reqman draws. It comes with reqman, so it reads without a network ([HLR-ARCH.STANDALONE-01](ARCH.STANDALONE.md)), and it describes the release that shows it. The stakeholder asks for it in a menu of help.

*Rationale:* the stakeholder's request of 25 December 2026. Today an author learns reqman from the README of its repository, and its LaTeX from the sources of another specification, or from the comments of the packages. The user of a stand-alone product has neither at hand.

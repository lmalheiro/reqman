---
version: 3
status: draft
title: Files read for citations
relationships:
  deriveReqt:
  - HLR-CODE.CITATIONS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall read for citations every text file of the governed system's repository outside the specification's directory and outside any directory named `.claude`, except those that the project excludes.

*Rationale:* build scripts, configuration files and documentation cite artifacts too. The predecessor reads only Rust sources. A binary file, such as an image or a compiled program, holds no citation that a person wrote. The specification's own files name artifacts by their nature, and its records name earlier versions on purpose: they hold references ([HLR-IMPACT.REFERENCES-01](../HLR/IMPACT.REFERENCES.md)), not citations. A directory named `.claude`, wherever it lies, holds the settings and the skills of a coding agent, and none of it is the governed system's: the examples of the skills that come with reqman cite the artifacts of another project.

---
version: 2
status: draft
title: New specification started
coverage:
  refine:
  - UC-EDIT.NEWSPEC-03: Show a developer starting a specification in an empty directory, then writing its first artifact.
  deriveReqt:
  - FRE-EDIT.NEWOFFER-01: Offer to start a specification where a user opens a directory that holds none.
  - FRE-EDIT.NEWCHOICE-01: Offer to start a specification beside opening one, as the desktop client starts.
  - FRE-EDIT.NEWFILES-02: "Settle what a new specification's files are: LaTeX builds them without reqman."
  - FRE-EDIT.NEWREPO-01: Give a new specification the Git repository that editing takes for granted, where it lies in none.
  - FRE-EDIT.NEWCLASH-01: "Settle what happens where a file to write exists already: reqman starts nothing, and overwrites nothing."
---

reqman shall let a human user start a specification in a directory that holds none.

The directory may be empty, or hold other files, such as the code of a project. The specification that reqman starts holds the sample of [HLR-EDIT.SAMPLE-01](EDIT.SAMPLE.md), and is ready for its author's own artifacts.

*Rationale:* the stakeholder's question of 24 December 2026, whether the stand-alone product deals with an empty project directory ([HLR-ARCH.STANDALONE-01](ARCH.STANDALONE.md)). Whoever installs reqman to write a new specification has none to open. Without this requirement, they would copy another project's files and empty them, or write the declarations of the types by hand.

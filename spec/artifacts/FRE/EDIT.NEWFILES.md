---
version: 2
status: draft
title: Files of a new specification
relationships:
  deriveReqt:
  - HLR-EDIT.NEWSPEC-02
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user starts a specification in a directory, reqman shall write in that directory the files of a specification that LaTeX builds without any file of reqman's installation.

The specification declares its types of artifact, and holds the sample of [HLR-EDIT.SAMPLE-01](../HLR/EDIT.SAMPLE.md).

*Rationale:* a specification goes on being built where reqman is not installed, such as on a colleague's machine or a server of continuous integration, as the predecessor's specifications are.

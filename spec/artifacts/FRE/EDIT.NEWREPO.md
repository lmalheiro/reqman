---
version: 1
status: draft
title: Repository of a new specification
relationships:
  deriveReqt:
  - HLR-EDIT.NEWSPEC-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user starts a specification in a directory that lies in no Git repository, reqman shall make that directory a Git repository whose first commit holds the specification's files.

*Rationale:* editing takes a Git repository for granted ([REQ-ARCH.GITREPO-01](../REQ/ARCH.GITREPO.md)): without one, the new specification would open for reading alone. The first commit is the base from which reqman counts the changes.

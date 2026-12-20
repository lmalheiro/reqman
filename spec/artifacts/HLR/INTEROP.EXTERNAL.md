---
version: 1
status: draft
title: Repository edits as change sets
coverage:
  refine:
  - UC-INTEROP.REPO-01: Show a change merged in the repository outside reqman becoming one change set, with its versions, provenance and history.
  deriveReqt:
  - FRE-INTEROP.EXTVERSION-02: "Settle the case of a change made outside reqman that alters an artifact without giving it its next version: a breach, reported in continuous integration and blocking by default."
  - FRE-INTEROP.FIXUP-01: Let a developer or an agent apply, in a working copy of the repository, the new versions and reference updates that their change needs, as reqman does within a change set.
  satisfy:
  - ADR-ARCH.STORAGE-03: "Decide the unit in which a change made in the repository becomes a change set: a merged pull request, or a commit."
---

WHEN a project's specification changes in its repository outside reqman, reqman shall take the change as one change set.

*Rationale:* in requirements as code, a specification changes through the repository's own workflow: a developer's commit, a pull request that an agent opens. Taken as change sets, those changes get versions ([HLR-MODEL.VERSION-01](MODEL.VERSION.md)), provenance ([HLR-AGENT.PROVENANCE-01](AGENT.PROVENANCE.md)) and review like any other ([HLR-COLLAB.CHANGESET-01](COLLAB.CHANGESET.md)).

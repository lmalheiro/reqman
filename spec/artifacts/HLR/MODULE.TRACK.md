---
version: 1
status: draft
title: Code releases track spec releases
coverage:
  refine:
  - UC-MODULE.TRACK-01: Show a developer releasing the code against a release of the specification, then reading what the next release of the code must catch up with.
  deriveReqt:
  - FRE-MODULE.TRACKLIST-01: List the releases of the source project, each with the release of the specification that its code tracks.
  - FRE-MODULE.CATCHUP-01: "List what the code has yet to catch up with: the artifacts that later releases of the specification add, alter or remove since the release that a code release tracks."
  satisfy:
  - ADR-MODULE.PACKAGING-01: "Decide how a release of the source project declares the release of the specification its code tracks: for instance through the version of the specification's package on which the code depends."
---

reqman shall record, for each release of a source project, the release of the source project's specification that the code of that release tracks.

The code of a release tracks one release of the specification: the one it was built to meet. Several releases of the specification may come between two releases of the source project, and the labels of the specification's releases need not match the version numbers of the source project's.

*Rationale:* the stakeholder's answer to a question of the second draft. Requirements are agreed and released before the code that meets them ([HLR-MODULE.UNTRACKED-01](MODULE.UNTRACKED.md)), and they change at their own pace: a specification may be revised and released several times while its code catches up. The record says which requirements a release of the code was built to meet.

---
version: 1
status: draft
title: Specification releases
coverage:
  refine:
  - UC-MODULE.RELEASE-01: "Show a project's maintainer releasing a specification: checking it, choosing its public interface and its label, and creating the release."
  deriveReqt:
  - FRE-MODULE.LABEL-01: "Settle that a label names one release of a project: a label already used is refused."
  - FRE-MODULE.CLEAN-01: "Settle that a release holds no breach of a blocking rule: no release is created while the specification has one."
  - FRE-MODULE.REPOTAG-01: Make each release identifiable in the project's version-control repository, as the code's releases are, for instance by a tag.
---

reqman shall let a user create a release of a project's specification: a labelled state of the specification that no later change alters.

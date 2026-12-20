---
version: 1
status: draft
title: Releases as tags and records
relationships:
  satisfy:
  - FRE-MODULE.LABEL-01
  - FRE-MODULE.CLEAN-01
  - FRE-MODULE.REPOTAG-01
  - FRE-MODULE.CATCHUP-01
  trace:
  - ADR-ARCH.STORAGE-03
coverage:
  satisfy:
  - FDS
---

**Decision:** a release of a specification is a tag on the main line of its repository, named from the release's label by a pattern of the project file ([FRE-MODULE.REPOTAG-01](../FRE/MODULE.REPOTAG.md)), and, where the service holds the specification, a record of the place in the log that the tag marks.

- reqman refuses a label that another release of the project bears ([FRE-MODULE.LABEL-01](../FRE/MODULE.LABEL.md)), and refuses to release a specification that breaches a blocking rule, naming the breaches ([FRE-MODULE.CLEAN-01](../FRE/MODULE.CLEAN.md)).
- A release's state is read at its tag, so no later change alters it ([HLR-MODULE.RELEASE-01](../HLR/MODULE.RELEASE.md)).
- For a release of the source project, reqman lists the artifacts that the specification's releases after the tracked one add, alter, deprecate or remove, by comparing the tracked release's state with the latest release's ([FRE-MODULE.CATCHUP-01](../FRE/MODULE.CATCHUP.md)).

**Context:** [HLR-MODULE.RELEASE-01](../HLR/MODULE.RELEASE.md) and [HLR-MODULE.TRACK-01](../HLR/MODULE.TRACK.md).

**Alternatives:**

- Releases as branches: they can take fixes, but a branch moves, and a release must not.
- Releases kept in the store only: no repository needed, but code reviews and builds would not see them.

**Consequences:** a release's label is also the version of the specification's package ([ADR-MODULE.PACKAGING-01](MODULE.PACKAGING.md)), so labels follow the build system's version syntax, such as Semantic Versioning for Cargo. The code host must protect release tags from being moved or deleted.

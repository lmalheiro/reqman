---
version: 1
status: draft
title: Release labels, checks and tags
relationships:
  verify:
  - FRE-MODULE.LABEL-01
  - FRE-MODULE.CLEAN-01
  - FRE-MODULE.REPOTAG-01
  - FDS-MODULE.RELEASE-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; surfaces, with a repository in the fixtures.

**Steps:**

1. Create a release labelled 2.0. Expect the main line's head tagged with the name that the project's pattern forms from the label, the tag pushed, and the release recorded with its position of the log ([FRE-MODULE.REPOTAG-01](../FRE/MODULE.REPOTAG.md), [FDS-MODULE.RELEASE-01](../FDS/MODULE.RELEASE.md)).
2. Create another release labelled 2.0, one whose label only a tag bears, and one with a label that the build system's syntax of versions does not accept. Expect each refused ([FRE-MODULE.LABEL-01](../FRE/MODULE.LABEL.md), [FDS-MODULE.RELEASE-01](../FDS/MODULE.RELEASE.md)).
3. Create a release while the specification breaches a blocking rule and a rule that is not blocking. Expect it refused, naming the blocking breach ([FRE-MODULE.CLEAN-01](../FRE/MODULE.CLEAN.md)).
4. Accept a change set after release 2.0, then read 2.0. Expect the state at its tag ([FDS-MODULE.RELEASE-01](../FDS/MODULE.RELEASE.md)).

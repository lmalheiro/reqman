---
version: 1
status: draft
title: Making a release
relationships:
  satisfy:
  - ADR-MODULE.RELEASES-01
  trace:
  - SDS-MODULE.PACKAGE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A maintainer releases a specification under a label. reqman tags the main line and, where the service holds the specification, records the release ([ADR-MODULE.RELEASES-01](../ADR/MODULE.RELEASES.md)).

**Steps:**

1. Refuse a label that the build system's syntax of versions does not accept, or that another release of the project bears, as a tag or as a record ([FRE-MODULE.LABEL-01](../FRE/MODULE.LABEL.md)).
2. Check the state at the head of the main line, and refuse if it breaches a blocking rule, naming the breaches ([FRE-MODULE.CLEAN-01](../FRE/MODULE.CLEAN.md)).
3. Where the specification is a package, accept a change set that sets the package's version to the label.
4. Tag the resulting revision with the name that the project file's pattern makes from the label, and push the tag ([FRE-MODULE.REPOTAG-01](../FRE/MODULE.REPOTAG.md)). In the service, record the release with the position of the log that it marks.
5. For a release of the source project, read the specification's release that its lock file tracks, and list the artifacts that the later releases add, alter, deprecate or remove, by comparing the two states ([FRE-MODULE.CATCHUP-01](../FRE/MODULE.CATCHUP.md)). The rule of [FRE-MODULE.UNTRACKEDRULE-01](../FRE/MODULE.UNTRACKEDRULE.md) reports a release of the source project whose lock file tracks no release of the specification tagged before it.

**Invariants:** a release's state is read at its tag, so no later change set alters it.

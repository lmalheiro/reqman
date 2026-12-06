---
version: 1
status: draft
title: Specification as a Cargo package
relationships:
  satisfy:
  - HLR-MODULE.PACKAGE-01
  - HLR-MODULE.TRACK-01
  - FRE-MODULE.MEMBER-01
  - FRE-MODULE.PKGCITE-01
  - FRE-MODULE.TRACKLIST-01
  - FRE-MODULE.UNTRACKEDRULE-01
  trace:
  - ADR-MODEL.CORE-02
coverage:
  satisfy:
  - SDS
---

**Decision:** in a Rust project, the specification's directory is a package of the Cargo workspace, whose manifest gives its name and the version of its latest release ([FRE-MODULE.MEMBER-01](../FRE/MODULE.MEMBER.md)).

- Its build script reads the specification with reqman's core library ([ADR-MODEL.CORE-02](MODEL.CORE.md)), and reports its breaches as warnings of the build. It generates one Rust constant for each version of each artifact, named after the identifier with its hyphens and dots written as underscores, which code cites as an item of the package. The constants of superseded versions and of deprecated artifacts are marked deprecated, so that the compiler warns where code cites them. A citation of an artifact that the specification does not hold names no item, and the citing code does not build ([FRE-MODULE.PKGCITE-01](../FRE/MODULE.PKGCITE.md)).
- Code tracks a release of the specification by depending on that version of the package. A release of the source project, a tag of its repository, tracks the version that its lock file holds ([FRE-MODULE.TRACKLIST-01](../FRE/MODULE.TRACKLIST.md)). A default rule, blocking by default, reports a release of the source project that tracks no release of the specification made before it ([FRE-MODULE.UNTRACKEDRULE-01](../FRE/MODULE.UNTRACKEDRULE.md)).
- Further build systems come as extensions of the kind that [ADR-CODE.PLUGINS-01](CODE.PLUGINS.md) describes, each placing the specification among its packages and generating its items.

**Context:** the notes of [HLR-MODULE.PACKAGE-01](../HLR/MODULE.PACKAGE.md) and [HLR-MODULE.TRACK-01](../HLR/MODULE.TRACK.md) propose a member of the workspace whose build runs reqman's checks and whose items let code cite artifacts, and a release of the code that declares the release of the specification it tracks through the version of the package it depends on.

**Alternatives:**

- A procedural macro that reads the specification where code cites it: no build script, but every citing crate pays for reading the whole specification.
- The tracked release written in a file of reqman's: no package needed, but a second record of what the lock file already holds.
- The specification as a Git submodule: explicit, but submodules are awkward to update and to review.

**Consequences:** the package's version follows the specification's releases, which may run ahead of the code's ([HLR-MODULE.TRACK-01](../HLR/MODULE.TRACK.md)). The compiler checks citations by item, and the scan of [ADR-CODE.CITATIONS-02](CODE.CITATIONS.md) finds them too. Breaches warn in the build and fail only the CI check ([ADR-CHECK.CI-02](CHECK.CI.md)), so that a breach in the specification does not stop a developer's build.

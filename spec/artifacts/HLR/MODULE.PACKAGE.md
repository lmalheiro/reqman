---
version: 1
status: draft
title: Specification as a source package
coverage:
  refine:
  - UC-MODULE.TRACK-01: Show a developer adding the specification to its source project as a package, on which the code then depends.
  deriveReqt:
  - FRE-MODULE.MEMBER-01: "Specify what makes the specification a package of its source project: the build system lists it among the project's packages, with a name and a version."
  - FRE-MODULE.PKGCITE-01: Let code that depends on the specification's package cite its artifacts in a form the build checks, so that a citation of an artifact the specification does not hold fails the build.
  satisfy:
  - ADR-MODULE.PACKAGING-01: "Choose how a specification becomes a package of its source project in each build system, starting with Cargo for Rust (HLR-CODE.RUST-01): for instance a member of the workspace whose build runs reqman's checks, and whose items let code cite the specification's artifacts. Decide how further build systems are added (compare ADR-CODE.PLUGINS-01)."
---

reqman shall keep a project's specification as a package of the governed system's source project.

*Rationale:* the stakeholder's choice, which carries requirements as code into modularity. As a package of its source project, a specification lives in the governed system's repository ([HLR-INTEROP.VCS-01](INTEROP.VCS.md)), and takes from the source project what a module of specifications needs: a name, releases of its own that the releases of the code track ([HLR-MODULE.TRACK-01](MODULE.TRACK.md)), and dependencies that can follow the code's ([HLR-MODULE.DEPEND-01](MODULE.DEPEND.md)). Code can depend on it as on any other package, and so cite its artifacts in a way that the build can check ([HLR-CODE.CITATIONS-01](CODE.CITATIONS.md)). A specification is one package, whose requirements need not follow the code's division into packages; a component that needs a specification of its own has a project of its own. A specification written before any code, or one that governs a system assembled from several source projects, is a package of a source project of its own.

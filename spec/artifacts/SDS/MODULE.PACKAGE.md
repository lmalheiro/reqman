---
version: 1
status: draft
title: The specification's package
relationships:
  satisfy:
  - ADR-MODULE.PACKAGING-01
  trace:
  - SDS-INTEROP.LAYOUT-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

In a Rust project, the specification's directory is a package of the Cargo workspace ([ADR-MODULE.PACKAGING-01](../ADR/MODULE.PACKAGING.md)), with these files beside those of [SDS-INTEROP.LAYOUT-03](INTEROP.LAYOUT.md).

**Elements:**

- `Cargo.toml`: the package's name; its version, which is the label of the specification's latest release; and a build dependency on `reqman-build`, at the release of reqman that the project file pins ([FRE-MODULE.MEMBER-01](../FRE/MODULE.MEMBER.md)).
- `build.rs`: one call to `reqman-build`, which reads the specification with the core library, prints each breach as a warning of the build, writes the items into the build's output directory, and asks Cargo to run the script again when a file of the specification changes.
- `src/lib.rs`: the inclusion of the generated items.
- The items: one constant per version of each artifact, named after its identifier with its hyphens and dots written as underscores, such as `HLR_SCOPE_RAC_01`, whose value holds the identifier and the title. The constants of superseded versions and of deprecated artifacts carry Rust's deprecated attribute, with a note that names the current version ([FRE-MODULE.PKGCITE-01](../FRE/MODULE.PKGCITE.md)).

**Invariants:** code cites an artifact by naming its constant, such as in a use declaration, so that the compiler refuses a citation of an artifact that the specification does not hold, and warns where code cites a superseded or deprecated one. A breach of the specification never fails the build; only the CI check fails on it ([FDS-CHECK.CICHECK-02](../FDS/CHECK.CICHECK.md)).

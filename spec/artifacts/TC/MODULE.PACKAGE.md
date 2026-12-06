---
version: 1
status: draft
title: The specification as a package
relationships:
  verify:
  - FRE-MODULE.MEMBER-01
  - FRE-MODULE.PKGCITE-01
  - SDS-MODULE.PACKAGE-01
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces, building the system's Cargo workspace.

**Steps:**

1. Add the specification's package to the workspace. Expect Cargo to list it with its name and, as its version, the label of the latest release ([FRE-MODULE.MEMBER-01](../FRE/MODULE.MEMBER.md), [SDS-MODULE.PACKAGE-01](../SDS/MODULE.PACKAGE.md)).
2. Cite in code the constant of an artifact that the specification holds, then one that it does not. Expect the build to pass, then to fail ([FRE-MODULE.PKGCITE-01](../FRE/MODULE.PKGCITE.md)).
3. Cite the constant of a superseded version, and that of a deprecated artifact. Expect the build to pass, with a warning for each that names the current version ([SDS-MODULE.PACKAGE-01](../SDS/MODULE.PACKAGE.md)).
4. Bring a breach into the specification and build. Expect the build to pass, with the breach as a warning; alter a file of the specification, and expect the build script to run again ([SDS-MODULE.PACKAGE-01](../SDS/MODULE.PACKAGE.md)).

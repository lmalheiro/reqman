---
version: 1
status: draft
title: Release code against a spec
relationships:
  refine:
  - HLR-MODULE.PACKAGE-01
  - HLR-MODULE.TRACK-01
coverage:
  verify:
  - TC
---

A developer keeps a specification as a package of its source project, and releases the code against a release of the specification.

**Actor:** a developer, a human user.

**Main flow:**

1. The developer adds the specification to the source project as a package. The build system lists it among the project's packages, with its name and version.
2. The developer makes the code's packages depend on it, and cites artifacts in the form that it provides. A citation of an artifact that the specification does not hold fails the build.
3. The specification is released as 2.0 ([UC-MODULE.RELEASE-01](MODULE.RELEASE.md)), and the developer moves the code's dependency to that release.
4. The developer releases the code as version 5.3. reqman records that the code of 5.3 tracks release 2.0 of the specification.
5. The specification is released again, as 2.1 and 2.2. The developer lists what the code has yet to catch up with: the artifacts that these releases add, alter or remove since 2.0.

**Alternative flows:**

- At step 4, the code tracks no release of the specification made before it. reqman reports the release of the code as untracked, a breach that blocks by default.

**Outcome:** each release of the code names the release of the specification it was built to meet.

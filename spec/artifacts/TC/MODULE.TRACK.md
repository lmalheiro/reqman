---
version: 1
status: draft
title: Releasing code against a spec
relationships:
  verify:
  - UC-MODULE.TRACK-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with the system's Cargo workspace.

**Steps:**

1. Main flow, step 1: add the specification to the workspace as a package. Expect it among the workspace's packages, with its name and version.
2. Main flow, step 2: cite an artifact that the specification holds, then one that it does not. Expect the build to pass, then to fail.
3. Main flow, steps 3 and 4: release the specification as 2.0, move the code's dependency to it, and release the code as 5.3. Expect 5.3 listed as tracking 2.0.
4. Main flow, step 5: release the specification as 2.1 and 2.2, then select 5.3. Expect the artifacts that 2.1 and 2.2 add, alter or remove.
5. Alternative flow at step 4: release the code while it tracks no release of the specification made before it. Expect the release reported as untracked, as a blocking breach.

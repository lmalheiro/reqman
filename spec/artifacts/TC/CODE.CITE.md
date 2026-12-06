---
version: 1
status: draft
title: Citing artifacts in code
relationships:
  verify:
  - UC-CODE.CITE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with a repository in the fixtures.

**Steps:**

1. Main flow, steps 1 to 3: merge a function with a marker that names a functional requirement, and a test named after it. Expect the requirement linked to both, implemented by the function and verified by the test, each link with its file and line.
2. Main flow, step 4: give the requirement a new version. Expect the marker and the test's name reported as citations of a superseded version, each with its location and the current version.
3. Main flow, step 5: update both citations. Expect no report.
4. Alternative flow at step 1: merge a marker whose identifier names no artifact. Expect it reported.
5. Alternative flow at step 4: deprecate the requirement instead. Expect both citations reported.

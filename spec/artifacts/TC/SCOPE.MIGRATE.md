---
version: 1
status: draft
title: Moving to a later reqman release
relationships:
  verify:
  - UC-SCOPE.MIGRATE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with the release under test and the release before it.

**Setup:** the sample project in the earlier release, holding change sets, a release, suspect marks, reviews, a conflict, a finding and a thread.

**Steps:**

1. Main flow: request the checks in the earlier release, move the project to the later release, and request the checks again. Expect the same artifacts with all their versions, the same states of the sections, change sets, releases and records, and the same results of the checks, apart from those of rules that the later release adds.
2. Main flow, step 5: submit and accept a change set in the later release. Expect it accepted.
3. Alternative flow at step 3: move a copy of the project that holds a record which the later release cannot convert. Expect the move abandoned, the record named, and the project unchanged and usable in the earlier release.

---
version: 1
status: draft
title: Upgrading a dependency
relationships:
  verify:
  - UC-MODULE.UPGRADE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the system's specification, depending on release 3.1 of the component's; release 3.2, which alters, deprecates and removes from its interface an artifact each, among those that the system references.

**Steps:**

1. Main flow, steps 1 and 2: prepare a change set that moves the dependency to 3.2. Expect the system's artifacts that depend on the three listed, and the references to the altered one updated.
2. Alternative flow at step 2: expect the change set kept unaccepted while the system references the removed artifact. Remove the reference, and expect the change set accepted.
3. Main flow, steps 3 and 4: accept the change set, and review the listed artifacts, revising one. Expect them suspect, then reviewed.

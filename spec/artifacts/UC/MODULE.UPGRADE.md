---
version: 1
status: draft
title: Upgrade a dependency
relationships:
  refine:
  - HLR-MODULE.UPGRADE-01
coverage:
  verify:
  - TC
---

An author moves a dependency of the project to a later release of the other specification.

**Actor:** an author, a human user.

**Main flow:**

1. The author prepares a change set that moves the dependency from release 3.1 to release 3.2.
2. reqman lists the project's artifacts that depend on interface artifacts that 3.2 alters, deprecates or removes from its interface. In the change set, it updates the references to the interface artifacts that 3.2 holds under new versions.
3. The change set is accepted, and the listed artifacts become suspect.
4. The author reviews them ([UC-IMPACT.REVIEW-02](IMPACT.REVIEW.md)): most still hold, and one is revised.

**Alternative flows:**

- At step 2, release 3.2 no longer holds in its interface an artifact that the project references. The change set waits until the author removes the reference.

**Outcome:** the project depends on release 3.2, and each of its artifacts that the upgrade could affect is reviewed.

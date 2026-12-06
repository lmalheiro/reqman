---
version: 1
status: draft
title: Depending on another spec
relationships:
  verify:
  - UC-MODULE.DEPEND-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the component's specification with a release 3.1, in another account that shares it with the system's account.

**Steps:**

1. Main flow, steps 1 and 2: declare the dependency on release 3.1. Expect it accepted.
2. Main flow, step 3: request the offers for a reference with part of an interface requirement's identifier, and derive a requirement from it. Expect the interface artifacts of 3.1 offered, and the change set accepted.
3. Main flow, step 4: request the system's graph. Expect the component's requirement, marked with its project and release.
4. Alternative flow at step 2: in a copy, make the component depend on the system, then declare the dependency. Expect it rejected, with the chain that closes the cycle.
5. Alternative flow at step 3: reference an artifact outside the component's interface. Expect the change set rejected, naming the reference.

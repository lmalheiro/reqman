---
version: 1
status: draft
title: Depend on another spec
relationships:
  refine:
  - HLR-MODULE.DEPEND-01
coverage:
  verify:
  - TC
---

An author makes a system's specification depend on the released specification of a component that the system uses.

**Actor:** an author of the system's specification, a human user.

**Preconditions:** the component's specification has a release 3.1, shared with the system's account if the component belongs to another account.

**Main flow:**

1. The author declares that the system's specification depends on release 3.1 of the component's.
2. reqman checks that the dependency closes no cycle.
3. The author writes a requirement of the system that derives from an interface requirement of the component, which reqman offers among the interface artifacts of release 3.1.
4. The system's graph shows the component's requirement, marked with its project and release.

**Alternative flows:**

- At step 2, the component's specification depends, through others, on the system's. reqman rejects the dependency, showing the chain that closes the cycle.
- At step 3, the author references an artifact outside the component's interface. reqman rejects the change set, naming the reference.

**Outcome:** the system's specification builds on the component's without copying it.

---
version: 1
status: draft
title: Resolving dependencies
relationships:
  verify:
  - FRE-MODULE.CROSSREL-01
  - FRE-MODULE.CROSSSHOW-01
  - FRE-MODULE.WHY-01
  - FRE-MODULE.CLOSED-01
  - FRE-MODULE.CYCLE-01
  - FDS-MODULE.RESOLVE-02
coverage:
  satisfy:
  - IMP
---

**Method:** API; crate tests of the core library.

**Steps:**

1. Add, from the system's artifacts, a relationship of each kind to an interface artifact of the component's release. Expect each accepted ([FRE-MODULE.CROSSREL-01](../FRE/MODULE.CROSSREL.md)).
2. Request the system's graph. Expect those interface artifacts, each marked with its project and release ([FRE-MODULE.CROSSSHOW-01](../FRE/MODULE.CROSSSHOW.md)).
3. Reference an artifact of the release outside its interface, then one absent from the release. Expect each change set rejected, naming the reference, the release, and which of the two applies ([FRE-MODULE.WHY-01](../FRE/MODULE.WHY.md)).
4. In the component, reference from an interface artifact one outside the interface. Expect it reported by the checks ([FRE-MODULE.CLOSED-01](../FRE/MODULE.CLOSED.md)).
5. Make the component's release 3.1 depend on release 1.0 of the system, then declare in the system the dependency on 3.1. Expect it rejected, with the chain of specifications and releases ([FRE-MODULE.CYCLE-01](../FRE/MODULE.CYCLE.md), [FDS-MODULE.RESOLVE-02](../FDS/MODULE.RESOLVE.md)).
6. Resolve the dependencies twice. Expect the release read once, then taken from what was kept by its tag ([FDS-MODULE.RESOLVE-02](../FDS/MODULE.RESOLVE.md)).

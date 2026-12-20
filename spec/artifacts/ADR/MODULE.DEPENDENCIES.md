---
version: 2
status: draft
title: Dependencies in the project file
relationships:
  satisfy:
  - FRE-MODULE.CROSSREL-01
  - FRE-MODULE.CROSSSHOW-01
  - FRE-MODULE.CLOSED-01
  - FRE-MODULE.WHY-01
  - FRE-MODULE.CYCLE-01
  trace:
  - ADR-MODULE.RELEASES-01
coverage:
  satisfy:
  - FDS
---

**Decision:** a project declares in its project file each specification it depends on: a name of its choosing, the other project, its repository or its project in the service, and the release. Its artifacts relate to the other's interface artifacts through identifiers that carry that name before a colon ([FRE-MODULE.CROSSREL-01](../FRE/MODULE.CROSSREL.md)).

- reqman reads each dependency at its release's tag, and of it only the interface artifacts, which a macro of their environment marks ([HLR-MODULE.INTERFACE-01](../HLR/MODULE.INTERFACE.md)). They appear on the project's views, marked with their project and release ([FRE-MODULE.CROSSSHOW-01](../FRE/MODULE.CROSSSHOW.md)).
- The checks report each reference from an interface artifact to an artifact outside the interface ([FRE-MODULE.CLOSED-01](../FRE/MODULE.CLOSED.md)).
- A change set that references an artifact of another project outside the interface of the release it depends on, or absent from that release, is rejected, naming the reference, the release, and which of the two applies ([FRE-MODULE.WHY-01](../FRE/MODULE.WHY.md)).
- reqman resolves the dependencies of each dependency, release by release, and rejects a declaration that would make a specification depend on any release of itself, showing the chain that closes the cycle ([FRE-MODULE.CYCLE-01](../FRE/MODULE.CYCLE.md)).

**Context:** [HLR-MODULE.DEPEND-01](../HLR/MODULE.DEPEND.md), [HLR-MODULE.INTERFACE-01](../HLR/MODULE.INTERFACE.md), [HLR-MODULE.ENCAPSULATE-01](../HLR/MODULE.ENCAPSULATE.md) and [HLR-MODULE.ACYCLIC-01](../HLR/MODULE.ACYCLIC.md).

**Alternatives:**

- Dependencies taken from the build system, as the code's: one declaration for both, but whether a specification's dependencies must follow the code's is an open question ([Open Questions](../../sections/introduction.open-questions.md)).
- Copies of the other specification's interface kept in the project: no access to the other repository needed, but the copies drift from their source.

**Consequences:** reading a dependency needs access to its repository: the developer's, on a workstation, or an account's share, in the service ([HLR-TENANT.SHARE-01](../HLR/TENANT.SHARE.md)). A dependency read once at its release is kept, since its tag does not move.

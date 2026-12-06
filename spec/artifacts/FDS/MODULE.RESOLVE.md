---
version: 1
status: draft
title: Resolving dependencies
relationships:
  satisfy:
  - ADR-MODULE.DEPENDENCIES-01
  trace:
  - SDS-INTEROP.PROJECTFILE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman reads the dependencies that a project file declares, and checks the references that cross from one specification to another ([ADR-MODULE.DEPENDENCIES-01](../ADR/MODULE.DEPENDENCIES.md)).

**Steps:**

1. For each dependency, read the other specification at its release's tag, from its repository or from its project in the service, and keep of its artifacts those whose front matter marks them as interface. A release, once read, is kept by its tag, which does not move.
2. Resolve each dependency's own dependencies, release by release, in a depth-first walk that keeps the chain from the project. If a project's lasting identifier appears twice on the chain, whatever the releases, refuse the declaration, showing the chain ([FRE-MODULE.CYCLE-01](../FRE/MODULE.CYCLE.md)).
3. Resolve each identifier that carries a name before a colon in the dependency of that name. Refuse a change set that references an artifact absent from the release, or outside its interface, naming the reference, the release, and which of the two applies ([FRE-MODULE.WHY-01](../FRE/MODULE.WHY.md)).
4. Report each reference from an interface artifact to an artifact outside the interface ([FRE-MODULE.CLOSED-01](../FRE/MODULE.CLOSED.md)).
5. Show the interface artifacts of each dependency on the project's views, marked with their project and release ([FRE-MODULE.CROSSSHOW-01](../FRE/MODULE.CROSSSHOW.md)).

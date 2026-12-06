---
version: 1
status: draft
title: Dependencies between specs
coverage:
  refine:
  - UC-MODULE.DEPEND-01: Show an author making a system's specification depend on a component's released specification, and deriving the system's requirements from the component's interface.
  deriveReqt:
  - FRE-MODULE.CROSSREL-01: "Settle which relationships may cross to another specification: relationships of any kind, from an artifact of the project to an interface artifact of a release the project depends on."
  - FRE-MODULE.CROSSSHOW-01: Show on the project's views the interface artifacts that its artifacts relate to, marked with the project and release they belong to.
---

reqman shall let a user declare that a project's specification depends on a release of another project's specification.

*Rationale:* a system built from components has a specification built on theirs. A component's specification is written once and depended upon, not copied into each system that uses it. The release depended on may be another account's, where that account shares it ([HLR-TENANT.SHARE-01](TENANT.SHARE.md)).

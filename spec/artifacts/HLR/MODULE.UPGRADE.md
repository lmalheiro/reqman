---
version: 1
status: draft
title: Impact of a dependency upgrade
coverage:
  refine:
  - UC-MODULE.UPGRADE-01: Show an author moving a dependency to a later release, reviewing the artifacts listed, and revising those that no longer hold.
  deriveReqt:
  - FRE-MODULE.UPSUSPECT-01: Settle that the artifacts listed become suspect when the move is accepted, to be reviewed as after any change (HLR-IMPACT.SUSPECT-01).
  - FRE-MODULE.UPREFS-01: Update, in the change set that moves the dependency, each reference to an interface artifact that the later release gives a new version.
  - FRE-MODULE.UPREMOVED-01: "Settle the case of an interface artifact that the later release removes while the project references it: the move waits until the reference goes."
---

WHEN a user moves a project's dependency to another release, reqman shall list every artifact of the project that depends on an interface artifact of the earlier release that the later release alters, deprecates or removes from its public interface.

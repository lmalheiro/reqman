---
version: 1
status: draft
title: Service and repository in step
coverage:
  refine:
  - UC-INTEROP.REPO-01: Show, once the service holds a copy, a change made in a client reaching the repository, and one merged in the repository reaching the clients.
  deriveReqt:
  - FRE-INTEROP.SYNCORDER-01: Carry changes across in the order in which they were accepted.
  - FRE-INTEROP.SYNCCLASH-01: "Settle what happens when both copies change the same artifact before either change crosses: a user reconciles them, as for concurrent change sets (HLR-COLLAB.CONCURRENT-01)."
  - FRE-INTEROP.SYNCSTATE-01: Show whether the two copies are in step, and the changes still to cross.
  - REQ
  satisfy:
  - ADR-ARCH.STORAGE-02: "Decide how the service stores its copy of a specification and keeps it in step with the repository: the unit of change the two exchange, and what happens when both copies change at once (compare HLR-COLLAB.CONCURRENT-01)."
---

WHILE the service holds a copy of a project's specification, reqman shall carry each change accepted in that copy, or in the project's version-control repository, to the other.

*Rationale:* the stakeholder wants a specification held in both places: in the service, which serves clients, agents and users at once, and in the repository, where it is reviewed beside the code ([HLR-INTEROP.VCS-01](INTEROP.VCS.md)). The time a change may take to reach the other copy is left to a derived performance requirement.

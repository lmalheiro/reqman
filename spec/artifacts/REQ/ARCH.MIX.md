---
version: 1
status: draft
title: Request mix for scaling
relationships:
  deriveReqt:
  - HLR-ARCH.SCALE-01
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The reqman service shall sustain the rise in request rate of [HLR-ARCH.SCALE-01](../HLR/ARCH.SCALE.md) for a mix in which requests that read artifacts, views or context make up *R* per cent of the requests, and requests that write, review or accept change sets the rest.

*R* is for the stakeholder to give.

*Rationale:* [HLR-ARCH.SCALE-01](../HLR/ARCH.SCALE.md) leaves the mix of requests to a derived requirement. Reads spread over the instances, while acceptances meet in the store ([ADR-ARCH.TIERS-01](../ADR/ARCH.TIERS.md)), so the mix decides how far added instances help.

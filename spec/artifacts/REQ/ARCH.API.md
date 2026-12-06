---
version: 1
status: draft
title: One described HTTP API
relationships:
  deriveReqt:
  - HLR-ARCH.TIERS-01
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The reqman service shall offer every operation of reqman through one HTTP API, which an OpenAPI document published with each release describes.

*Rationale:* [HLR-ARCH.TIERS-01](../HLR/ARCH.TIERS.md) lets clients reach the service only through a network interface. One API for clients and agents ([ADR-ARCH.TIERS-01](../ADR/ARCH.TIERS.md), [ADR-AGENT.PROTOCOL-01](../ADR/AGENT.PROTOCOL.md)) means that whatever a client does, an agent and a test can do too ([HLR-AGENT.ACCESS-01](../HLR/AGENT.ACCESS.md), [HLR-TEST.API-01](../HLR/TEST.API.md)).

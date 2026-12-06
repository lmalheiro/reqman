---
version: 1
status: draft
title: Kubernetes and PostgreSQL
relationships:
  deriveReqt:
  - HLR-ARCH.DEPLOY-01
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The reqman service shall run as several instances on a Kubernetes cluster of a version that the Kubernetes project supports, with its store in a PostgreSQL database of a version that the PostgreSQL project supports.

*Rationale:* [HLR-ARCH.DEPLOY-01](../HLR/ARCH.DEPLOY.md) leaves the cloud platforms to a derived requirement. Naming what cloud platforms have in common, rather than the platforms, keeps reqman free to move among them ([ADR-ARCH.TIERS-01](../ADR/ARCH.TIERS.md)): the major ones, Amazon Web Services, Microsoft Azure and Google Cloud among them, offer both as managed services, and an organisation's own data centre can run both. This is an assumed answer ([Open Questions](../../sections/introduction.open-questions.md)).

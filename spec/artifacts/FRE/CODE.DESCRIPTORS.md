---
version: 1
status: draft
title: Deployment descriptors read
relationships:
  deriveReqt:
  - HLR-CODE.DEPLOYMENT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall read container image definitions, Compose files, Kubernetes manifests, and the formats of deployment descriptors that an operator adds as [HLR-CODE.LANGUAGES-01](../HLR/CODE.LANGUAGES.md) lets an operator add languages.

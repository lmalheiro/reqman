---
version: 1
status: draft
title: UML deployment diagrams
coverage:
  refine:
  - UC-CODE.EXPLORE-01: Show the user reading from the deployment diagram where the system's programs run and how they connect.
  deriveReqt:
  - FRE-CODE.DESCRIPTORS-01: Settle the descriptor formats read first, for instance container image definitions, Compose files and Kubernetes manifests, and how more are added (compare HLR-CODE.LANGUAGES-01).
  - FRE-CODE.DEPLOYMAP-01: "Settle how the content of the descriptors appears in UML: as nodes, deployed artifacts and communication paths."
---

reqman shall display, as a UML deployment diagram, the deployment of the governed system that the deployment descriptors in its repository define.

*Rationale:* source code does not say where its programs run; the container image definitions, orchestration manifests and similar files beside it do. The descriptor formats reqman reads are left to derived requirements.

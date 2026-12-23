---
version: 1
status: draft
title: A domain drawn in the document
relationships:
  deriveReqt:
  - HLR-VIEW.DOCUMENT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman publishes a text that asks for the diagram of a domain, reqman shall draw, at that place, the domain's artifacts and the relationships between them.

*Rationale:* the domain overview counts a domain's artifacts ([HLR-VIEW.DOMAIN-01](../HLR/VIEW.DOMAIN.md)), and a client shows them as the graph of the domain ([FRE-VIEW.DRILLDOWN-01](VIEW.DRILLDOWN.md)). The stakeholder reads a domain best in that graph, and wants the document to show it so where its text speaks of the domain.

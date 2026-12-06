---
version: 1
status: draft
title: Domain overview
coverage:
  refine:
  - UC-VIEW.EXPLORE-01: Show a reader starting from the domain overview to find where a concern lives, then opening that domain.
  deriveReqt:
  - FRE-VIEW.DRILLDOWN-01: "Specify how a user moves from the overview into a domain: selecting a domain shows the graph of its artifacts."
  - FRE-VIEW.CROSSLINKS-01: Specify that selecting the link between two domains lists the relationships it counts.
---

reqman shall display a project's domains as a graph that a human user can zoom and pan, showing, for each domain, its number of artifacts of each type and, between two domains, the number of relationships of each kind.

*Rationale:* the overview is the map a reader starts from before they know where a concern lives. The domain overview in the Introduction is its static counterpart today.

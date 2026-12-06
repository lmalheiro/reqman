---
version: 1
status: draft
title: Domains and search on the graph
relationships:
  verify:
  - FRE-VIEW.DRILLDOWN-01
  - FRE-VIEW.CROSSLINKS-01
  - FRE-VIEW.MATCHES-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop and the web client.

**Steps:**

1. On the graph of domains, select a domain. Expect the graph of its artifacts and their relationships ([FRE-VIEW.DRILLDOWN-01](../FRE/VIEW.DRILLDOWN.md)).
2. Select the link between two domains. Expect the relationships that it counts ([FRE-VIEW.CROSSLINKS-01](../FRE/VIEW.CROSSLINKS.md)).
3. Search for a term that three artifacts hold, two of them out of view, and step through the matches. Expect each brought into view in turn ([FRE-VIEW.MATCHES-01](../FRE/VIEW.MATCHES.md)).

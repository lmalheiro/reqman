---
version: 1
status: draft
title: Filters and focus on the graph
relationships:
  verify:
  - FRE-VIEW.FILTER-01
  - FRE-VIEW.MARKFILTER-01
  - FRE-VIEW.DIRECTION-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop and the web client.

**Steps:**

1. Hide the test cases and the trace relationships, then show them again. Expect them gone, then back ([FRE-VIEW.FILTER-01](../FRE/VIEW.FILTER.md)).
2. Restrict the graph to each of the marks draft, suspect, in an open conflict, and with an unmet obligation. Expect, each time, only the artifacts that carry the mark ([FRE-VIEW.MARKFILTER-01](../FRE/VIEW.MARKFILTER.md)).
3. Focus on an artifact up the chain, down the chain, and both. Expect, each time, the artifacts in that direction alone ([FRE-VIEW.DIRECTION-01](../FRE/VIEW.DIRECTION.md)).

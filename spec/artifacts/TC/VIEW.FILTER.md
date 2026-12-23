---
version: 3
status: draft
title: Filters and focus on the graph
relationships:
  verify:
  - FRE-VIEW.FILTER-01
  - FRE-VIEW.ONETYPE-01
  - FRE-VIEW.CHANGEMARKS-01
  - FRE-VIEW.MARKFILTER-02
  - FRE-VIEW.DIRECTION-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop and the web client.

**Steps:**

1. Hide the test cases and the trace relationships, then show them again. Expect them gone, then back ([FRE-VIEW.FILTER-01](../FRE/VIEW.FILTER.md)).
2. Ask to see the test cases alone, then show every type again. Expect the test cases alone at once, then every type ([FRE-VIEW.ONETYPE-01](../FRE/VIEW.ONETYPE.md)).
3. In a change set, add an artifact, alter the title of a second, change the status of a third, and give a fourth a relationship that its kind does not allow. Expect each marked on the graph as what it is, and the dependents of the second marked as those it would make suspect ([FRE-VIEW.CHANGEMARKS-01](../FRE/VIEW.CHANGEMARKS.md)).
4. Restrict the graph to each of the marks draft, suspect, in an open conflict, with an unmet obligation, new, altered, changed in its status or relationships, and in breach of a rule. Expect, each time, only the artifacts that carry the mark ([FRE-VIEW.MARKFILTER-02](../FRE/VIEW.MARKFILTER.md)).
5. Focus on an artifact up the chain, down the chain, and both. Expect, each time, the artifacts in that direction alone ([FRE-VIEW.DIRECTION-01](../FRE/VIEW.DIRECTION.md)).

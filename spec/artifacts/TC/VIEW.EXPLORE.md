---
version: 1
status: draft
title: Exploring a specification
relationships:
  verify:
  - UC-VIEW.EXPLORE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the sample project, with artifacts in three domains, relationships between them, a suspect artifact, an open conflict and an unmet obligation.

**Steps:**

1. Main flow, step 1: request the domain overview. Expect each domain with its number of artifacts of each type, and the number of relationships between each two domains.
2. Main flow, step 2: request the relationships of the link between two domains, then the graph of one of them. Expect the relationships that the link counts, then the domain's artifacts and relationships.
3. Main flow, step 3: request the graph without the test cases and the trace relationships. Expect neither in it.
4. Main flow, step 4: search the graph for a term that three artifacts hold. Expect the three matches, in order, each with its place in the view.
5. Main flow, step 5: focus on an artifact down the chain to depth one, then two, then up the chain. Expect, each time, the artifacts at those depths in that direction.
6. Main flow, step 6: select the suspect artifact. Expect its full content, with its status, its suspect and conflict marks, and the state of its obligations.

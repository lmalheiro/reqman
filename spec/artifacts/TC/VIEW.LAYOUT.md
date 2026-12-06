---
version: 1
status: draft
title: Laying out a graph
relationships:
  verify:
  - FDS-VIEW.DRAW-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of `reqman-layout`; API.

**Steps:**

1. Lay out a graph that holds a cycle. Expect the most abstract artifacts on the first layer, each node on the layer of the longest path from it to a node that targets none, and the cycle drawn with one edge reversed ([FDS-VIEW.DRAW-01](../FDS/VIEW.DRAW.md)).
2. Lay out the same graph and selection from the same previous order, in WebAssembly and natively. Expect the same layout ([FDS-VIEW.DRAW-01](../FDS/VIEW.DRAW.md)).
3. Request a graph smaller than the client's threshold, then one larger. Expect the first laid out in the client, and the second in a job of the service, whose layout a second request receives without a new job ([FDS-VIEW.DRAW-01](../FDS/VIEW.DRAW.md)).

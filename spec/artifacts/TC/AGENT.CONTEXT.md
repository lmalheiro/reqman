---
version: 2
status: draft
title: The context an agent receives
relationships:
  verify:
  - FRE-AGENT.DIAGRAMS-01
  - FRE-AGENT.EXPECTED-01
  - FRE-AGENT.DIRECTION-01
  - FRE-AGENT.PAGED-01
  - FDS-AGENT.CONTEXT-02
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces; crate tests of the core library.

**Steps:**

1. Request an artifact whose body holds a TikZ diagram, links to artifacts and a link to a parameter. Expect the diagram as the LaTeX in which it is written, each link to an artifact as its identifier, and the parameter as its range ([FRE-AGENT.DIAGRAMS-01](../FRE/AGENT.DIAGRAMS.md), [FDS-AGENT.CONTEXT-02](../FDS/AGENT.CONTEXT.md)).
2. Request an identifier that two obligations name but no artifact bears yet, then one that an obligation names and an artifact bears. Expect the obligations with their notes, each time ([FRE-AGENT.EXPECTED-01](../FRE/AGENT.EXPECTED.md)).
3. Request an artifact's context to depth two, up, down and both. Expect, each time, the artifacts in that direction alone, by distance and then by identifier ([FRE-AGENT.DIRECTION-01](../FRE/AGENT.DIRECTION.md)).
4. Request a context with a bound of four kilobytes, and follow the cursor while another user accepts change sets. Expect no response above the bound, and each artifact of the context once ([FRE-AGENT.PAGED-01](../FRE/AGENT.PAGED.md), [FDS-AGENT.CONTEXT-02](../FDS/AGENT.CONTEXT.md)).
5. Request with a bound smaller than the next artifact. Expect that artifact's size; ask again with that size, and expect the artifact ([FDS-AGENT.CONTEXT-02](../FDS/AGENT.CONTEXT.md)).

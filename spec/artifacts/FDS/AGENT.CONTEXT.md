---
version: 2
status: draft
title: Rendering an agent's context
relationships:
  satisfy:
  - ADR-AGENT.CONTEXT-02
  trace:
  - SDS-AGENT.SURFACES-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

An agent's request for an artifact returns Markdown, which the core library renders from the artifact's source and its neighbourhood ([ADR-AGENT.CONTEXT-02](../ADR/AGENT.CONTEXT.md)).

**Steps:**

1. Read the state at the head of the log, or at the position that the request's cursor names.
2. Take the requested artifact, if the specification holds it, and the obligations of other artifacts that name its identifier, with their notes, whether it exists or not ([FRE-AGENT.EXPECTED-01](../FRE/AGENT.EXPECTED.md)).
3. Walk the relationships up, down or both, as the agent asks, to the depth it asks, in order of distance and then of identifier ([FRE-AGENT.DIRECTION-01](../FRE/AGENT.DIRECTION.md)).
4. Render each artifact: a header with its identifier, title, type, stereotype and status; its body as Markdown, with each link to an artifact replaced by its identifier, each link to a parameter by its range, and each diagram given as the LaTeX in which it is written; its relationships and obligations as lists; and the marks that a client shows, test results included ([FRE-TEST.AGENTRESULTS-01](../FRE/TEST.AGENTRESULTS.md)).
5. Where the agent bounds the size, add the rendered artifacts in their order while the response stays within the bound, and return with them a cursor that names the position of the log, the request and the next artifact. A response that cannot hold the next artifact whole holds instead its size, so that the agent can ask again with a larger bound ([FRE-AGENT.PAGED-01](../FRE/AGENT.PAGED.md)).

**Invariants:** the pages of one request read one state, so an agent that follows the cursor sees no artifact twice and misses none, whatever is accepted meanwhile.

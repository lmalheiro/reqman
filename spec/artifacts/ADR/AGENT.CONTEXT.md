---
version: 2
status: draft
title: Context rendered from the source
relationships:
  satisfy:
  - FRE-AGENT.DIAGRAMS-01
  - FRE-AGENT.EXPECTED-01
  - FRE-AGENT.DIRECTION-01
  - FRE-AGENT.PAGED-01
  - FRE-TEST.AGENTRESULTS-01
  trace:
  - ADR-AGENT.PROTOCOL-01
  - ADR-INTEROP.FORMAT-03
coverage:
  satisfy:
  - FDS
---

**Decision:** an agent's request for an artifact returns Markdown that reqman renders from the artifact's source: a header with the identifier, title, type, stereotype and status; the body; the relationships and coverage obligations as lists; and the marks that a client shows, test results included ([FRE-TEST.AGENTRESULTS-01](../FRE/TEST.AGENTRESULTS.md)).

- Diagrams stay as the LaTeX in which they are written ([FRE-AGENT.DIAGRAMS-01](../FRE/AGENT.DIAGRAMS.md)). References to artifacts become their identifiers, and no macro of the package is left.
- The response holds the obligations that name the requested identifier, with their notes, whether or not the specification holds the artifact yet ([FRE-AGENT.EXPECTED-01](../FRE/AGENT.EXPECTED.md)).
- The related artifacts are those up the chain, down the chain, or both, as the agent asks, to the depth it asks ([FRE-AGENT.DIRECTION-01](../FRE/AGENT.DIRECTION.md)).
- An agent may bound a response's size in bytes. reqman then returns whole artifacts up to that size, the nearest first, with a cursor for the rest ([FRE-AGENT.PAGED-01](../FRE/AGENT.PAGED.md)).

**Context:** [HLR-AGENT.CONTEXT-01](../HLR/AGENT.CONTEXT.md) returns an artifact with its neighbourhood as Markdown, free of the markup of the source format. The predecessor's reqman-context script reads a JSON export that the build writes.

**Alternatives:**

- The artifact's source itself: no rendering, but its macros are noise to an agent, and take up its context.
- JSON: exact structure, but agents read and quote Markdown more readily, and [HLR-AGENT.CONTEXT-01](../HLR/AGENT.CONTEXT.md) asks for Markdown.

**Consequences:** one rendering serves the API, the MCP server and the command-line program. Sizes are counted in bytes, which, unlike tokens, do not differ from one model to another.

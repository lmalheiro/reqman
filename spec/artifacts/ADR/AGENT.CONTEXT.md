---
version: 1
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
  - ADR-INTEROP.FORMAT-01
coverage:
  satisfy:
  - FDS
---

**Decision:** an agent's request for an artifact returns Markdown that reqman renders from the artifact's file: a header with the identifier, title, type, stereotype and status; the body as written; the relationships and coverage obligations as lists; and the marks that a client shows, test results included ([FRE-TEST.AGENTRESULTS-01](../FRE/TEST.AGENTRESULTS.md)).

- Diagrams stay as the Mermaid text in which they are written ([FRE-AGENT.DIAGRAMS-01](../FRE/AGENT.DIAGRAMS.md)). Links to artifacts become their identifiers, and the front matter is not shown as YAML.
- The response holds the obligations that name the requested identifier, with their notes, whether or not the specification holds the artifact yet ([FRE-AGENT.EXPECTED-01](../FRE/AGENT.EXPECTED.md)).
- The related artifacts are those up the chain, down the chain, or both, as the agent asks, to the depth it asks ([FRE-AGENT.DIRECTION-01](../FRE/AGENT.DIRECTION.md)).
- An agent may bound a response's size in bytes. reqman then returns whole artifacts up to that size, the nearest first, with a cursor for the rest ([FRE-AGENT.PAGED-01](../FRE/AGENT.PAGED.md)).

**Context:** [HLR-AGENT.CONTEXT-01](../HLR/AGENT.CONTEXT.md) returns an artifact with its neighbourhood as Markdown, free of the markup of the source format. The predecessor's reqman-context script reads a JSON export that the build writes.

**Alternatives:**

- The artifact's file itself: no rendering, but front matter, relative links and the project's conventions are noise to an agent.
- JSON: exact structure, but agents read and quote Markdown more readily, and [HLR-AGENT.CONTEXT-01](../HLR/AGENT.CONTEXT.md) asks for Markdown.

**Consequences:** one rendering serves the API, the MCP server and the command-line program. Sizes are counted in bytes, which, unlike tokens, do not differ from one model to another.

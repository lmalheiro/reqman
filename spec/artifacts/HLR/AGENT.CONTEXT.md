---
version: 1
status: draft
title: Scoped context for agents
coverage:
  refine:
  - UC-AGENT.CODE-01: Show a coding agent fetching the artifact it implements, with its neighbourhood, sized for its context.
  deriveReqt:
  - FRE-AGENT.DIAGRAMS-01: "Settle the question the high-level requirement leaves open: a diagram travels as the text it is written in (FRE-EDIT.DIAGRAM-01)."
  - FRE-AGENT.EXPECTED-01: Return with an artifact the obligations that name it, with their notes, as the reqman-context skill does, even before the artifact is written.
  - FRE-AGENT.DIRECTION-01: Let the agent restrict the related artifacts to those up the refinement chain, down it, or both.
  - FRE-AGENT.PAGED-01: Let an agent bound the size of a response, and fetch the rest in further responses.
---

WHEN an agent requests an artifact, reqman shall return it, with the artifacts related to it up to the depth requested, as Markdown text free of the markup of the specification's source format.

*Rationale:* an agent's context is limited. It needs the artifact it works on and that artifact's neighbourhood, not whole chapters; the `reqman-context` skill does this today. How diagrams travel is left to derived requirements.

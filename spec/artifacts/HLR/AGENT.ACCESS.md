---
version: 1
status: draft
title: Programmatic access for agents
coverage:
  refine:
  - UC-AGENT.CODE-01: Show a coding agent reading, through the programmatic interface, the requirements its task needs.
  - UC-AGENT.DRAFT-01: Show a specification agent writing and checking artifacts through the programmatic interface.
  deriveReqt:
  - FRE-AGENT.DESCRIBE-01: Let an agent discover the operations of the interface, with their inputs and outputs, from the interface itself.
  - FRE-AGENT.VIEWDATA-01: "Settle what an agent receives in place of a graph or a diagram: its elements and their relationships, as structured text."
  - FRE-AGENT.REFUSAL-01: "Specify what a refused request returns: the reason, and the rule or role that refused it, so that the agent can correct its request."
  satisfy:
  - ADR-AGENT.PROTOCOL-01: Choose the protocols through which agents reach reqman. Candidates include the Model Context Protocol and a command-line interface like the reqman-context script of the predecessor toolchain.
---

reqman shall give agents a programmatic interface to every operation that a client offers a human user, with the content of each view in place of its graphical display.

*Rationale:* agents are users of reqman in their own right, not readers of an export; whatever a human user can do to a specification, an agent acting for one can do too, under the same rules.

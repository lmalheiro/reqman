---
version: 1
status: draft
title: Proposals from the spec's habits
relationships:
  satisfy:
  - FRE-EDIT.ONGRAPH-01
  - FRE-EDIT.STARTED-02
  trace:
  - ADR-EDIT.EDITOR-02
  - ADR-VIEW.GRAPH-01
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman proposes what a new artifact or a new relationship starts with from what most artifacts of the specification do, and writes nothing until the author saves it.

- Between two artifacts, it proposes the kind and the direction that most relationships between their two types have ([FRE-EDIT.ONGRAPH-01](../FRE/EDIT.ONGRAPH.md)).
- For a new artifact, it proposes the obligations that most artifacts of its type declare, and the place after the last artifact of its type and domain. If the new artifact answers another one, it takes that one's SUBID, where no artifact of its type has it ([FRE-EDIT.STARTED-02](../FRE/EDIT.STARTED.md)).
- A proposal opens in the same form as any edit, where the author changes, saves or discards it.

**Context:** a specification has habits that no rule states: a design satisfies the decisions, a test case verifies the design, and each takes the name of what it answers. Two specifications do not have the same ones.

**Alternatives:**

- A template for each type, in the project file: exact, but one more thing to write and to keep in step, and missing from a specification that has just been opened.
- A question, as soon as the author draws a line, of which kind the relationship is: never wrong, but asked each time, with nearly always the same answer, when the form shows the kind and lets the author change it.
- Proposals from a language model: it could propose the text as well, but not foreseeably, and not on a workstation alone. Agents propose text through an interface of their own ([HLR-AGENT.ACCESS-01](../HLR/AGENT.ACCESS.md)).

**Consequences:** the proposals get better as a specification grows, and are poor in an empty one. reqman also proposes a habit that breaches a rule; the form then shows the breach ([FRE-EDIT.BREACHAT-01](../FRE/EDIT.BREACHAT.md)).

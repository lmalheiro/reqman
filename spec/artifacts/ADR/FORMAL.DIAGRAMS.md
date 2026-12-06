---
version: 1
status: draft
title: Diagrams from the state graph
relationships:
  satisfy:
  - FRE-FORMAL.INITIAL-01
  - FRE-FORMAL.BOUND-01
  - FRE-FORMAL.COMPARE-01
  trace:
  - ADR-FORMAL.LANGUAGES-01
  - ADR-VIEW.GRAPH-01
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman draws the state diagram of a formal model from the graph of states that the model checker writes out, as tla-diagram does ([the TLA+ appendix](../../sections/formal-verification-with-tla.md)). As a job, the service runs the checker on the model, up to the number of states that the project sets, reads the graph, and projects each state onto the variables that the user selected: each combination of their values is a state of the diagram, and each action that changes them a transition.

- The values that the selected variables take in the initial states are marked ([FRE-FORMAL.INITIAL-01](../FRE/FORMAL.INITIAL.md)).
- If the model has more reachable states than the limit, the diagram is drawn from those reached within it, and says that it is partial ([FRE-FORMAL.BOUND-01](../FRE/FORMAL.BOUND.md)).
- The diagram can be shown beside the state machine that reqman draws from a type of the code ([HLR-CODE.STATE-01](../HLR/CODE.STATE.md)), in two panes ([FRE-FORMAL.COMPARE-01](../FRE/FORMAL.COMPARE.md)).

**Context:** [HLR-FORMAL.DIAGRAM-01](../HLR/FORMAL.DIAGRAM.md) draws the values of selected variables in a model's reachable states.

**Alternatives:**

- Diagrams drawn from the model's text: no checker to run, but which states are reachable, and which actions change the selected variables, is known only by exploring.
- Diagrams drawn by hand, in Mermaid, in the body: no tool needed, but they drift from the model.

**Consequences:** the service needs the checker of each language whose models it draws; everystate, written in Rust, can run within the service.

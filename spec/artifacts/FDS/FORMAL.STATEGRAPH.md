---
version: 1
status: draft
title: Projecting a state graph
relationships:
  satisfy:
  - ADR-FORMAL.DIAGRAMS-02
  trace:
  - FDS-VIEW.DRAW-01
  - SDS-CODE.VIEWKINDS-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The service draws the state diagram of a formal model, as a job, from the graph of states that the model's checker writes ([ADR-FORMAL.DIAGRAMS-02](../ADR/FORMAL.DIAGRAMS.md)).

**Steps:**

1. Run the checker on the model with the option that writes the graph of reachable states, and stop it once the graph holds the number of states that the project file sets. everystate runs within the service; another checker runs as the command that the project file sets.
2. Read the graph through the language's extension: each state with the values of its variables, each edge with its action, and the initial states.
3. Project each state onto the variables that the user selected. Each distinct combination of their values is a state of the diagram, and each edge whose ends project onto two different states is a transition, labelled with its action, drawn once per pair of states and action.
4. Mark the projections of the initial states ([FRE-FORMAL.INITIAL-01](../FRE/FORMAL.INITIAL.md)), and mark the diagram as partial if the checker was stopped at the limit ([FRE-FORMAL.BOUND-01](../FRE/FORMAL.BOUND.md)).
5. Lay out and draw the diagram as a state machine view, beside the state machine of a type of the code where the user asks ([FRE-FORMAL.COMPARE-01](../FRE/FORMAL.COMPARE.md)).

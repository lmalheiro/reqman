---
version: 1
status: draft
title: State diagrams of a model
relationships:
  verify:
  - FRE-FORMAL.INITIAL-01
  - FRE-FORMAL.BOUND-01
  - FRE-FORMAL.COMPARE-01
  - FDS-FORMAL.STATEGRAPH-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; client, for the diagrams side by side.

**Setup:** a model with two variables whose graph of reachable states is known, and a type of the code with its transition markers.

**Steps:**

1. Request the diagram of one variable. Expect one state per value that the variable takes, one transition per pair of states and action whose edge joins them, labelled with the action, and the initial value marked ([FRE-FORMAL.INITIAL-01](../FRE/FORMAL.INITIAL.md), [FDS-FORMAL.STATEGRAPH-01](../FDS/FORMAL.STATEGRAPH.md)).
2. Request it for both variables. Expect one state per combination of their values in a reachable state ([FDS-FORMAL.STATEGRAPH-01](../FDS/FORMAL.STATEGRAPH.md)).
3. Set the project's limit below the number of reachable states. Expect the diagram drawn from the states reached within it, and stated as partial ([FRE-FORMAL.BOUND-01](../FRE/FORMAL.BOUND.md)).
4. Display the diagram beside the state machine of the type. Expect both, side by side ([FRE-FORMAL.COMPARE-01](../FRE/FORMAL.COMPARE.md)).

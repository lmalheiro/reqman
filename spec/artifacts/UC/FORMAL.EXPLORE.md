---
version: 1
status: draft
title: Explore a formal model
relationships:
  refine:
  - HLR-FORMAL.DIAGRAM-01
coverage:
  verify:
  - TC
---

A reader explores the lifecycle that a formal model allows.

**Actor:** a reader, a human user.

**Main flow:**

1. The reader selects a formal model of the specification, and one of its variables: the status of a change set.
2. reqman displays, as a state machine diagram, the values that the variable takes in the model's reachable states, with the actions that change them, and marks its initial value.
3. The reader adds a second variable to see how the two combine.
4. The reader sets the diagram beside the state machine diagram that the code makes for the same lifecycle ([UC-CODE.EXPLORE-01](CODE.EXPLORE.md)), and compares them.

**Alternative flows:**

- At step 2, the model has more reachable states than the project's limit. reqman draws the diagram from the states reached within the limit, and says so on the diagram.

**Outcome:** the reader sees the lifecycle that the design allows, and how the code's compares with it.

---
version: 1
status: draft
title: Exploring a formal model
relationships:
  verify:
  - UC-FORMAL.EXPLORE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Steps:**

1. Main flow, steps 1 and 2: request the state diagram of the model of a change set's lifecycle for the status variable. Expect the values that it takes in the reachable states, the actions that change them, and its initial value marked.
2. Main flow, step 3: add a second variable. Expect a state for each combination of the two variables' values that a reachable state holds.
3. Main flow, step 4: request the diagram beside the state machine of the type of the code that holds the same lifecycle. Expect both.
4. Alternative flow at step 2: set the project's limit below the model's number of reachable states. Expect the diagram drawn from the states within the limit, stated as partial.

---
version: 1
status: draft
title: Formalise requirements
relationships:
  refine:
  - HLR-FORMAL.ARTIFACT-01
  - HLR-FORMAL.TRACE-01
coverage:
  verify:
  - TC
---

A user, helped by an agent, states requirements formally, and has a tool check them.

**Actors:** an author, a human user; an agent that acts for them.

**Main flow:**

1. The author chooses the requirements on the lifecycle of a change set to formalise.
2. The agent drafts a formal model of the lifecycle, with properties that state those requirements. The author adds the model to the specification as an artifact, in a change set.
3. The author links each property to the requirements it formalises. reqman lists the model's properties by name, and reports any property that formalises nothing.
4. The author runs the model's check. reqman shows, with each requirement, the properties that formalise it.
5. The change set is approved and accepted. From then on, the statements of the properties change only with a human user's approval.

**Alternative flows:**

- At step 2, the agent drafts theorems about the code and their proofs instead of a model. The author reviews the statements of the theorems before the change set is accepted. reqman lists the axioms that the proofs rest on, and reports those that no accepted artifact states.

**Outcome:** the requirements are stated formally, linked to the properties or theorems that state them, and checked.

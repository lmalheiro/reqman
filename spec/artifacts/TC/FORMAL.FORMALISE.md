---
version: 1
status: draft
title: Formalising requirements
relationships:
  verify:
  - UC-FORMAL.FORMALISE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Steps:**

1. Main flow, steps 1 and 2: as the agent, draft a model of the lifecycle of a change set with three properties, and, as the author, add it in a change set. Expect the model held as an artifact.
2. Main flow, step 3: link two properties to the requirements they formalise. Expect the three properties listed by name, and the third reported as formalising nothing.
3. Main flow, step 4: run the model's check. Expect each requirement shown with the properties that formalise it.
4. Main flow, step 5: accept the change set, then, as the agent, alter a property's statement. Expect the alteration to wait for a human user's approval.
5. Alternative flow at step 2: as the agent, draft a theorem about the code and its proof, resting on an axiom that no artifact states. Expect the axiom listed and reported, and the change set waiting for a human user's approval of the theorem's statement.

---
version: 1
status: draft
title: Auditing a specification
relationships:
  verify:
  - UC-CHECK.AUDIT-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the sample project, holding an obligation that names an artifact still to write, an obligation that an existing artifact does not meet, an unaccounted artifact, a breach of a relationship rule, a statement with a vague term, a suspect artifact, an open finding and an open conflict.

**Steps:**

1. Main flow, steps 1 to 3: request the checks. Expect each of the gaps and breaches above, the vague term quoted, and the artifact still to write in the plan, apart from the obligation that an existing artifact does not meet.
2. Main flow, step 4: attach a finding to an artifact, naming the rule and the words, with a fix. Expect it recorded on the artifact.
3. Main flow, steps 5 and 6: as the author, resolve one finding with a change set that revises the artifact, and another with the reason that the statement stands. Expect both closed.
4. Alternative flow, agent reviewer: as an agent, request the project's authoring rules and the checks, and attach a finding. Expect the rules and the report, and the finding recorded with the agent as its author.
5. Alternative flow at step 5: give an artifact a new version while a finding on it is open. Expect the finding open, shown as made on the earlier version.

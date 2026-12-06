---
version: 1
status: draft
title: Draft artifacts with an agent
relationships:
  refine:
  - HLR-AGENT.ACCESS-01
  - HLR-AGENT.APPROVAL-01
coverage:
  verify:
  - TC
---

A specification agent drafts and revises artifacts for a human user, through reqman's programmatic interface.

**Actors:** an author, a human user; a specification agent that acts for them.

**Main flow:**

1. The author asks the agent to derive the functional requirements of a high-level requirement.
2. The agent requests the project's authoring rules, each with its explanation and whether it blocks a change, and the high-level requirement's context, with the notes of the obligations that name the artifacts to write.
3. The agent drafts the requirements in a change set, and requests the checks. reqman returns the breaches as text, and the agent removes them.
4. To align them, the agent also alters an accepted requirement, and sets another to accepted. It submits the change set.
5. reqman keeps the change set unaccepted, and shows the author which of its artifacts need a human user's approval, and why.
6. The author reviews those artifacts and approves the change set, which is accepted.

**Alternative flows:**

- At step 3, the agent requests an operation that the author's roles do not allow. reqman refuses it, naming the role concerned.
- At step 6, the author does not approve the alteration of the accepted requirement. The change set stays unaccepted until the agent withdraws that alteration.

**Outcome:** the agent's drafts enter the specification, and what the project had agreed on changes only with a human user's approval.

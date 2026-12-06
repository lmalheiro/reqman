---
version: 2
status: draft
title: Review suspect dependents
relationships:
  refine:
  - HLR-IMPACT.SUSPECT-01
  - HLR-IMPACT.PROPOSAL-01
  - HLR-AGENT.REVIEW-01
coverage:
  verify:
  - TC
---

After a change is accepted, users review the dependents it made suspect, one step down the refinement chain at a time.

**Actors:** a human user responsible for the dependents; an agent that acts for them.

**Preconditions:** a change set that alters an artifact has been accepted, and the artifact's direct dependents are suspect.

**Main flow:**

1. The human user lists the suspect dependents.
2. For each, the user reads the alteration that made it suspect: the altered artifact's versions before and after, and the differences between them.
3. Where the dependent still holds, the user records a review saying so, which ends its suspicion.
4. Where the dependent no longer holds, the user revises it in a change set, with a review that names the change set. When the change set is accepted, the dependent's suspicion ends, and its own dependents become suspect.
5. The users repeat the review one step further down the chain, until no artifact is suspect.

**Alternative flows:**

- At step 1, the human user asks the agent to review the suspect dependents, and the agent carries out steps 2 and 3. Its review of a draft or proposed dependent ends the suspicion at once; that of an accepted or implemented one waits for the human user's approval. The human user lists the waiting reviews, and approves several at once, rejecting one.
- At step 4, the agent attaches to the dependent a change set that revises it in response to the change. The human user reads the attached revision, and accepts or rejects it. An accepted revision records the review of its dependent, and makes the dependent's own dependents suspect.

**Outcome:** every artifact that the change reached is reviewed: it still holds, or it is revised.

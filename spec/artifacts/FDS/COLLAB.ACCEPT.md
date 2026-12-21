---
version: 2
status: draft
title: Accepting a change set
relationships:
  satisfy:
  - ADR-MODEL.LOG-02
  - ADR-COLLAB.CHANGESETS-01
  - REQ-ARCH.COMMIT-01
  trace:
  - FDS-IMPACT.GENERATE-01
  - FDS-EDIT.INPLACE-03
  - FDS-COLLAB.REVIEW-02
  - SDS-MODEL.STORE-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Where the service holds a specification, a change set is accepted in one transaction of the store, which applies all its edits or none ([ADR-MODEL.LOG-02](../ADR/MODEL.LOG.md), [ADR-COLLAB.CHANGESETS-01](../ADR/COLLAB.CHANGESETS.md)).

**Steps:**

1. Lock the project's row, so that the acceptances of one project follow one another, while those of different projects proceed together.
2. Read the state at the head of the log, and compare, artifact by artifact and section by section, the versions from which the change set started with the current ones. Refuse, listing them, if an artifact or a section that the change set alters has changed meanwhile ([FRE-COLLAB.PERARTIFACT-01](../FRE/COLLAB.PERARTIFACT.md)).
3. Compute the generated edits again from the current state ([FDS-IMPACT.GENERATE-01](IMPACT.GENERATE.md)), and refuse if they list a refusal.
4. Apply the author's edits and the generated ones, and validate the result with the core library. Refuse if an edit cannot be applied, naming it ([FRE-COLLAB.ATOMIC-01](../FRE/COLLAB.ATOMIC.md)), or if the result brings in a breach of a blocking rule.
5. Refuse if the change set lacks an approval it needs, from the reviewers that the project requires, or from a human user for an agent's change ([HLR-AGENT.APPROVAL-01](../HLR/AGENT.APPROVAL.md)), or if an approval names an earlier revision ([FDS-COLLAB.REVIEW-02](COLLAB.REVIEW.md)).
6. Append to the log one entry for each artifact and section changed, with its complete new state, and the new text of each source file that holds them, rewritten in place from its current one ([FDS-EDIT.INPLACE-03](EDIT.INPLACE.md)). Record the time of acceptance and, for each suspect mark that the change set answers, a review that revises the dependent with it ([FRE-IMPACT.PROPOSED-01](../FRE/IMPACT.PROPOSED.md)). Update the derived indexes, and write the event of the acceptance.
7. Commit. The service reports the change set as accepted only once the commit has returned ([REQ-ARCH.COMMIT-01](../REQ/ARCH.COMMIT.md)).

**Failures:** a refusal rolls the transaction back, leaving the change set unaccepted and the log unchanged. If the instance fails before it answers, the client sends the request again with its idempotency key, and learns the outcome of the transaction, which took place once or not at all ([SDS-ARCH.API-01](../SDS/ARCH.API.md)).

---
version: 2
status: draft
title: Settle a conflict
relationships:
  refine:
  - HLR-CONFLICT.CANDIDATE-01
  - HLR-CONFLICT.RECORD-01
coverage:
  verify:
  - TC
---

A conflict between two artifacts is recorded and resolved.

**Actors:** a human user who records and resolves a conflict; the user, human or agent, or the check that reports a candidate conflict.

**Main flow:**

1. A human user finds that two artifacts cannot both be met, and records a conflict between them in a change set. Once the change set is accepted, the conflict is open, and shown on both artifacts.
2. The human user prepares a change set that alters one of the artifacts so that both can be met, and records the conflict's resolution, naming that change set.
3. When the change set is accepted, reqman closes the conflict.

**Alternative flows:**

- At step 1, the checks find two artifacts that allow ranges of one parameter with no value in common, and report the pair as a candidate conflict, with the parameter and both ranges. A human user examines the candidate and confirms it, and it becomes an open conflict.
- At step 1, an agent reports a candidate instead, giving the statements it finds incompatible. It stays a candidate until a human user decides on it.
- At step 1, the human user examines a candidate, finds no conflict, and dismisses it. reqman does not report it again while neither artifact takes a new version.
- At step 2, the project accepts the conflict. The human user records a decision that keeps both artifacts as they are, with its reasons, and reqman closes the conflict.

**Outcome:** each conflict is removed by a change, or accepted by a recorded decision, and a human user decided which.

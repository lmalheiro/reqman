---
version: 1
status: draft
title: Check a change in CI
relationships:
  refine:
  - HLR-CHECK.CI-01
  - HLR-FORMAL.CHECK-01
coverage:
  verify:
  - TC
---

The continuous integration of the governed system's repository runs reqman's check on a pull request, and fails it on a blocking breach that it brings in.

**Actors:** a developer or a coding agent, who opens the pull request; the repository's continuous integration.

**Main flow:**

1. The developer opens a pull request that alters artifacts of the specification, and code that cites them.
2. Continuous integration runs reqman's check on the pull request.
3. reqman reports each breach that the change brings into the specification or its traceability, blocking or not, with the artifact or the source location of each.
4. One breach is blocking: a citation of a superseded version of an artifact. reqman fails the check.
5. The developer runs the same check on their workstation, updates the citation, and pushes the fix.
6. The check passes, and the pull request can merge.

**Alternative flows:**

- At step 3, the change also alters code under proof. reqman runs the checks of the proofs it reaches, and one fails. reqman fails the check, naming the theorem that failed, the requirements it formalises, and the proof assistant's output. The developer repairs the code or the proof. The same holds for a change that breaks a model check.
- At step 3, the specification already held a breach before the change. reqman does not fail the change for it.

**Outcome:** no change merges that brings in a breach of a blocking rule or breaks a formal check.

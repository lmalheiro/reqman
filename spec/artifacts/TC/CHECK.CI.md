---
version: 1
status: draft
title: Checking a change in CI
relationships:
  verify:
  - UC-CHECK.CI-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with a repository and its continuous integration in the fixtures.

**Steps:**

1. Main flow, steps 1 to 4: open a pull request that alters an artifact and adds code that cites the artifact's superseded version. Expect each breach reported, blocking or not, with its artifact or source location, and the check failed on the citation.
2. Main flow, steps 5 and 6: run the check on a workstation, with the same revisions. Expect the same report. Update the citation and push. Expect the check passed.
3. Alternative flow, proofs: push a change to code under proof that breaks a theorem. Expect the check failed, naming the theorem, the requirements that it formalises, and the proof assistant's output. Do the same with a change that breaks a model check, and expect it failed in the same way.
4. Alternative flow, earlier breach: open a pull request on a base that already holds a blocking breach, without altering it. Expect the check passed.

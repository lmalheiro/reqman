---
version: 1
status: draft
title: Assess a change's impact
relationships:
  refine:
  - HLR-IMPACT.ANALYSIS-01
  - HLR-IMPACT.SOURCE-01
coverage:
  verify:
  - TC
---

A user assesses what a change set reaches, in the specification and in the code, before it is accepted.

**Actor:** an author or a reviewer, human user or agent.

**Main flow:**

1. The user opens a change set that alters an accepted artifact, before submitting it or while reviewing it.
2. The user requests its impact, to a depth of two.
3. reqman lists the dependents that the change reaches, each with a shortest chain of relationships from the altered artifact.
4. reqman lists the locations in the source code that cite the altered artifact or a dependent the change reaches, each with its kind and the version it cites.
5. The user judges the change worth what it reaches, and submits or approves it.

**Alternative flows:**

- At step 1, the change set removes an artifact or deprecates it. Its dependents are reached as an alteration reaches them.
- At step 5, the change reaches more than the user expected, and they narrow it.

**Outcome:** before acceptance, the user knows which artifacts the change will make suspect, and which code may no longer meet them.

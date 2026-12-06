---
version: 1
status: draft
title: Implement a change with an agent
relationships:
  refine:
  - HLR-SCOPE.RAC-01
  - HLR-AGENT.ACCESS-01
  - HLR-AGENT.CONTEXT-01
coverage:
  verify:
  - TC
---

A developer has a coding agent implement a change that alters the specification and the code together, as requirements as code.

**Actors:** a developer, a human user; a coding agent that acts for them.

**Main flow:**

1. The developer asks the agent to implement a functional requirement.
2. The agent discovers reqman's operations from its programmatic interface, and requests the requirement with its neighbourhood, up the chain to the high-level requirement and down to its test cases, as Markdown, within the size it can take.
3. The agent writes the code and its tests, with markers and test names that cite the requirement.
4. The agent finds that a further functional requirement is needed, drafts it in the specification's text files, and runs reqman's check on the workstation.
5. The agent opens a pull request with the code, the tests and the new artifact, forty files in all.
6. Continuous integration runs reqman's check ([UC-CHECK.CI-01](CHECK.CI.md)), and the pull request carries reqman's account of the change, artifact by artifact.
7. The developer reviews the account and the code, and approves the pull request. It merges, and reqman takes the change as one change set, recording the agent as its author, acting for the developer.

**Alternative flows:**

- At step 2, an obligation of another artifact names the requirement. reqman returns the obligation's note with it.
- At step 4, the agent alters an accepted artifact. The pull request fails its check until a human user approves it ([FRE-AGENT.APPROVALREPO-01](../FRE/AGENT.APPROVALREPO.md)).

**Outcome:** the code and its specification change together, at the pace of an agent, and nothing merges unchecked or unreviewed.

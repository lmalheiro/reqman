---
version: 1
status: draft
title: Implementing with an agent
relationships:
  verify:
  - UC-AGENT.CODE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with a repository in the fixtures; the agent is a test client that calls the MCP server.

**Steps:**

1. Main flow, steps 1 and 2: as the agent, list the operations, then request a functional requirement up to its high-level requirement and down to its test cases, within a bound. Expect the operations described, and the context as Markdown within the bound.
2. Main flow, steps 3 and 4: as the agent, add code and tests that cite the requirement, draft a further requirement in the text files, and run the check on the workstation. Expect the check passed.
3. Main flow, steps 5 and 6: open the pull request, of forty files. Expect the CI check passed, and reqman's account of the change on the pull request, artifact by artifact.
4. Main flow, step 7: as the developer, approve and merge the pull request. Expect one change set, with the agent as its author, acting for the developer.
5. Alternative flow at step 2: request a requirement that an obligation of another artifact names. Expect the obligation's note with it.
6. Alternative flow at step 4: alter an accepted artifact in the pull request. Expect its check failed until the developer approves it.

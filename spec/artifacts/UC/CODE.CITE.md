---
version: 1
status: draft
title: Cite artifacts in code
relationships:
  refine:
  - HLR-CODE.TRACE-01
  - HLR-CODE.CITATIONS-01
coverage:
  verify:
  - TC
---

A developer declares in the code the artifacts it implements or verifies, and keeps those citations current.

**Actor:** a developer, a human user, or a coding agent.

**Main flow:**

1. The developer writes a function that meets a functional requirement, with an implementation marker beside it that names the requirement.
2. The developer writes a test that verifies the requirement, and names it after the requirement.
3. Once the change is merged, reqman links the requirement to both: the function implements it, the test verifies it. Each link leads to its file and line.
4. Later, the requirement takes a new version. reqman reports the marker and the test's name as citations of a superseded version, each with its location and the current version.
5. The developer checks the code against the new version, and updates both citations.

**Alternative flows:**

- At step 1, the developer mistypes the identifier. reqman reports the citation as naming no artifact.
- At step 4, the requirement is deprecated instead. reqman reports the citations of it.

**Outcome:** each citation in the code names the current version of an artifact, and each artifact lists the code that implements or verifies it.

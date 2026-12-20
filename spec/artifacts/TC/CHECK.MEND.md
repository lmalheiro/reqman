---
version: 1
status: draft
title: Mending a breach
relationships:
  verify:
  - UC-CHECK.MEND-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; client, for the places displayed.

**Setup:** the sample project, with a relationship whose kind does not join the roles of its two ends, a cycle of derivation through three artifacts, and a citation in the code of a version that a later one supersedes.

**Steps:**

1. Main flow, step 1: request the list of breaches. Expect them grouped by rule, with the number of each and what the rule asks for.
2. Main flow, steps 2 and 3: select the breach of the roles. Expect the artifact displayed, with the breach in view, and a message that names both ends, their roles, and the roles that the rule allows. Select the other end, and expect it displayed.
3. Main flow, steps 4 and 5: choose to mend the breach. Expect the form with the relationship at fault in view. Give it a kind that joins the two roles. Expect one breach settled, and none brought in.
4. Main flow, step 6: save the edit. Expect the breach gone from the list.
5. First alternative flow: select the cycle. Expect its three artifacts named, each leading to its artifact.
6. Second alternative flow: select the citation. Expect its file and line, and, on the machine that holds the files, the file opened there.
7. Third alternative flow: allow the two roles for the kind in the project's rules. Expect every breach of that sort gone.

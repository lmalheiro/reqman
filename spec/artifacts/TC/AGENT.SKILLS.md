---
version: 1
status: draft
title: Sharing skills in a repository
relationships:
  verify:
  - UC-AGENT.SKILLS-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; two clones of the sample project's repository, one with Claude Code and one with another agent of [REQ-AGENT.SKILLAGENTS-01](../REQ/AGENT.SKILLAGENTS.md).

**Steps:**

1. Main flow, steps 1 and 2: in the first clone, install the skills for both agents. Expect the list of the files, in the two directories, and nothing committed. Commit and push them.
2. Main flow, step 3: pull them into the second clone, and ask its agent for the functional requirements of a high-level requirement, without a word of the skills. Expect the agent to load the skill that writes, to take the project's rules from reqman, and to leave no blocking breach.
3. Main flow, step 4: ask the agent of the first clone to check them. Expect the skill that checks loaded, and its findings named after the project's rules.
4. Main flow, steps 5 and 6: run a later release of reqman. Expect both releases named, by the command and in the client. Update. Expect the changed files listed, and the skills of the later release.
5. First alternative flow: install in a clone that holds a file `CLAUDE.md` alone, without naming an agent. Expect the directory of Claude Code. Take the file away, and install again, in a fresh clone. Expect both directories.
6. Second alternative flow: name another directory. Expect the skills there.
7. Third alternative flow: have an agent write a requirement on a machine without reqman. Expect the statement in a pattern of the skill's own rules, and the agent to say that reqman has not checked it.
8. Fourth alternative flow: change a line of a skill, and update. Expect the line kept, and named if the release has changed it, too.
9. Fifth alternative flow: update with the earlier release. Expect the skills unchanged, and the later release named.

---
version: 1
status: draft
title: Trace an artifact's history
relationships:
  refine:
  - HLR-MODEL.HISTORY-01
coverage:
  verify:
  - TC
---

A user finds out how an artifact came to say what it says.

**Actor:** a user, human or agent, such as a reviewer or an assessor.

**Main flow:**

1. The user opens an artifact and requests its history.
2. reqman lists the artifact's versions, the latest first, each with the change set that produced it, the change set's author and, for an agent, the human user it acted for, and the time it was accepted.
3. The user selects two versions, and reqman shows the differences between them.
4. The user opens the change set behind one version, to read its description and the other artifacts it altered.
5. The user reads the artifact as it was in an earlier version.

**Alternative flows:**

- At step 1, the user requests the history of a narrative section instead; reqman lists its earlier states in the same way.

**Outcome:** the user knows how the artifact changed, in which change sets, by whom and when.

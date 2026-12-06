---
version: 1
status: draft
title: Word differences of the source
relationships:
  satisfy:
  - FRE-MODEL.DIFF-01
  - FRE-CHECK.COPYDIFF-01
  - FRE-COLLAB.DIGESTPARTS-01
  trace:
  - ADR-INTEROP.FORMAT-01
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman compares two versions of an artifact on their text in the format of [ADR-INTEROP.FORMAT-01](INTEROP.FORMAT.md): the title and the body by words, after matching their unchanged lines with the patience algorithm, and the front matter field by field. It shows the differences either within the rendered text, removed passages struck through and added ones underlined, each also marked by a sign that reads without colour, or side by side in the source text, as the user chooses ([FRE-MODEL.DIFF-01](../FRE/MODEL.DIFF.md)).

- The same comparison gives the differences between a copy and its master ([FRE-CHECK.COPYDIFF-01](../FRE/CHECK.COPYDIFF.md)).
- In a change set's review, the changes of an artifact's status, relationships and coverage obligations, which the front matter holds, are shown apart from the differences of its title and body ([FRE-COLLAB.DIGESTPARTS-01](../FRE/COLLAB.DIGESTPARTS.md)).

**Context:** the history of an artifact must be readable ([HLR-MODEL.HISTORY-01](../HLR/MODEL.HISTORY.md)), and reviewers read prose, in which one changed word can change an obligation.

**Alternatives:**

- Differences by line, as Git shows them: familiar, but a paragraph whose lines are wrapped again shows as wholly changed.
- Differences of the rendered text: closer to what the reader sees, but a change to the markup alone, such as a link's target, would not show.

**Consequences:** the comparison is a function of the core library ([ADR-MODEL.CORE-02](MODEL.CORE.md)), so clients, documents and agents show the same differences. The edits that reqman generates, such as reference updates, are labelled apart from the author's ([ADR-IMPACT.PROPAGATE-01](IMPACT.PROPAGATE.md)).

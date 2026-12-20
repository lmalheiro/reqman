---
version: 1
status: draft
title: Fill a gap from the graph
relationships:
  refine:
  - HLR-EDIT.STRUCTURED-01
  - HLR-CHECK.COVERAGE-01
coverage:
  verify:
  - TC
---

An author finds on the graph what a specification lacks, and adds it from there.

**Actor:** an author, a human user.

**Main flow:**

1. The author restricts the graph to the artifacts with an unmet obligation, and selects one. reqman displays it, with the obligation that nothing meets.
2. The author starts from that obligation the artifact that is to meet it. reqman opens a new artifact, and proposes what the project's artifacts of that type usually have: its relationship to the first artifact, its SUBID, its own obligations and its place in the document.
3. The author writes the title and the body, changes what the proposal got wrong, and saves the artifact. The obligation is met, and the graph shows the new artifact beside the first.
4. On the graph, the author sees that an older artifact belongs with the new one. They draw a line from one to the other. reqman opens for editing the one that is to hold the relationship, and proposes the kind that artifacts of these two types usually have.
5. The author keeps the kind. reqman tells what saving does: the artifact keeps its version, since its text stays. The author saves it.

**Alternative flows:**

- At step 4, the other artifact is not on the graph, or the author has no pointer with which to draw a line. The author chooses to relate the first artifact to another, and picks that one from any list, or from a search.

**Outcome:** the obligation is met and the two artifacts are related, and the author typed neither an identifier in full nor markup.

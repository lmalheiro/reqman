---
version: 1
status: draft
title: Filling a gap from the graph
relationships:
  verify:
  - UC-EDIT.RELATE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; client, for the line drawn on the graph.

**Setup:** the sample project, with an artifact whose obligation nothing meets, and an older artifact of another type beside it.

**Steps:**

1. Main flow, step 1: request the graph of the artifacts with an unmet obligation. Expect the artifact there, and its obligation shown as unmet.
2. Main flow, step 2: start an artifact from the obligation. Expect the proposal to hold the type and the relationship that the obligation asks for, the SUBID of the first artifact, the obligations that most artifacts of that type declare, and a place after the last artifact of that type and domain. Expect no file changed.
3. Main flow, step 3: give the artifact a title and a body, and save it. Expect the obligation met, and both artifacts on the graph.
4. Main flow, steps 4 and 5: draw a line between the new artifact and the older one. Expect the artifact of the type that usually holds such a relationship open for editing, with the kind that is usual between the two types. Save it. Expect its version unchanged, and the relationship held.
5. Alternative flow at step 4: choose to relate an artifact to another, and pick that one in the outline, and then in the matches of a search. Expect each taken as the target.

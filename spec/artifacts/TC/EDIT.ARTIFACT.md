---
version: 2
status: draft
title: Writing an artifact
relationships:
  verify:
  - UC-EDIT.ARTIFACT-03
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the sample project, which depends on a release of another project, and declares no parameter yet.

**Steps:**

1. Main flow, steps 1 to 3: open a change set and add an artifact, choosing its type and writing its SUBID and title. Expect its identifier formed with the type's prefix and version 01, and its status draft.
2. Main flow, step 4: write a body that holds formatted text, a list, a table, a formula, a diagram and a reference to another artifact by its identifier. Expect each read back as written, and the reference to the artifact's current version.
3. Main flow, step 5: add two relationships, naming their targets, and an obligation. Expect each held by the artifact.
4. Main flow, step 6: write a SUBID outside the grammar, then a relationship to an identifier that no artifact has. Expect each breach at its place, naming its rule; remove them, and expect none.
5. Main flow, steps 7 and 8: alter the body of an existing artifact, and submit. Expect the artifact at its next version, the references to it updated, and the change set submitted.
6. Alternative flow, offers: request the offers for a reference with part of an identifier. Expect the matching artifacts of the project and of the other project's interface. Pick one, and expect a reference to its current version.
7. Alternative flow, parameter: declare a parameter with its name and unit, then give a range of it in two artifacts. Expect one parameter, used by both, and each range held by its artifact.
8. Alternative flow at step 6: add a relationship that closes a cycle of derivation through two other artifacts. Expect the breach, naming the artifacts of the cycle.

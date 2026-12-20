---
version: 3
status: draft
title: Write an artifact
relationships:
  refine:
  - HLR-EDIT.STRUCTURED-01
  - HLR-EDIT.VALIDATE-01
  - HLR-EDIT.REFERENCE-01
  - HLR-MODEL.PARAMETER-01
coverage:
  verify:
  - TC
---

An author adds an artifact to a specification, and alters another, in a client, without writing markup outside the bodies.

**Actor:** an author, a human user.

**Main flow:**

1. The author opens a change set in the project.
2. The author adds an artifact to a narrative section: they choose its type among the project's types, and write its SUBID and title. reqman forms the identifier, with the type's prefix and the first version.
3. The author chooses the artifact's status, draft by default, and a stereotype if the type's does not fit.
4. The author writes the body: formatted text, a list, a table, a formula or a diagram, and a reference to another artifact, by its identifier. reqman keeps the reference to the artifact's current version.
5. The author adds relationships from the artifact, choosing their kind and naming their target, and declares the coverage the artifact requires.
6. Throughout, reqman shows each breach of the model rules where it lies, such as an identifier outside the grammar or a relationship to an artifact that does not exist, and names the rule. The author removes each breach.
7. The author alters the body of an existing artifact. reqman gives the artifact its next version within the change set, and updates the references to it.
8. The author submits the change set ([UC-COLLAB.SUBMIT-01](COLLAB.SUBMIT.md)).

**Alternative flows:**

- At step 4 or 5, the author starts a reference or a target by typing part of an artifact's identifier or title. reqman offers the matching artifacts of the project, and of the public interfaces of the releases it depends on. The author picks one, and reqman inserts a reference to its current version.
- At step 5, the artifact limits a quantity, such as a time. The author states that quantity as a parameter: they choose the parameter among the project's, or declare it once for the project, with its name and unit, if the project has none yet; and they give the range that the artifact allows, in the parameter's unit.
- At step 6, an edit brings in a breach through another artifact, such as a cycle of relationships. reqman shows it too, naming the artifacts involved.

**Outcome:** the change set holds the new artifact and the altered one, free of breaches of the model rules, and the author wrote markup in their bodies only.

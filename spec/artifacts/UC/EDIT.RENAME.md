---
version: 1
status: draft
title: Rename an artifact
relationships:
  refine:
  - HLR-EDIT.RENAME-01
coverage:
  verify:
  - TC
---

An author gives an artifact a name that fits what it says, and nothing that relies on it has to be reviewed for that.

**Actor:** an author, a human user.

**Main flow:**

1. The author reads an accepted requirement whose SUBID no longer fits: its domain goes by another name now, and its name says less than its title.
2. In the artifact's form, the author writes another SUBID. reqman shows the identifier that the artifact will take, at the version that it has, and how many references, in how many files, will follow it.
3. The author saves the artifact. It takes its new identifier, and every reference to it in the specification follows.
4. The author looks at the artifacts that rely on it. None of them shows a mark, and the renamed one shows that it was edited, not altered.
5. Later, a reviewer follows a link that names the earlier identifier, sent before the rename. It leads to the artifact, under its new identifier.

**Alternative flows:**

- At step 2, the author gives the artifact another type, such as that of a base requirement in the place of a functional one. reqman checks its relationships against the roles that the new type joins.
- At step 2, another artifact has the key that the author writes, or had it before a rename of its own. reqman refuses the key, and names that artifact.
- At step 3, the author has also changed the title. The artifact takes its next version, once, as for any alteration.
- After step 3, the author gives the artifact its earlier name back, or undoes the rename. The files are as they were before it.

**Outcome:** the artifact goes by a name that fits it, at the version that it had, and no reviewer reads anything again for a new name.

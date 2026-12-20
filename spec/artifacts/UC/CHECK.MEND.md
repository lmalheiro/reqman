---
version: 1
status: draft
title: Mend a breach
relationships:
  refine:
  - HLR-CHECK.STRUCTURE-01
  - HLR-EDIT.VALIDATE-01
coverage:
  verify:
  - TC
---

An author goes through the breaches of a specification, and removes one.

**Actor:** an author, a human user.

**Main flow:**

1. The author opens the list of the specification's breaches. reqman groups them by rule, with the number of each, and says what each rule asks for.
2. The author selects a breach of the roles that a relationship kind joins. reqman displays the artifact with the breach in view. Its message names the two artifacts, with the role of each, and the roles that the rule allows.
3. The author selects the name of the other artifact, reads it, and goes back.
4. The author chooses to mend the breach. reqman opens the artifact for editing, with the relationship at fault in view.
5. The author gives the relationship another kind. reqman checks the edit, and tells that it settles the breach and brings in none.
6. The author saves the edit, and the breach leaves the list.

**Alternative flows:**

- At step 2, the breach lies between several artifacts, such as those along a cycle. The message names them all, and each name leads to its artifact.
- At step 2, the breach lies in the source code: a citation of a version that a later one supersedes. reqman names the file and the line and, where the files are on the author's machine, opens them there in the editor for code.
- At step 3, the author finds that the project means such a relationship. A maintainer allows the roles in the project's rules ([UC-CHECK.RULES-01](CHECK.RULES.md)), and all breaches of that sort leave the list.

**Outcome:** the breach is gone, and the author knew from the list alone where it lay and which artifacts had a part in it.

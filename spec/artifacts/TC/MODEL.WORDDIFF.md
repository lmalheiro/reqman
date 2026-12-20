---
version: 1
status: draft
title: Comparing two versions
relationships:
  verify:
  - FRE-MODEL.DIFF-01
  - FDS-MODEL.WORDDIFF-02
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; API.

**Steps:**

1. Compare two versions that differ by a word of the title, a word of a paragraph, a line added to a list, and a link. Expect each passage that one version holds and the other does not shown at its place, the removed ones struck through between `[-` and `-]`, the added ones underlined between `[+` and `+]`, and the link as one word ([FRE-MODEL.DIFF-01](../FRE/MODEL.DIFF.md), [FDS-MODEL.WORDDIFF-02](../FDS/MODEL.WORDDIFF.md)).
2. Compare two versions that differ by a relationship added, an obligation removed and a status. Expect each listed field by field, the relationship and the obligation as set members ([FDS-MODEL.WORDDIFF-02](../FDS/MODEL.WORDDIFF.md)).
3. Request the source display of step 1. Expect the two source texts side by side, with the same marks ([FDS-MODEL.WORDDIFF-02](../FDS/MODEL.WORDDIFF.md)).
4. Compare each version of each artifact of this specification with itself. Expect no difference. Apply the differences between each pair of its consecutive versions to the earlier one. Expect the later one ([FDS-MODEL.WORDDIFF-02](../FDS/MODEL.WORDDIFF.md)).

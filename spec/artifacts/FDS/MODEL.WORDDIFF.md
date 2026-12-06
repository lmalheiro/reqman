---
version: 1
status: draft
title: Comparing two versions
relationships:
  satisfy:
  - ADR-MODEL.DIFF-01
  trace:
  - SDS-MODEL.CORE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The core library compares two versions of an artifact on their source text ([ADR-MODEL.DIFF-01](../ADR/MODEL.DIFF.md)).

**Steps:**

1. Front matter: compare field by field. Relationships and obligations are compared as sets, and each one added or removed is listed; the other fields are compared as values.
2. Title and body: match, by the patience algorithm, the lines that occur once in each version, keeping their order; then compare by words the lines between matched lines. A word is a run of letters and digits, a run of spaces, or any other character, and a link counts as one word.
3. Rendered display: render the body with the differences in place, a removed passage struck through and enclosed in `[-` and `-]`, an added one underlined and enclosed in `[+` and `+]`, so that the differences read without colour.
4. Source display: show the two source texts side by side, with the same marks.
5. In a change set, mark each difference as the author's or as reqman's, and show the changes of status, relationships and obligations apart from those of the title and the body ([FRE-COLLAB.DIGESTPARTS-01](../FRE/COLLAB.DIGESTPARTS.md)).

**Invariants:** the comparison of a copy with its master takes the same steps ([FRE-CHECK.COPYDIFF-01](../FRE/CHECK.COPYDIFF.md)). Comparing a version with itself yields no difference, and applying the differences to the earlier version yields the later one.

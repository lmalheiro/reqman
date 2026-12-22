---
version: 1
status: draft
title: Formulas set as mathematics
relationships:
  verify:
  - FRE-VIEW.FORMULA-01
  - FDS-VIEW.FORMULA-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library and of the import; client, for the display, in Firefox and in Chromium.

**Steps:**

1. Write in a body $1.7 \times 10^{38}$ as `$1.7 \times 10^{38}$`, and `$10^38$`. Expect the first set as the PDF sets it, and the second as a power of 3 followed by an 8, as the PDF shows it ([FRE-VIEW.FORMULA-01](../FRE/VIEW.FORMULA.md)), noted with the advice to write `10^{38}` ([FDS-VIEW.FORMULA-01](../FDS/VIEW.FORMULA.md)).
2. Write a formula of each kind that the third step of [FDS-VIEW.FORMULA-01](../FDS/VIEW.FORMULA.md) names, within a line and on lines of its own, in each of the forms that its first step names. Expect each set, with the elements of MathML that the step gives ([FDS-VIEW.FORMULA-01](../FDS/VIEW.FORMULA.md)).
3. Write a formula with a macro that nothing defines, and one with a brace that does not close. Expect each as it is written, in the font of code, with a tip that names what reqman does not know ([FDS-VIEW.FORMULA-01](../FDS/VIEW.FORMULA.md)).
4. Write formulas that hold `</math><script>`, quotation marks, and a thousand groups, one in another. Expect no element and no attribute in the HTML but those of the core library, and the last formula as written ([FDS-VIEW.FORMULA-01](../FDS/VIEW.FORMULA.md)).
5. Search for `10^38`. Expect the artifact of the first step found ([FDS-VIEW.FORMULA-01](../FDS/VIEW.FORMULA.md)).
6. Write `10^38` outside a formula, then `10\^38`. Expect the first refused, and the second noted, each with the advice to write `$10^{38}$` ([FDS-VIEW.FORMULA-01](../FDS/VIEW.FORMULA.md)).
7. Display the formulas of this specification in a client 1600 and 360 pixels wide, in light and in dark colours. Expect each in a font of mathematics and in the colour of the text, and one wider than its column scrolled within it ([FRE-VIEW.FORMULA-01](../FRE/VIEW.FORMULA.md)).

---
version: 1
status: draft
title: Setting a formula as MathML
relationships:
  satisfy:
  - ADR-VIEW.FORMULA-01
  trace:
  - FDS-VIEW.PICTURE-03
  - FDS-INTEROP.READ-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The core library sets each formula of a text as MathML Core when it renders the text as HTML, for a client and for a published document ([ADR-VIEW.FORMULA-01](../ADR/VIEW.FORMULA.md)).

**Steps:**

1. Find the formulas. The import writes each as Markdown has it: between single dollars within a line, from `$…$`, `\(…\)` and `\ ensuremath`; between double ones on lines of its own, from `\[…\]` and from the environments `equation`, `align`, `alignat`, `flalign`, `gather` and `multline`, starred or not.
2. Read the formula as TeX reads it. Spaces and comments count for nothing. A power or an index takes one character or one group, so that `10^38` is a power of 3 followed by an 8, as the PDF shows it. Digits, with a point between them, make a number; a letter is a variable; a macro takes its arguments.
3. Write each part as its element of MathML: numbers, variables, operators and text; powers and indices, which a large operator such as a sum takes above and below it in a display; fractions and binomials; roots; accents, and braces over and under; delimiters, which grow between `\ left` and `\ right`, and after `\ big` and its kin, alone; spaces; and tables for matrices, cases and aligned equations, whose rows align at their `&`. The letters of an alphabet such as that of `\ mathbb` are Unicode's mathematical letters.
4. Put the formula in its place: one within a line in the line, one on lines of its own as a block, which scrolls within its column where it is wider. The page sets mathematics in Latin Modern Math, or else in another font made for mathematics.
5. For search and for the places that hold plain text, write the formula as a line of Unicode, such as `1.7 × 10^38`.

**Text around formulas:** `\ textsuperscript` and `\ textsubscript` raise and lower their text, and an accent of text, such as `\^`, sits on the letter or the digit that follows it, as in the PDF.

**Advice:** where a body holds a `^` outside a formula, a `\^` before a digit, or a digit of superscript, the check of an edit ([FDS-EDIT.INPLACE-04](EDIT.INPLACE.md)) advises the formula of the power, such as `$10^{38}$`. Within a formula, it warns of a power or an index of two digits or more without braces, such as `10^38`, and advises the braces, `10^{38}`.

**Failures:** a formula that holds a macro or an environment that the core library does not know, or a brace that does not close, stays as it is written, in the font of code, with a tip that names what it holds.

**Invariants:**

- Nothing of a formula becomes markup: its text stands escaped in the content of elements, and no attribute takes any of it.
- A formula whose groups nest more than 40 deep stays as written, so that no text exhausts the reader.

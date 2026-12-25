---
version: 1
status: draft
title: Formulas set as MathML
relationships:
  satisfy:
  - FRE-VIEW.FORMULA-01
  trace:
  - ADR-INTEROP.FORMAT-03
  - ADR-VIEW.PUBLISH-03
coverage:
  satisfy:
  - FDS
---

**Decision:** the core library converts each formula of a text into MathML Core, the mathematics of HTML, which the browser lays out, for a client and for a published document alike.

- It reads a formula as TeX reads it: a power or an index takes one character or one group, a letter is a variable, and a macro takes its arguments. It knows the notation of LaTeX and amsmath that bodies use: symbols, operators and functions, fractions, roots, accents, delimiters, alphabets, text, matrices, cases and aligned equations.
- A formula that holds anything else, such as a macro of the project's own, stays as it is written, marked as such, and LaTeX draws it ([FDS-VIEW.PICTURE-03](../FDS/VIEW.PICTURE.md)).
- Plain text, which search and agents read, holds a formula as a line of Unicode, such as `1.7 × 10^38`.
- A client sets mathematics in a font made for it: Latin Modern Math, the design of LaTeX's own, where the machine has it.

**Context:** [FRE-VIEW.FORMULA-01](../FRE/VIEW.FORMULA.md). LaTeX draws what reqman does not render itself ([ADR-INTEROP.FORMAT-03](INTEROP.FORMAT.md)), and bodies hold formulas often: bounds, sizes such as $1.7 \times 10^{38}$, the steps of an algorithm. The browsers of [REQ-ARCH.BROWSERS-01](../REQ/ARCH.BROWSERS.md) all set MathML Core, Chrome and Edge since 2023.

**Alternatives:**

- A picture of each formula, which LaTeX draws ([FDS-VIEW.PICTURE-03](../FDS/VIEW.PICTURE.md)): the glyphs of the PDF, but a run of LaTeX for each formula, a picture that keeps its colour and its size whatever the page's, no text to select or to find, and nothing on a machine without LaTeX, or where LaTeX cannot be confined.
- KaTeX or MathJax, which know more of TeX's notation: they are JavaScript, which would run in the page, against its content security policy and in a published document that holds no script, or in an engine of JavaScript beside the service; and they bring fonts of their own.
- Unicode alone, such as the digits of superscript: nothing to convert, but no fractions, roots or matrices, and superscripts for few letters.

**Consequences:** a formula looks as the browser sets it, close to the PDF but not the same: its spacing, and the height of a delimiter, can differ. reqman reads TeX's notation a second time, beside LaTeX, so its tests hold what it sets to the PDF ([TC-VIEW.FORMULA-01](../TC/VIEW.FORMULA.md)). A formula with a macro of the project's own shows as it is written until LaTeX draws it.

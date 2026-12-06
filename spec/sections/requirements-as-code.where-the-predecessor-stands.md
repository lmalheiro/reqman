---
title: Where the Predecessor Stands
---

The predecessor toolchain ([Predecessor Toolchain](system-context.predecessor-toolchain.md)) is requirements as code in LaTeX. Each artifact is a `requirement` environment in a file of the repository. Its relationships and coverage obligations are macros inside it, and implementation markers in Rust comments tie code to artifacts. Each build checks coverage, draws the diagrams, and exports a JSON file that agents query. Its model goes further than most of the tools above, with the relationship kinds of SysML requirement diagrams, coverage obligations and versioned identifiers together.

Its tools, though, were made for people writing at a person's pace. With coding agents writing much of the specification text and source code, five limits show:

- Feedback comes only when the whole document is built.
- Review reads line differences of LaTeX source, macros included, rather than changes to artifacts.
- No check in continuous integration fails a change that breaks a rule: coverage gaps are reported, never enforced.
- Nothing checks the identifiers that code cites. The scan of implementation markers warns of a duplicate marker, but not of a marker that names a missing or superseded artifact; comments and test names are not read at all.
- Agents read the specification through an export that is only as current as the last build.

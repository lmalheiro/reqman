---
version: 2
status: draft
title: Import a LaTeX specification
relationships:
  refine:
  - HLR-INTEROP.IMPORT-01
coverage:
  verify:
  - TC
---

A project's maintainer imports a specification written with `reqman.sty`.

**Actor:** a maintainer, a human user.

**Preconditions:** the specification builds with the predecessor toolchain, and its tracing report is at hand.

**Main flow:**

1. The maintainer requests the import of the specification.
2. reqman imports its artifact types, its narrative sections, and its artifacts with their identifiers, types, stereotypes, statuses, titles, relationships, obligations and bodies; and the links of its file of external links and of the markers in its source code.
3. reqman reports each construct of a body or a section that its text format cannot express, with the artifact or section, the construct's place and what was kept in its stead, and keeps the original text with it.
4. The maintainer requests reqman's checks, and compares them with the predecessor's tracing report: the same unmet obligations, unaccounted artifacts and orphans.
5. The maintainer rewrites the lost constructs in reqman's text format, in a change set.

**Outcome:** the specification lives in reqman, and nothing was lost unknowingly.

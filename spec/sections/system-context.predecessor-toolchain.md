---
title: Predecessor Toolchain
---

reqman replaces a toolchain that already supports the method this document follows, and is the toolchain this document is built with:

- `reqman.sty`, a LaTeX package: the `requirement` environment, the relationship and coverage macros, and the identifier grammar. This part of it reqman keeps, as the format in which its specifications are written ([ADR-INTEROP.FORMAT-02](../artifacts/ADR/INTEROP.FORMAT.md)).
- `reqman-report.py`, a post-processor run by each build: the traceability report, the coverage tables, the requirement diagrams and domain overview, the implementation markers read from source code, and a JSON export of the whole specification.
- `reqman-html.py`, which renders a reading copy of the specification in HTML.
- Three agent skills: `req-writing` (writing artifacts with EARS and INCOSE rules), `req-checking` (auditing them), and `reqman-context` (querying an artifact's neighbourhood, and the artifacts a change reaches, from the JSON export).

Its limits are those of a document build: errors surface only when the document is built, there is no history beyond the version-control repository's, one person edits one copy at a time, diagrams are static, and there is no service for clients or agents to share. The bootstrap release must take over this specification from it without loss ([HLR-INTEROP.IMPORT-01](../artifacts/HLR/INTEROP.IMPORT.md)).

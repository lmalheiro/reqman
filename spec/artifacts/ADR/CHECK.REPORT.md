---
version: 1
status: draft
title: Breaches as located diagnostics
relationships:
  satisfy:
  - FRE-CHECK.UNMET-01
  - FRE-CHECK.PLAN-01
  - FRE-CHECK.ACCOUNT-01
  - FRE-CHECK.CYCLE-01
  - FRE-CHECK.COPYDIFF-01
  - FRE-CHECK.ORPHAN-01
  - FRE-CHECK.WORDS-01
  - FRE-CHECK.OPEN-01
  - FRE-CHECK.INVOLVED-01
  trace:
  - ADR-CHECK.RULES-01
coverage:
  satisfy:
  - SDS
---

**Decision:** every check yields diagnostics. Each names the rule, whether the project makes it blocking, and where the breach lies: an artifact, with its version and the span of its file, or a file and line of the source code. It quotes the words concerned ([FRE-CHECK.WORDS-01](../FRE/CHECK.WORDS.md)). It gives the related places, such as the artifacts and relationships along a cycle, in their order ([FRE-CHECK.CYCLE-01](../FRE/CHECK.CYCLE.md)), or a copy's master with the differences between the two ([FRE-CHECK.COPYDIFF-01](../FRE/CHECK.COPYDIFF.md)). And it proposes a fix where the rule has one. The report of a specification's checks gathers the diagnostics in sections:

- the unmet coverage obligations of artifacts that are not deprecated, each with the artifact that declares it, its relationship kind, and the artifact type or identifier that it requires ([FRE-CHECK.UNMET-01](../FRE/CHECK.UNMET.md)), then the plan: each artifact that an obligation names and the specification does not hold, with every obligation that names it and the note of each ([FRE-CHECK.PLAN-01](../FRE/CHECK.PLAN.md));
- the unaccounted artifacts, each with its type, or its prefix if the project declares no type for it, and its narrative section ([FRE-CHECK.ACCOUNT-01](../FRE/CHECK.ACCOUNT.md));
- the orphans: artifacts that are the source and the target of no relationship, and that declare neither an obligation nor a terminal marker ([FRE-CHECK.ORPHAN-01](../FRE/CHECK.ORPHAN.md));
- the open items: suspect artifacts, open findings, unconfirmed candidate conflicts and open conflicts ([FRE-CHECK.OPEN-01](../FRE/CHECK.OPEN.md));
- the breaches of the other rules.

The report is JSON, with a published schema. The clients, the documents, the command-line program and the agents render it, and continuous integration also writes it in the Static Analysis Results Interchange Format (SARIF), which code hosts show beside the lines concerned.

**Context:** the checks of [HLR-CHECK.COVERAGE-01](../HLR/CHECK.COVERAGE.md), [HLR-CHECK.UNACCOUNTED-01](../HLR/CHECK.UNACCOUNTED.md), [HLR-CHECK.STRUCTURE-01](../HLR/CHECK.STRUCTURE.md) and [HLR-CHECK.QUALITY-01](../HLR/CHECK.QUALITY.md) reach people, agents and continuous integration. The predecessor writes its tracing report as LaTeX for the PDF.

**Alternatives:**

- A text report for each reader, as the predecessor's: easy to read, hard for programs and agents to use, and written again for each reader.
- SARIF as the only format: made for code, it places breaches in files and lines, not in artifacts and their versions.

**Consequences:** every diagnostic carries its place, so the editor shows a breach where it lies ([ADR-EDIT.EDITOR-02](EDIT.EDITOR.md)), and continuous integration compares the breaches of two revisions ([ADR-CHECK.CI-02](CHECK.CI.md)).

---
version: 1
status: draft
title: Diagnostics and the report
relationships:
  satisfy:
  - ADR-CHECK.REPORT-01
  trace:
  - SDS-CHECK.REGISTRY-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Every check yields diagnostics, which a report gathers in sections ([ADR-CHECK.REPORT-01](../ADR/CHECK.REPORT.md)).

**Elements:**

- A diagnostic: its rule; whether the project makes it blocking; its place, either an artifact's key and version with a span of its file by lines and columns, or a file and line of the source code; the words concerned; its related places in their order, each with its role, such as a step of a cycle, or the master of a copy with the differences between the two; and, where the rule has one, a fix, as edits that the editor or `reqman fix` applies.
- A fingerprint: a digest of the rule, the artifact's key or the file's path, and the words concerned, without line numbers ([FRE-CHECK.BASELINE-01](../FRE/CHECK.BASELINE.md)).
- A report: the state it checks, then the sections of [ADR-CHECK.REPORT-01](../ADR/CHECK.REPORT.md) in their order: the unmet obligations with the plan, the unaccounted artifacts, the orphans, the open items, and the other breaches, grouped by rule.

**Invariants:** the report is JSON, valid against a JSON Schema that each release publishes. Its rendering in SARIF, version 2.1.0, gives each rule as a rule of the tool, and each diagnostic as a result whose location is the file and the span, whose logical location is the artifact's identifier, and whose fingerprint is the diagnostic's.

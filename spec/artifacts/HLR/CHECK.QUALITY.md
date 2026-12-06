---
version: 1
status: draft
title: Mechanical writing checks
coverage:
  refine:
  - UC-CHECK.AUDIT-01: Show the user reading the breaches of the writing rules that reqman finds mechanically, before the review that needs judgement.
  deriveReqt:
  - FRE-CHECK.MECHANICAL-01: List the default writing rules that reqman checks mechanically, for instance how many times shall appears in a statement, vague terms and escape clauses from lists, the EARS pattern of a statement, and the length of a title.
  - FRE-CHECK.WORDS-01: Quote with each breach the words that breach the rule, as the req-checking skill asks of every finding.
---

WHEN a user requests the checks of a project's specification, reqman shall report each breach of the project's writing rules that can be checked mechanically, naming the rule breached.

The default writing rules are those of the `req-checking` skill: the EARS patterns and the INCOSE rules for well-formed requirements. A breach that only judgement can find is recorded as a finding instead ([HLR-CHECK.FINDINGS-01](CHECK.FINDINGS.md)).

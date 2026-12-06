---
version: 1
status: draft
title: Breaching words quoted
relationships:
  deriveReqt:
  - HLR-CHECK.QUALITY-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman reports a breach of a writing rule, reqman shall quote the words of the statement or of the title that breach the rule.

*Rationale:* the `req-checking` skill asks the same of every finding. A breach reported by the rule's name alone leaves the author to find the words.

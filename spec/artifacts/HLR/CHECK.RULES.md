---
version: 1
status: draft
title: Project-adopted rules
coverage:
  refine:
  - UC-CHECK.RULES-01: Show a project's maintainer adopting the rules of a new project from the defaults, and later making a rule blocking.
  deriveReqt:
  - FRE-CHECK.ADOPT-01: Specify how a user turns each default rule on or off for a project, and marks each rule that is on as blocking or not.
  - FRE-CHECK.SETTINGS-01: "Specify the settings of the default rules that a project may change: the lists of vague terms and escape clauses, the longest title, and the roles each relationship kind allows at its ends."
  - FRE-CHECK.RULECHANGE-01: Settle that the rules a project adopts change only through change sets, reviewed and kept in the history as artifacts are.
---

reqman shall let a user adopt, for each project, the relationship rules and the writing rules against which reqman checks the project's specification, each marked as blocking a change or not, starting from the default rules.

*Rationale:* projects need different discipline; the rules of this document are one choice among many. A breach of a blocking rule fails the change's check in continuous integration ([HLR-CHECK.CI-01](CHECK.CI.md)).

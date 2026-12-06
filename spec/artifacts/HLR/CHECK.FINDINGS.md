---
version: 1
status: draft
title: Findings that need judgement
coverage:
  refine:
  - UC-CHECK.AUDIT-01: Show a reviewer, human or agent, attaching findings that need judgement to artifacts, and an author resolving them.
  deriveReqt:
  - FRE-CHECK.FINDING-01: "Specify what a finding records: the artifact and its version, the rule, the words concerned, an optional proposed fix, its author and the time."
  - FRE-CHECK.RESOLVE-01: "Specify what a resolution records: the change set that removes the breach, or the reason the statement stands, with who resolved it and when."
  - FRE-CHECK.OUTDATED-01: "Settle what becomes of an open finding when its artifact takes a new version: it stays open, shown as made on the earlier version."
  - FRE-CHECK.OPEN-01: List the open findings among the open items that the checks report.
---

reqman shall keep each finding that a user attaches to an artifact, naming the writing rule the artifact's statement breaches, open until a user resolves it.

*Rationale:* many writing rules need judgement, which no mechanical check supplies. Agents can supply it at volume, through [HLR-AGENT.ACCESS-01](AGENT.ACCESS.md), and human reviewers too; their findings stay with the artifact until someone acts on them.

---
version: 1
status: draft
title: Checks in continuous integration
coverage:
  refine:
  - UC-CHECK.CI-01: "Show a pull request that changes a specification, its code or both going through continuous integration: the check, its report, the failure on a blocking breach, and the fix."
  deriveReqt:
  - FRE-CHECK.BASELINE-01: "Settle what a change brings in: the breaches present after the change and absent before it, so that breaches already in the specification do not fail an unrelated change."
  - FRE-CHECK.CIREPORT-01: "Specify the report that the check leaves in continuous integration: every breach the change brings in, blocking or not, with the artifact or the source location of each."
  - FRE-CHECK.LOCAL-01: Let a developer or an agent run on a workstation the check that continuous integration runs, with the same result for the same change.
---

IF a change to a project's repository brings into the specification, or into its traceability to source code, a breach of a rule that the project marks as blocking, THEN reqman shall fail the change's check in the project's continuous integration.

*Rationale:* in requirements as code, continuous integration is where traceability is enforced: a pull request that breaks it does not merge ([the requirements-as-code appendix](../../sections/requirements-as-code.md)). Which rules block is the project's choice ([HLR-CHECK.RULES-01](CHECK.RULES.md)).

---
version: 1
status: draft
title: Formal checks in CI
coverage:
  refine:
  - UC-CHECK.CI-01: Show a change that breaks a model check or a proof failing in continuous integration, with the requirements that lost their formal verification.
  deriveReqt:
  - FRE-FORMAL.AFFECTED-01: "Settle which checks a change runs: those of every model and proof whose formal text, or whose code under proof, the change alters."
  - FRE-FORMAL.TIMEOUT-01: "Settle what becomes of a check that does not end: past the time the project sets, it fails as a time-out."
  - FRE-FORMAL.FAILURE-01: "Specify the report of a failed check: the property or theorem that failed, the artifacts it formalises, and the output of the checking tool."
---

IF a change to a project's repository makes a formal model or a proof of the project's specification fail its check, THEN reqman shall fail the change's check in the project's continuous integration, naming the artifacts that the model or the proof formalises.

*Rationale:* the stakeholder's answer. A change to the code, to a model or to a proof can break a proof or a model check. The failure names the requirements that lost their formal verification, and the change fails as one that breaks a blocking rule does ([HLR-CHECK.CI-01](CHECK.CI.md)).

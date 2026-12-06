---
version: 1
status: draft
title: Human consent to agent reviews
coverage:
  refine:
  - UC-IMPACT.REVIEW-02: Show an agent reviewing suspect dependents at volume, and a human user approving its verdicts on accepted artifacts.
  deriveReqt:
  - FRE-AGENT.REVIEWQUEUE-01: List the reviews by agents that wait for a human user, each with the suspect artifact, the alteration that made it suspect, and the agent's verdict.
  - FRE-AGENT.REVIEWBATCH-01: Let a human user approve or reject several waiting reviews at once, at the volume at which agents produce them.
---

WHEN an agent records the review of a suspect artifact whose status is accepted or implemented, reqman shall keep the artifact suspect until a human user approves the review.

*Rationale:* agents can review suspect artifacts at the volume a change produces, which is what makes propagation workable ([HLR-IMPACT.SUSPECT-01](IMPACT.SUSPECT.md)). Where the project has agreed on an artifact, an agent's verdict on it still waits for a human, as the agent's change sets do ([HLR-AGENT.APPROVAL-01](AGENT.APPROVAL.md)).

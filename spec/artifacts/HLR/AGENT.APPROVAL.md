---
version: 1
status: draft
title: Human approval of agent changes
coverage:
  refine:
  - UC-AGENT.DRAFT-01: Show a specification agent's change set to accepted artifacts waiting for a human user's approval, and receiving it.
  deriveReqt:
  - FRE-AGENT.APPROVER-01: "Settle who may approve: a human user whose role in the project allows approving change sets, the human user on whose behalf the agent acted included."
  - FRE-AGENT.APPROVALFOCUS-01: Show the approver which artifacts of the change set need the approval, and why.
  - FRE-AGENT.APPROVALREPO-01: "Settle how approval works when the change comes through the repository, as in the bootstrap release: the pull request that carries it fails its check until a human user approves the pull request."
---

WHEN an agent submits a change set that alters an artifact whose status is accepted or implemented, or that sets an artifact's status to accepted, reqman shall keep the change set unaccepted until a human user approves it.

*Rationale:* agents may draft and revise freely, but what the project has agreed on changes only with a human's consent, and only a human agrees to it in the first place.

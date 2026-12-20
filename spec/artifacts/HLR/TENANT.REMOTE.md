---
version: 1
status: draft
title: Remote access to a workstation
coverage:
  refine:
  - UC-TENANT.REMOTE-01: Show a developer working from a phone on the specification that is open on their workstation, and letting a colleague read it.
  deriveReqt:
  - FRE-TENANT.NAMED-01: "Settle who is let in: the people whom the workstation's user has named, and what a request from anybody else is answered."
  - REQ-TENANT.REACH-01: Bound what the people let in reach of the workstation.
  satisfy:
  - ADR
---

reqman shall let the human user who runs the service on a workstation give people access, from other machines, to a specification that is open there, each in a role.

*Rationale:* a user may want to read or edit a specification from a phone, or show it to a colleague, before there is a service that a team shares. What answers on the internet is then a workstation, which holds much besides the specification. So the user decides who is let in, and those who are reach the specification alone.

---
version: 1
status: draft
title: Exchange with other tools
coverage:
  refine:
  - UC-INTEROP.EXCHANGE-01: Show a project exchanging its specification with a partner who keeps requirements in another tool, out and back again.
  deriveReqt:
  - FRE-INTEROP.TOOLS-01: Name the requirement-management tools that reqman exchanges with, which the stakeholder is to choose.
  - FRE-INTEROP.ROUNDTRIP-01: "Settle what a round trip keeps: an artifact that comes back from another tool is matched to the artifact it left as."
  - FRE-INTEROP.EXCHLOSS-01: Report what of each artifact an exchange could not carry, in either direction.
  satisfy:
  - ADR-INTEROP.EXCHANGE-02: Choose the standards through which reqman exchanges specifications with other tools (ReqIF, OSLC, or another), what each exchange keeps and loses of reqman's model, and how reqman's versioned identifiers map to the lasting identities those standards expect (see the ReqIF and OSLC appendices).
---

reqman shall exchange a project's specification with other requirement-management tools, in both directions, keeping each artifact's identifier, type, status, title and relationships, and the text of its body.

*Rationale:* a project's partners and customers may hold their requirements in tools of their own. A body's formatting may arrive in a lesser form where a standard cannot express it, as formulas and diagrams show in [the ReqIF appendix](../../sections/requirements-interchange-format-reqif.md). The standards to exchange through are for a decision to choose; the ReqIF appendix and [the OSLC appendix](../../sections/open-services-for-lifecycle-collaboration-oslc.md) describe the two the stakeholder named. The tools reqman exchanges with are left to a derived requirement.

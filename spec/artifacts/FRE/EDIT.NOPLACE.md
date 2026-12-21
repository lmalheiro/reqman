---
version: 1
status: draft
title: No place guessed
relationships:
  deriveReqt:
  - HLR-EDIT.PLACE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a human user saves a new artifact whose place they have not chosen and reqman has not proposed, THEN reqman shall refuse to write the artifact, and ask which section it goes to.

reqman proposes a place where the specification suggests one ([FRE-EDIT.STARTED-02](EDIT.STARTED.md), [FRE-EDIT.INSECTION-01](EDIT.INSECTION.md)). The first artifact of a type, added from no section, has none.

*Rationale:* an artifact that lands where nobody chose turns up in a chapter where nobody looks for it, as the stakeholder's first base requirement did, in the last chapter of the document. A question costs less.

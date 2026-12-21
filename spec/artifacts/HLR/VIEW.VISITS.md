---
version: 1
status: draft
title: Back and forth through visits
coverage:
  refine:
  - UC-VIEW.RETURN-01: Show a reader going back through the artifacts and sections that they read, and forward again.
  deriveReqt:
  - FRE-VIEW.BACK-01: "Settle where going back leads: to the artifact or section displayed before the one displayed now, and how far back."
  - FRE-VIEW.FORWARD-01: Settle where going forward leads after going back, and when that way ends.
---

reqman shall let a human user go back and forth, in a client, through the artifacts and narrative sections that the client has displayed, in the order in which it displayed them.

*Rationale:* the stakeholder asks to visit again the requirements and the sections that they read before, back and forth. A reader who follows the names that they meet ([HLR-VIEW.NAVIGATE-01](VIEW.NAVIGATE.md)) soon stands several steps away from where they started, and returns the same way.

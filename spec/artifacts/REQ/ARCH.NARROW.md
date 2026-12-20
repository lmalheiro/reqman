---
version: 1
status: draft
title: A window of 320 pixels
relationships:
  deriveReqt:
  - HLR-ARCH.PHONE-01
  - ADR-VIEW.WORKSPACE-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The web client shall offer every operation that it has in a window 320 CSS pixels wide, without the user scrolling the page sideways.

*Rationale:* 320 CSS pixels is the width down to which the Web Content Accessibility Guidelines, version 2.2, ask content to reflow (success criterion 1.4.10). Phones in use are as wide or wider, and so is a window of 1280 pixels on a workstation whose user zooms its page to 400 per cent. Graphs, diagrams and tables need two directions, and scroll or pan in their own frames. The figure is an assumed answer ([Open Questions](../../sections/introduction.open-questions.md)).

---
version: 2
status: draft
title: Import losses reported
coverage:
  deriveReqt:
  - FRE-INTEROP.LOSSLOCATE-02: "Specify each entry: the artifact, the place of the construct in its body, and what reqman kept in its stead."
  - FRE-INTEROP.LOSSORIGINAL-02: Keep the original text of each construct that could not be expressed, with its artifact, so that nothing is lost for good.
---

IF an artifact's body or a narrative section that reqman imports holds a construct that reqman's text format cannot express, THEN reqman shall report the construct with its artifact or section.

*Rationale:* a body or a section may hold any LaTeX, TikZ figures and `pgf-umlsd` sequence diagrams included, as this document's preamble shows. What cannot be kept must at least be known; the predecessor's log of unknown macros is the start of such a report.

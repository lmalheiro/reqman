---
version: 1
status: draft
title: Same content in PDF and HTML
relationships:
  deriveReqt:
  - HLR-VIEW.DOCUMENT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall give the PDF and the HTML of a published document the same content, figures and tables included.

*Rationale:* the predecessor's HTML copy leaves out figures and some tables ([Predecessor Toolchain](../../sections/system-context.predecessor-toolchain.md)). A reader of either format should read the same specification.

---
version: 2
status: draft
title: Identifier grammar
relationships:
  deriveReqt:
  - HLR-MODEL.IDENTIFIER-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall accept as an artifact's identifier only three parts joined by hyphens: the prefix of the artifact's type, of one or more of the capital letters A to Z; a SUBID of one or more names joined by dots, each name of one or more of the capital letters A to Z and the digits 0 to 9; and a version, a positive whole number written with two digits, as 01 to 99, or with more digits and no leading zero, as 100.

The first name of the SUBID is the artifact's domain: [HLR-MODEL.VERSION-01](../HLR/MODEL.VERSION.md) belongs to the MODEL domain.

*Rationale:* this is the form of the predecessor's identifiers, whose two hyphens `reqman.sty` enforces; the identifiers of an imported specification stay valid ([HLR-INTEROP.IMPORT-01](../HLR/INTEROP.IMPORT.md)). Capital letters alone, and a single way of writing each version, give each identifier one spelling, so that two spellings cannot name one artifact or one version.

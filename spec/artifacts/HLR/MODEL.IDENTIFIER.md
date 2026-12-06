---
version: 1
status: draft
title: Structured identifiers
coverage:
  deriveReqt:
  - FRE-MODEL.GRAMMAR-02: "State the grammar of an identifier, compatible with the TYPE-SUBID-VERSION form of the predecessor toolchain so that imported identifiers stay valid: what each part may hold, how the domain is read from the SUBID, and how many digits a version has."
---

reqman shall give each artifact an identifier that names the artifact's type, its domain and its version.

*Rationale:* the predecessor's identifiers have the form `TYPE-SUBID-VERSION`: the type's prefix, a SUBID whose part before the first dot names the domain, and a two-digit version. Read alone, such an identifier says what an artifact is, which concern it belongs to ([HLR-VIEW.DOMAIN-01](VIEW.DOMAIN.md)), and whether a citation of it is current ([HLR-MODEL.VERSION-01](MODEL.VERSION.md)).

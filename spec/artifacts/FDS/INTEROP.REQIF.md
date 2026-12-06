---
version: 1
status: draft
title: Exchanging ReqIF files
relationships:
  satisfy:
  - ADR-INTEROP.EXCHANGE-01
  trace:
  - SDS-INTEROP.PROJECTFILE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman writes and reads files in ReqIF 1.2 ([ADR-INTEROP.EXCHANGE-01](../ADR/INTEROP.EXCHANGE.md)).

**Steps:**

1. Export: write one type of specification object per artifact type, with attributes for the version, the status, the stereotype, the title, the body as XHTML rendered from its Markdown, and the Markdown itself; one relation type per relationship kind; and the sections' hierarchy as the tree of the specification. An export holds the whole specification, or the interface artifacts of a release.
2. Identifiers: each object's identifier is a UUID of version 5, made from the project's lasting identifier and the artifact's key, so that it does not change with the artifact's version. A relation's identifier is made in the same way from its source's key, its kind and its target's key.
3. Mapping: name the attributes as the mapping of the receiving tool, one of the list *T*, expects, with the project file's adjustments ([FRE-INTEROP.TOOLS-01](../FRE/INTEROP.TOOLS.md)), and report, for each artifact, what the file does not carry ([FRE-INTEROP.EXCHLOSS-01](../FRE/INTEROP.EXCHLOSS.md)).
4. Import: match each object to an artifact by its identifier ([FRE-INTEROP.ROUNDTRIP-01](../FRE/INTEROP.ROUNDTRIP.md)). Take the body from the Markdown attribute if the XHTML equals what reqman renders from that Markdown; otherwise the other tool has edited the XHTML, which reqman converts to Markdown.
5. Submit the artifacts that come back altered, and those that are new, as one change set, in which the altered ones take their next versions.

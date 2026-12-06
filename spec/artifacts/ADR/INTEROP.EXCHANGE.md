---
version: 1
status: draft
title: ReqIF first, OSLC deferred
relationships:
  satisfy:
  - HLR-INTEROP.EXCHANGE-01
  - FRE-INTEROP.TOOLS-01
  - FRE-INTEROP.ROUNDTRIP-01
  - FRE-INTEROP.EXCHLOSS-01
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman exchanges specifications with other tools through files in ReqIF 1.2, in both directions. OSLC waits for the stakeholder's answer on links to resources in other tools ([Open Questions](../../sections/introduction.open-questions.md)).

- Each artifact is a specification object whose identifier lasts: reqman derives it from the project and the artifact's key, so that it does not change with the artifact's version, which travels as an attribute, with the type, status, stereotype and title. Relationships are specification relations, with one relation type per kind. Bodies travel as XHTML rendered from their Markdown, and as the Markdown itself, in an attribute of its own, for a reqman at the other end.
- An exchange document holds a specification, or the public interface of a release ([HLR-MODULE.INTERFACE-01](../HLR/MODULE.INTERFACE.md)).
- Artifacts that come back are matched to those that left by their lasting identifiers ([FRE-INTEROP.ROUNDTRIP-01](../FRE/INTEROP.ROUNDTRIP.md)), and the alterations made in the other tool enter as one change set, in which they take their next versions.
- An exchange reports, for each artifact, what it could not carry, such as coverage obligations, history, or mathematics and diagrams that the other tool shows as text ([FRE-INTEROP.EXCHLOSS-01](../FRE/INTEROP.EXCHLOSS.md)).
- Each tool of the list *T* has a mapping of the attribute names and types it expects, which the project file can adjust, and is tested against it ([FRE-INTEROP.TOOLS-01](../FRE/INTEROP.TOOLS.md)).

**Context:** the note of [HLR-INTEROP.EXCHANGE-01](../HLR/INTEROP.EXCHANGE.md) asks for the standards, what each keeps and loses, and how versioned identifiers map to lasting ones. [The ReqIF appendix](../../sections/requirements-interchange-format-reqif.md) finds ReqIF the one standard that nearly every requirement tool reads and writes; [the OSLC appendix](../../sections/open-services-for-lifecycle-collaboration-oslc.md) finds OSLC the standard for live links between tools.

**Alternatives:**

- OSLC first: live links rather than copies, but it answers a need that the stakeholder has not stated yet, and needs a server on both sides.
- Spreadsheets or CSV files: every tool reads them, but relationships and rich bodies travel poorly.

**Consequences:** the lasting identifier answers the mapping that the ReqIF appendix asks for. The mappings grow as tools join the list *T*.

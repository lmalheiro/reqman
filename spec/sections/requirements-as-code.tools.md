---
title: Tools
---

[The table of tools](requirements-as-code.tools.md) lists five open-source tools that represent the practice. Each keeps its specifications as text in a repository, and traces them in its own way.

| Tool | Text format | Traceability |
| --- | --- | --- |
| Sphinx-Needs | Directives in the reStructuredText or Markdown pages of a Sphinx documentation project, one for each requirement, specification, test or other “need”. | Links between needs, with filtered tables and diagrams. A needs.json file exports every need, and other projects import it to link to them. |
| OpenFastTrace | Specification items in Markdown, with identifiers of three parts: artifact type, name and revision. | Each item names the artifact types that must cover it (Needs) and the items it covers (Covers). Tags in source code and tests cover items; a trace reports missing links, and links outdated by a newer revision. |
| Doorstop | One YAML file per item; a directory of items forms a document. | Links from an item to its parents, each recorded with a fingerprint of the parent. When the parent changes, the link becomes suspect until someone clears it. |
| StrictDoc | SDoc, a text format of its own. | Links between requirements and to source code; documents in HTML and a web editor; ReqIF import and export, still experimental. |
| TRLC and LOBSTER | TRLC, a typed language for requirements and their metadata, developed at BMW. | LOBSTER gathers traceability and coverage evidence, for standards such as ISO 26262, from TRLC, C and C++, Python, Simulink and codebeamer, and from Rust through a third-party tool. |

*Table: Tools for requirements as code.*

Several of reqman's ideas appear among them. OpenFastTrace's Needs are coverage obligations, declared by the item to be covered, and its revisions are versions carried in the identifier. Doorstop's suspect links are reqman's suspect dependents ([HLR-IMPACT.SUSPECT-01](../artifacts/HLR/IMPACT.SUSPECT.md)). Sphinx-Needs' import of another project's needs is a step toward modular specifications ([HLR-MODULE.DEPEND-01](../artifacts/HLR/MODULE.DEPEND.md)).

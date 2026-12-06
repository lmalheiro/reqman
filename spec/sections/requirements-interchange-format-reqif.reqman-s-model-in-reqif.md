---
title: reqman's Model in ReqIF
---

[The mapping table](requirements-interchange-format-reqif.reqman-s-model-in-reqif.md) shows how the model of [the Refinement Model](introduction.the-refinement-model.md) would travel in ReqIF. Most of it maps directly. What does not is what sets reqman apart: coverage obligations, history, and the state of a specification's review.

| reqman | ReqIF | Remarks |
| --- | --- | --- |
| Artifact type | Spec object type, one per artifact type | The prefix, stereotype and description become the type's name and description. |
| Artifact | Spec object |  |
| Identifier | `ReqIF.ForeignID` | The ReqIF identifier cannot be reqman's, which changes with each version. It must last across versions: the identifier without its version, for instance. |
| Title | `ReqIF.Name` |  |
| Body | `ReqIF.Text`, as XHTML | Formatting, lists and tables convert. Formulas and diagrams travel as embedded images, or as text. |
| Status, stereotype, version | Enumeration and string attributes |  |
| Relationship | Spec relation, one spec relation type per kind | Source and target keep their direction. |
| Coverage obligation | None | Only as an attribute or a tool extension, which other tools ignore. |
| Narrative sections and their order | Specification | Headings as spec objects with `ReqIF.ChapterName`; prose as spec objects of a type of its own. |
| Parameter | Numeric attributes | A range takes two attributes, and its unit a third. |
| History, change sets, provenance, suspect marks, conflicts, threads | None | An exchange is a snapshot. The time of each element's last change is all it carries of history. |
| Release and public interface | One exchange document | A natural fit: the public interface of a release, sent to a partner that does not use reqman. |

*Table: reqman's model in ReqIF.*

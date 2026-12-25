---
version: 1
status: draft
title: Narrative sections edited
coverage:
  refine:
  - UC
  deriveReqt:
  - FRE
---

reqman shall let a human user edit, in a client, the title and the text of each narrative section of a project's specification.

A section's text is all that it holds besides its artifacts: its paragraphs, lists, tables, figures and diagrams. Some sections hold nothing else, such as an introduction, a glossary or a description of the program as built. A client shows that text ([HLR-VIEW.READ-01](VIEW.READ.md)), but the user edits it in the specification's files, with another program.

*Rationale:* the stakeholder's request of 25 December 2026. An author who edits the artifacts in a client, and the text around them in another program, works in two places at once. Somebody signed in to a shared editor reaches no file, and cannot edit that text at all.

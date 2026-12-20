---
version: 1
status: draft
title: Validation while editing
coverage:
  refine:
  - UC-EDIT.ARTIFACT-03: Show the author seeing breaches of the model rules as they write, and removing them before they submit.
  - UC-CHECK.MEND-01: Show an author removing a breach that the specification holds already, and seeing in the edit that it is gone.
  deriveReqt:
  - FRE-EDIT.BREACHAT-01: "Specify where and how a breach is shown: at the part of the edited content that holds it, naming the rule breached."
  - FRE-EDIT.BREACHWIDE-01: "Settle the reach of validation: breaches that the edit brings in through other artifacts, such as a cycle of relationships or a reference to an artifact removed meanwhile, are shown too."
  - FRE-EDIT.BROKEN-01: "Settle which edits are refused rather than shown as breaches: those that would keep the specification from being read or published."
  - FRE-EDIT.EFFECT-01: "Show also what saving the edit would do: the identifier that the artifact would have, the references that would follow it, and the breaches that it would settle."
  - REQ
---

WHILE a human user edits an artifact, reqman shall display each breach of the model rules in the edited content, before the user submits the edit.

The model rules are the identifier grammar ([HLR-MODEL.IDENTIFIER-01](MODEL.IDENTIFIER.md)), the declared artifact types, the existence of every artifact referenced, and the relationship rules of [HLR-CHECK.STRUCTURE-01](CHECK.STRUCTURE.md). The delay between an edit and the display of its breaches is left to a derived performance requirement.

---
version: 1
status: draft
title: Quantified parameters
coverage:
  refine:
  - UC-EDIT.ARTIFACT-02: "Show the author stating a quantity the artifact constrains as a parameter: choosing or declaring the parameter, with its unit, and the range the artifact allows."
  deriveReqt:
  - FRE-MODEL.PARAMDECL-01: "Specify how a parameter is declared once per project, by name and unit, and how an artifact states its range in that unit: a lower bound, an upper bound or both, each inclusive or exclusive."
  - FRE-MODEL.PARAMTEXT-01: "Keep prose and parameters from drifting apart: where an artifact's body refers to a parameter, reqman displays the range the artifact allows, taken from the parameter."
---

reqman shall let a user state each quantity an artifact constrains as a parameter of the project, identified by its name, with a unit and the range of values the artifact allows.

*Rationale:* a quantity written only in prose can be compared only by a reader. Stated as a parameter, it can be checked against the same parameter in other artifacts ([HLR-CONFLICT.PARAMETER-01](CONFLICT.PARAMETER.md), [HLR-CONFLICT.DERIVED-01](CONFLICT.DERIVED.md)), and handed to formal-verification tools.

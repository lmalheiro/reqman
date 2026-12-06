---
version: 1
status: draft
title: UML sequence diagrams
coverage:
  refine:
  - UC-CODE.EXPLORE-01: Show the user selecting a function and following its calls in a sequence diagram, one level deeper at a time.
  deriveReqt:
  - FRE-CODE.DYNCALL-01: "Settle the question the high-level requirement leaves open: a call resolved only at run time appears as a call to the trait, with the implementations it may reach listed."
  - FRE-CODE.FRAGMENTS-01: "Specify how the calls made in a branch or a loop appear: inside a frame that names its condition."
---

WHEN a human user selects a function of the governed system's source code, reqman shall display, as a UML sequence diagram, the calls that function makes and, up to the depth the user chooses, the calls made in turn by the functions it calls.

How a call that is resolved only when the code runs, through a trait object for instance, appears in the diagram is for the derived requirements to settle.

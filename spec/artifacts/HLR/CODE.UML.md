---
version: 1
status: draft
title: UML class diagrams
coverage:
  refine:
  - UC-CODE.EXPLORE-01: Show the user selecting elements of the code and reading them as a class diagram.
  deriveReqt:
  - FRE-CODE.CLASSMAP-01: "Settle how Rust items appear in a class diagram: structs and enums as classes, traits as interfaces, trait implementations as realizations, and fields of another type as associations."
  - FRE-CODE.MEMBERS-01: Specify which members a class shows (its fields and methods, with their visibility), and let the user hide them.
---

WHEN a human user selects elements of the governed system's source code, reqman shall display those elements, with the relationships between them, as a UML class diagram.

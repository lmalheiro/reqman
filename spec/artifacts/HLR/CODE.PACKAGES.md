---
version: 1
status: draft
title: Package and dependency view
coverage:
  refine:
  - UC-CODE.EXPLORE-01: Show a human user exploring the governed system's code from its packages and modules, with the artifacts each element implements.
  deriveReqt:
  - FRE-CODE.PKGOPEN-01: "Specify the two levels of the view: the packages with the dependencies between them, and inside a package its modules with theirs."
  - FRE-CODE.EXTERNAL-01: Tell the source project's own packages from the packages it depends on from outside, and let the user hide the latter.
---

reqman shall display the governed system's source code as its packages and modules, with the dependencies between them.

The programming languages it reads are those of [HLR-CODE.RUST-01](CODE.RUST.md) and [HLR-CODE.LANGUAGES-01](CODE.LANGUAGES.md).

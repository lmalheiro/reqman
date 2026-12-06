---
version: 1
status: draft
title: Calls, branches and loops
relationships:
  verify:
  - FRE-CODE.DYNCALL-01
  - FRE-CODE.FRAGMENTS-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of `reqman-code`.

**Steps:**

1. Read functions that call through a trait object, through a generic bound and through a function pointer. Expect each call drawn as a call to the trait or the function type, listing the implementations in the workspace that it may reach ([FRE-CODE.DYNCALL-01](../FRE/CODE.DYNCALL.md)).
2. Read a function with `if`, `if let`, `match`, `let else`, `loop`, `while` and `for`, each holding a call. Expect each call inside a frame that names its condition or pattern as written: `alt` for the first four, `loop` for the rest ([FRE-CODE.FRAGMENTS-01](../FRE/CODE.FRAGMENTS.md)).

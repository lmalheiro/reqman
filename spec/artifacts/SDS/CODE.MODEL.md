---
version: 1
status: draft
title: The model of code
relationships:
  satisfy:
  - ADR-CODE.PLUGINS-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The model of code, in `reqman-codemodel`, is what the reader of every language writes, and what every source-code view draws from ([ADR-CODE.PLUGINS-01](../ADR/CODE.PLUGINS.md)). Its format is published and versioned, and a reader names the version it writes.

**Elements:**

- Packages, each with its name and version, whether it is the project's own or from outside, and its dependencies on other packages.
- Modules, each in its package and its parent module, with its files and its dependencies on other modules.
- Types, each with its kind, class, interface or enumeration; its module; its fields and methods, with their visibility; and its relations to other types: realisation, generalisation and association.
- Functions, each with its signature, and its body as a sequence of calls and frames. A call names the function it reaches or, for a call through an interface, the interface and the implementations it may reach. A frame is a branch or a loop, with its condition and the calls inside it.
- State machines, each with its type, its states, and its transitions, each from a state to a state through a function, and marked as declared by a marker or found in the code ([FRE-CODE.TRANSFOUND-01](../FRE/CODE.TRANSFOUND.md)).
- Deployments: nodes, the programs they run, and the communication paths between them, read from the descriptors.
- Omissions: each file that the reader could not read, and each piece of code that it did not expand, with the reason ([FRE-CODE.PARTIAL-01](../FRE/CODE.PARTIAL.md)).

**Invariants:** each element carries the file and the lines from which it was read, so that a view links it to its source, and the citations in those lines can be gathered onto it.

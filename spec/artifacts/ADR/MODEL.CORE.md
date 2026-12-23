---
version: 3
status: draft
title: One model library for all tiers
relationships:
  satisfy:
  - FRE-MODEL.UNIQUE-01
  - FRE-MODEL.STEREOTYPE-01
  - FRE-MODEL.GRAMMAR-02
  - FRE-MODEL.FORMERKEY-02
  - FRE-MODEL.TYPEROLE-01
  - FRE-MODEL.UNDECLARED-01
  - FRE-MODEL.TYPEINUSE-02
  - FRE-MODEL.DANGLING-02
  - FRE-MODEL.MUTUAL-01
  - FRE-MODEL.MET-01
  - FRE-MODEL.MEETABLE-02
  - FRE-MODEL.NEXTVERSION-01
coverage:
  satisfy:
  - SDS
---

**Decision:** the model of a specification, and every rule over it, is one Rust library without input or output, compiled into the service and the command-line interface, and, as WebAssembly, into the clients. In it:

- an artifact's key is its type prefix and SUBID, and its version an attribute, so that two artifacts cannot share a key ([FRE-MODEL.UNIQUE-01](../FRE/MODEL.UNIQUE.md)), a renamed artifact keeps its earlier key as a former key ([FRE-MODEL.FORMERKEY-02](../FRE/MODEL.FORMERKEY.md)), and the next version is computed from the version number ([FRE-MODEL.NEXTVERSION-01](../FRE/MODEL.NEXTVERSION.md));
- identifiers are parsed by the grammar of [FRE-MODEL.GRAMMAR-02](../FRE/MODEL.GRAMMAR.md), and an artifact's stereotype is resolved from its own or its type's ([FRE-MODEL.STEREOTYPE-01](../FRE/MODEL.STEREOTYPE.md));
- types and their roles come from the project file ([FRE-MODEL.TYPEROLE-01](../FRE/MODEL.TYPEROLE.md));
- a change set is validated against the state it would produce: undeclared prefixes ([FRE-MODEL.UNDECLARED-01](../FRE/MODEL.UNDECLARED.md)), types still in use ([FRE-MODEL.TYPEINUSE-02](../FRE/MODEL.TYPEINUSE.md)), relationships and references whose target does not exist ([FRE-MODEL.DANGLING-02](../FRE/MODEL.DANGLING.md)), and obligations that no relationship could meet ([FRE-MODEL.MEETABLE-02](../FRE/MODEL.MEETABLE.md));
- relationship queries treat a conflict as belonging to both its artifacts ([FRE-MODEL.MUTUAL-01](../FRE/MODEL.MUTUAL.md)), and obligations are evaluated as [FRE-MODEL.MET-01](../FRE/MODEL.MET.md) defines.

**Context:** the same rules apply while an artifact is edited ([HLR-EDIT.VALIDATE-01](../HLR/EDIT.VALIDATE.md)), when a change set is accepted, in continuous integration ([HLR-CHECK.CI-01](../HLR/CHECK.CI.md)), and on a workstation ([FRE-CHECK.LOCAL-01](../FRE/CHECK.LOCAL.md)). Their results must agree everywhere.

**Alternatives:**

- Rules in the service only: one implementation, but every client would wait for the service to validate an edit, and the command-line interface would need a running service.
- Rules written again for each tier: no shared build, but the copies drift apart.
- Rules as data in a schema language such as JSON Schema or SHACL: good for attributes, weak for rules over the graph, such as cycles and obligations.

**Consequences:** the library's interface is what the other parts of reqman build on. Being sequential code over values, it is where proofs about reqman's core would start ([the Charon and Aeneas appendix](../../sections/rust-verification-with-charon-and-aeneas.md)).

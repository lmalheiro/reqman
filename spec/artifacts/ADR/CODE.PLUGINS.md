---
version: 1
status: draft
title: Language extensions as components
relationships:
  satisfy:
  - HLR-CODE.LANGUAGES-01
  - FRE-CODE.TRANSFOUND-01
  - FRE-CODE.DESCRIPTORS-01
  - FRE-CODE.PARTIAL-01
coverage:
  satisfy:
  - SDS
---

**Decision:**

- The source-code views draw a model of code that no language shapes: packages and their dependencies, modules, types with their members and relationships, functions with the calls in their bodies, inside the branches and loops that hold them, state machines, and the deployment that descriptors define. Its format is reqman's, published and versioned.
- A language extension reads the files of a repository at a revision and writes that model. It is a WebAssembly component that implements an interface of reqman's, written in WIT, the component model's interface language. The service runs it with Wasmtime, with read access to the repository's files and nothing else ([REQ-CODE.SANDBOX-01](../REQ/CODE.SANDBOX.md)). An operator installs or removes an extension without a new release of reqman.
- An extension that needs a language's own compiler or tools, which a component cannot run, reads instead an index that the project's continuous integration writes with them, such as a SCIP index, and submits with its check.
- Formats of deployment descriptors are added in the same way. reqman includes container image definitions, Compose files and Kubernetes manifests ([FRE-CODE.DESCRIPTORS-01](../FRE/CODE.DESCRIPTORS.md)).
- An extension reports the files that it could not read; the views are drawn from the rest, and name what was left out ([FRE-CODE.PARTIAL-01](../FRE/CODE.PARTIAL.md)). An extension that finds the transitions of a state machine in the code reports them as found, and the view marks them apart from those that markers declare ([FRE-CODE.TRANSFOUND-01](../FRE/CODE.TRANSFOUND.md)).
- reqman reads Rust itself ([ADR-CODE.RUST-01](CODE.RUST.md)).

**Context:** [HLR-CODE.LANGUAGES-01](../HLR/CODE.LANGUAGES.md) lets an operator add a language, and its note names the candidates: WebAssembly components, processes that speak the Language Server Protocol, code indexes such as SCIP, and grammars for tree-sitter.

**Alternatives:**

- Language servers, run as processes: one exists for most languages, but each needs its own runtime on the service, answers an editor's questions rather than delivering a model, and has the access of a process unless reqman confines it.
- SCIP indexes alone: precise names and references from each language's own tools, but no function bodies, so no sequence diagrams.
- tree-sitter grammars alone: fast, and available for most languages, but syntax without name resolution cannot tell which function a call reaches.

**Consequences:** one component runs on every platform that the service runs on, and reads only what it is given. Extensions built on tree-sitter grammars compiled to WebAssembly give a first view of many languages quickly; precise models need the languages' tools, through continuous integration. Formal languages are added in the same way ([ADR-FORMAL.LANGUAGES-02](FORMAL.LANGUAGES.md)).

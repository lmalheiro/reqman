---
version: 1
status: draft
title: Extension interface and host
relationships:
  satisfy:
  - ADR-CODE.PLUGINS-01
  - ADR-FORMAL.LANGUAGES-02
  - REQ-CODE.SANDBOX-01
  trace:
  - SDS-CODE.MODEL-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

An extension is a WebAssembly component that implements an interface of reqman's, written in WIT, and that the service runs with Wasmtime ([ADR-CODE.PLUGINS-01](../ADR/CODE.PLUGINS.md)).

**Elements:**

- The world `reqman:code/reader`, for a language: the component imports one interface, which lists the files of the repository at the revision being read and returns a file's bytes, and exports a function that returns the model of code ([SDS-CODE.MODEL-01](CODE.MODEL.md)) with the files it could not read. Its input may include an index that the project's continuous integration wrote, such as a SCIP index.
- The world `reqman:formal/language`, for a formal language: it exports the functions that list the properties or theorems of a model or proof, read the markers that link them to artifacts, and read the output of the language's checker ([ADR-FORMAL.LANGUAGES-02](../ADR/FORMAL.LANGUAGES.md)).
- The world `reqman:module/build`, for a build system: it exports the functions that return the files that place the specification among the build system's packages and generate its items ([ADR-MODULE.PACKAGING-01](../ADR/MODULE.PACKAGING.md)).
- An extension's manifest: its name and version, the world it implements and that world's version, and the languages or formats it reads, with their file patterns.
- The host: the directory of extensions, from which the service loads each component when it starts and when the operator adds or removes one; the functions of the imported interface; and limits on each run's memory and time.

**Invariants:** a component is linked with no interface of WASI for files, sockets, environment or processes, so the only input it reaches is what the host's file interface returns: the files of the repository being read, at the revision being read. A run that exceeds its limits is stopped, and its files are reported as left out ([REQ-CODE.SANDBOX-01](../REQ/CODE.SANDBOX.md)).

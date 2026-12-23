---
version: 2
status: draft
title: Modules of the core library
relationships:
  satisfy:
  - ADR-MODEL.CORE-03
  trace:
  - SDS-ARCH.CRATES-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The core library, `reqman-core`, is a set of modules over one immutable value: the state of a specification. Every function takes values and returns values. The caller supplies what the library cannot compute without input or output, such as the time, the identifiers of new records and the text of files ([ADR-MODEL.CORE-03](../ADR/MODEL.CORE.md)).

**Elements:**

- `ident`: identifiers, keys and versions, parsed by the grammar of [FRE-MODEL.GRAMMAR-02](../FRE/MODEL.GRAMMAR.md). A key is a type prefix and a SUBID; a version is a number, written with two digits or more.
- `format`: the reading of the files of [SDS-INTEROP.LAYOUT-03](INTEROP.LAYOUT.md) ([FDS-INTEROP.READ-01](../FDS/INTEROP.READ.md)), their rewriting in place ([FDS-EDIT.INPLACE-03](../FDS/EDIT.INPLACE.md)), and the reading and writing of the project file of [SDS-INTEROP.PROJECTFILE-02](INTEROP.PROJECTFILE.md), with a reader for each format version that a release of reqman has written ([ADR-SCOPE.MIGRATION-01](../ADR/SCOPE.MIGRATION.md)).
- `state`: the state of a specification: its project file, its artifacts by key, its sections, and indexes of its relationships in both directions, by type and by domain. States share their unchanged parts, so a copy with a change set's edits applied costs in proportion to the edits.
- `validate`: the validation of a change set against the state it would produce, as [ADR-MODEL.CORE-03](../ADR/MODEL.CORE.md) lists it.
- `rules` and `check`: the registry of rules ([SDS-CHECK.REGISTRY-02](CHECK.REGISTRY.md)) and the assembly of a report ([SDS-CHECK.DIAGNOSTIC-01](CHECK.DIAGNOSTIC.md)).
- `edits`, `diff`, `impact`, `marks` and `digest`: the generated edits, the comparison of versions, the traversal to dependents, the derivation of suspect marks, and the digest of a change set.
- `records`: the derivation of open items from records.
- `params`: intervals over parameters, and the units of UCUM that reqman checks and displays.
- `cite`: the matching of identifiers, markers and test names in a line of text, without reading files.
- `render`: the Markdown that the reading makes of bodies and prose, to HTML, for previews and documents, and to the Markdown that agents read.
- `reqif`: ReqIF documents to and from states.

**Invariants:** the library is deterministic: the same inputs give the same outputs, byte for byte, on every target, and every collection that it returns is in a defined order. It starts no thread; a caller that wants parallel work, such as the service running independent rules, calls it from several threads on shared states.

---
version: 4
status: draft
title: Citations found by a text scan
relationships:
  satisfy:
  - FRE-CODE.MARKERS-01
  - FRE-CODE.TESTNAMES-01
  - FRE-CODE.SOURCELINK-01
  - FRE-CODE.CITEFIX-02
  - FRE-CODE.CITEFILES-04
  - FRE-CODE.CITEDEPRECATED-01
  - FRE-CODE.TRANSMARK-01
  - FRE-IMPACT.CITEDETAIL-01
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman finds the citations of artifacts by scanning the text of every file of the governed system's repository, whatever its language, except the files of the specification itself, those under a directory named `.agents` or `.claude`, those that Git ignores and those that the project file excludes ([FRE-CODE.CITEFILES-04](../FRE/CODE.CITEFILES.md)). A citation is an identifier whose prefix names a type that the project declares, in any of these forms:

- an implementation marker: a comment line that starts with an identifier whose type has the role of implementation, such as IMP ([FRE-MODEL.TYPEROLE-01](../FRE/MODEL.TYPEROLE.md)), followed by a relationship kind, the target's identifier and a note, the predecessor's form; it links the target with that relationship ([FRE-CODE.MARKERS-01](../FRE/CODE.MARKERS.md));
- a test's name that holds the identifier in the form the project sets, such as its hyphens and dots written as underscores; it links the artifact as verified ([FRE-CODE.TESTNAMES-01](../FRE/CODE.TESTNAMES.md));
- a transition marker: a comment line that starts with the word STATE and names the state before a transition, the state after it, and the function that makes it ([FRE-CODE.TRANSMARK-01](../FRE/CODE.TRANSMARK.md));
- any other occurrence: in a comment, a string, the tag of a scenario, or as an item of the specification's package ([ADR-MODULE.PACKAGING-01](MODULE.PACKAGING.md)).

The scan builds a citation index: for each artifact's key, each citation with its file and line, its kind and the version it cites ([FRE-IMPACT.CITEDETAIL-01](../FRE/IMPACT.CITEDETAIL.md)). From it, the checks report each citation of a deprecated artifact ([FRE-CODE.CITEDEPRECATED-01](../FRE/CODE.CITEDEPRECATED.md)), and each citation of a superseded version, with the current one ([FRE-CODE.CITEFIX-02](../FRE/CODE.CITEFIX.md)). Each place links to its file and line at the revision scanned, through a template of the project file for the repository's web view, as the predecessor's REQMAN\_SOURCE\_URL does ([FRE-CODE.SOURCELINK-01](../FRE/CODE.SOURCELINK.md)).

**Context:** [HLR-CODE.TRACE-01](../HLR/CODE.TRACE.md) links artifacts to the places in code that implement or verify them, and [HLR-CODE.CITATIONS-01](../HLR/CODE.CITATIONS.md) reports unknown and stale citations. The predecessor reads implementation markers in Rust files.

**Alternatives:**

- Citations read by the language extensions: exact comments and names, but citations in files of languages without an extension, such as scenarios and configuration, would be missed.
- Citations in markers only: no ambiguity, but stale citations hide in plain comments too.
- Every directory whose name starts with a dot left out, as hidden: but the workflows of continuous integration, under `.github`, cite artifacts too.

**Consequences:** the scan is fast and depends on no language, and the CI check runs it as the service does ([ADR-CHECK.CI-02](CHECK.CI.md)). Prose that mentions an identifier of a declared type that no artifact bears is reported as an unknown citation, unless its file lies under a directory named `.agents` or `.claude`, or the project file excludes it.

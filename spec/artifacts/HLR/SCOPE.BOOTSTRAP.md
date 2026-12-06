---
version: 1
status: draft
title: Bootstrap release content
coverage:
  refine:
  - UC-SCOPE.BOOTSTRAP-02: Show the reqman development team taking this specification over from the LaTeX toolchain into the bootstrap release, then writing, checking and tracing the next release's specification with it.
---

The bootstrap release of reqman shall meet each high-level requirement listed below, by domain:

- SCOPE: [HLR-SCOPE.RAC-01](SCOPE.RAC.md);
- MODEL: [HLR-MODEL.ARTIFACT-01](MODEL.ARTIFACT.md), [HLR-MODEL.IDENTIFIER-01](MODEL.IDENTIFIER.md), [HLR-MODEL.TYPES-01](MODEL.TYPES.md), [HLR-MODEL.RELATIONS-01](MODEL.RELATIONS.md), [HLR-MODEL.COVERAGE-01](MODEL.COVERAGE.md), [HLR-MODEL.VERSION-01](MODEL.VERSION.md), [HLR-MODEL.HISTORY-01](MODEL.HISTORY.md), [HLR-MODEL.NARRATIVE-01](MODEL.NARRATIVE.md);
- EDIT: [HLR-EDIT.STRUCTURED-01](EDIT.STRUCTURED.md), [HLR-EDIT.VALIDATE-01](EDIT.VALIDATE.md), [HLR-EDIT.RICH-01](EDIT.RICH.md);
- CHECK: [HLR-CHECK.COVERAGE-01](CHECK.COVERAGE.md), [HLR-CHECK.UNACCOUNTED-01](CHECK.UNACCOUNTED.md), [HLR-CHECK.STRUCTURE-01](CHECK.STRUCTURE.md), [HLR-CHECK.RULES-01](CHECK.RULES.md), [HLR-CHECK.CI-01](CHECK.CI.md);
- IMPACT: [HLR-IMPACT.ANALYSIS-01](IMPACT.ANALYSIS.md), [HLR-IMPACT.SOURCE-01](IMPACT.SOURCE.md), [HLR-IMPACT.SUSPECT-01](IMPACT.SUSPECT.md), [HLR-IMPACT.REFERENCES-01](IMPACT.REFERENCES.md);
- CONFLICT: [HLR-CONFLICT.RECORD-01](CONFLICT.RECORD.md);
- VIEW: [HLR-VIEW.GRAPH-01](VIEW.GRAPH.md), [HLR-VIEW.SEARCH-01](VIEW.SEARCH.md), [HLR-VIEW.FOCUS-01](VIEW.FOCUS.md), [HLR-VIEW.DOMAIN-01](VIEW.DOMAIN.md), [HLR-VIEW.DOCUMENT-01](VIEW.DOCUMENT.md);
- CODE: [HLR-CODE.TRACE-01](CODE.TRACE.md), [HLR-CODE.CITATIONS-01](CODE.CITATIONS.md);
- TEST: [HLR-TEST.API-01](TEST.API.md), [HLR-TEST.GUI-01](TEST.GUI.md), [HLR-TEST.ACCEPT-01](TEST.ACCEPT.md);
- AGENT: [HLR-AGENT.ACCESS-01](AGENT.ACCESS.md), [HLR-AGENT.CONTEXT-01](AGENT.CONTEXT.md), [HLR-AGENT.PROVENANCE-01](AGENT.PROVENANCE.md), [HLR-AGENT.GUIDANCE-01](AGENT.GUIDANCE.md);
- COLLAB: [HLR-COLLAB.CHANGESET-01](COLLAB.CHANGESET.md);
- INTEROP: [HLR-INTEROP.VCS-01](INTEROP.VCS.md), [HLR-INTEROP.EXTERNAL-01](INTEROP.EXTERNAL.md), [HLR-INTEROP.IMPORT-01](INTEROP.IMPORT.md), [HLR-INTEROP.LOSSES-02](INTEROP.LOSSES.md);
- ARCH: [HLR-ARCH.TIERS-01](ARCH.TIERS.md), [HLR-ARCH.DESKTOP-01](ARCH.DESKTOP.md), [HLR-ARCH.DEBIAN-01](ARCH.DEBIAN.md), [HLR-ARCH.ONECODE-01](ARCH.ONECODE.md), [HLR-ARCH.RUST-01](ARCH.RUST.md).

*Rationale:* the bootstrap release is the smallest release that can take this specification over from the LaTeX toolchain and carry its own further development ([HLR-SCOPE.SELFHOST-01](SCOPE.SELFHOST.md)). It matches what that toolchain does today, adds the checks that requirements as code needs in continuous integration, and is served by the tiers the stakeholder requires and by the primary client, the desktop client, on Debian GNU/Linux 13 only, with the history, impact and authoring features the next releases' development needs first. Automated tests verify its interfaces, its client and its use cases from the start, as the stakeholder decided. It keeps each specification in its version-control repository only ([HLR-INTEROP.VCS-01](INTEROP.VCS.md)), where edits made outside reqman enter as change sets ([HLR-INTEROP.EXTERNAL-01](INTEROP.EXTERNAL.md)). The requirements not listed are met by later releases.

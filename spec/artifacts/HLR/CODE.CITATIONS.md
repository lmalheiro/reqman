---
version: 1
status: draft
title: Unknown and stale citations
coverage:
  refine:
  - UC-CODE.CITE-01: Show a developer finding and fixing citations that name no artifact, or an earlier version of one.
  deriveReqt:
  - FRE-CODE.CITEFIX-01: Give with each citation of a superseded version the artifact's current version, so that the fix is known.
  - FRE-CODE.CITEFILES-02: "Settle which files are read for citations: every file of the repository except those the project excludes, not only Rust sources."
  - FRE-CODE.CITEDEPRECATED-01: Report also each citation of a deprecated artifact.
---

IF a citation in the governed system's source code names no artifact, or names a version of an artifact that a later version supersedes, THEN reqman shall report the citation with its location.

*Rationale:* coding agents cite requirements in the code they write, and they write much of it. A citation of an identifier that does not exist, or of a superseded version, misleads every later reader, human or agent, and hides code that may no longer do what its artifact says. The predecessor checks neither.

---
version: 1
status: draft
title: Choice at the client's start
relationships:
  deriveReqt:
  - HLR-EDIT.NEWSPEC-02
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user starts reqman's desktop client without naming a specification, the client shall offer the choice between opening a specification and starting one.

Both are offered together, before the client asks for a file or a directory.

*Rationale:* the stakeholder's request of 26 December 2026, for version 0.4 of reqman. Where the client first asks for a specification that exists, a user who has none must refuse that question before they learn that reqman starts one.

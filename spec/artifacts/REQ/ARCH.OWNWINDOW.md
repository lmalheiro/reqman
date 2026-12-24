---
version: 1
status: draft
title: A window of reqman's own
relationships:
  deriveReqt:
  - HLR-ARCH.STANDALONE-01
  - ADR-ARCH.CLIENTS-01
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

The desktop client shall display its views in a window that it opens itself, without starting a web browser.

*Rationale:* [HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md) needs no web browser to use reqman. [ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md) hosts the front end in the operating system's web view, a library of the system, WebKitGTK or WebView2, in a window of the client's: no browser that the user runs. A link to a page elsewhere may still open in the system's browser, where there is one: following it is reading the web, not using reqman.

---
version: 1
status: draft
title: Links outside shown
relationships:
  deriveReqt:
  - HLR-VIEW.NAVIGATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE a client displays an artifact, the client shall display each link of the specification's file of external links that leads to the artifact or from it, with the kind of the link and the words that the file gives the other end.

Where the file gives the other end the address of a web page or a mail address, those words lead there.

*Rationale:* the file of external links holds what the repository does not: the standards that an artifact follows, and code kept elsewhere that satisfies it ([FRE-INTEROP.IMPORTLINKS-01](INTEROP.IMPORTLINKS.md)). A reader who sees an obligation met by such a link looks for the link beside the artifact.

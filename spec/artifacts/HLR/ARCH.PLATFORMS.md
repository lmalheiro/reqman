---
version: 1
status: draft
title: Desktop operating systems
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR-ARCH.CLIENTS-01: The client technology must run the desktop client on Linux, macOS and Windows, and on Debian GNU/Linux 13 in particular (HLR-ARCH.DEBIAN-01).
---

The desktop client shall run on Linux, macOS and Windows.

Which distributions and versions of each it runs on is for the derived requirements to settle; [HLR-ARCH.DEBIAN-01](ARCH.DEBIAN.md) names one it must run on.

*Rationale:* the stakeholder's answer: Linux, macOS and Windows in general.

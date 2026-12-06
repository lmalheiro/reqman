---
title: One Code Base for Both Clients
---

The stakeholder asked whether one Rust crate, with WebAssembly, can give both the desktop client, which is primary, and the web client, which is secondary ([HLR-ARCH.ONECODE-01](../artifacts/HLR/ARCH.ONECODE.md)). It can: three established ways of building user interfaces in Rust do so. They differ in how they draw the views, which matters most to the views of the VIEW and CODE domains: large graphs that a user zooms, pans and searches, and diagrams drawn from source code. This appendix describes the three as background for the decision on client technology (ADR-ARCH.CLIENTS-01); it decides nothing. What it says of particular toolkits holds at the time of writing, late 2026.

[Three Ways](one-code-base-for-both-clients.three-ways.md)

[What Decides for the Views](one-code-base-for-both-clients.what-decides-for-the-views.md)

[Preliminary Assessment](one-code-base-for-both-clients.preliminary-assessment.md)

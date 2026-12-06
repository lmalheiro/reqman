---
title: Domains and Link Types
---

Domain specifications define the resources of each lifecycle concern and the properties that link them. They cover requirements management (requirements and collections of them), change management (change requests), quality management (test plans, test cases, test scripts, execution records and results) and architecture management. Two further specifications serve every domain. Configuration management versions resources and gathers their versions into baselines and streams, across tools as well. Tracked resource sets let a tool publish its resources and a log of their changes, for others to index.

[The table of link types](open-services-for-lifecycle-collaboration-oslc.domains-and-link-types.md) sets reqman's relationship kinds against the link properties of OSLC requirements management. Three kinds have a close match. The others would need properties of reqman's own, which OSLC allows but other tools would not understand.

| reqman | OSLC | Remarks |
| --- | --- | --- |
| refine | elaborates, elaboratedBy | Close: a use case elaborates a requirement. |
| satisfy | satisfies, satisfiedBy | Close. |
| verify | validatedBy; validatesRequirement in quality management | Close: the test case lives in a test tool. |
| deriveReqt | decomposes, decomposedBy | Nearest only: decomposition splits a requirement into parts, while derivation adds detail or constraint. |
| trace, copy, conflict | None | Properties of reqman's own. |
| Implementation marker | implementedBy | Nearest only: its target is usually a change request, not a place in the code. |

*Table: reqman's relationships as OSLC links.*

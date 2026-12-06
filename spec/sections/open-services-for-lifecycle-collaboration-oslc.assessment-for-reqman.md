---
title: Assessment for reqman
---

**For.** OSLC links instead of copying, so a requirement held by reqman and a test result held by a test tool each stay where they belong, and stay current. It fits the service tier ([HLR-ARCH.TIERS-01](../artifacts/HLR/ARCH.TIERS.md)): reqman can serve each artifact as a resource for other tools to link to, and link its own artifacts to change requests and test results held elsewhere. Delegated dialogs let the users of other tools pick reqman's artifacts in reqman's own interface. Configuration management maps onto reqman's versions and releases ([HLR-MODULE.RELEASE-01](../artifacts/HLR/MODULE.RELEASE.md)).

**Against.** OSLC asks much of an implementation: RDF, the Linked Data Platform, discovery, delegated dialogs and authentication. Its adoption is concentrated in enterprise lifecycle suites, such as IBM's Engineering Lifecycle Management and Siemens Polarion; the version-control hosts and issue trackers most developers use do not speak it without an adapter. Its reference toolkit, Eclipse Lyo, is written in Java; Rust has RDF libraries, but OSLC itself would be reqman's to build. It also needs a service that other tools reach at stable addresses: a shared deployment of reqman, not one running on a single workstation.

**For the decision.** OSLC answers the linking of reqman's artifacts to resources that stay in other tools, and ReqIF ([the ReqIF appendix](requirements-interchange-format-reqif.md)) the exchange of whole specifications: the two complement each other. Whether reqman must link to resources in other tools at all is an open question ([Open Questions](introduction.open-questions.md)).

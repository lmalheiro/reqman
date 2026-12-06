---
title: What reqman Adds
---

[The table of limits](requirements-as-code.what-reqman-adds.md) pairs each limit with the requirements that remove it. Together they are what [HLR-SCOPE.RAC-01](../artifacts/HLR/SCOPE.RAC.md) asks for: requirements as code that stay manageable at the volume of change coding agents produce.

| Limit of the predecessor | Requirements that remove it |
| --- | --- |
| Feedback only when the document is built | [HLR-EDIT.VALIDATE-01](../artifacts/HLR/EDIT.VALIDATE.md), [HLR-EDIT.STRUCTURED-01](../artifacts/HLR/EDIT.STRUCTURED.md) |
| Review by line differences of source | [HLR-COLLAB.DIGEST-01](../artifacts/HLR/COLLAB.DIGEST.md), [HLR-IMPACT.ANALYSIS-01](../artifacts/HLR/IMPACT.ANALYSIS.md) |
| No check that fails a change | [HLR-CHECK.CI-01](../artifacts/HLR/CHECK.CI.md), [HLR-CHECK.RULES-01](../artifacts/HLR/CHECK.RULES.md) |
| Citations in code unchecked | [HLR-CODE.CITATIONS-01](../artifacts/HLR/CODE.CITATIONS.md), [HLR-IMPACT.SOURCE-01](../artifacts/HLR/IMPACT.SOURCE.md) |
| Agents read a build's export | [HLR-AGENT.ACCESS-01](../artifacts/HLR/AGENT.ACCESS.md), [HLR-AGENT.CONTEXT-01](../artifacts/HLR/AGENT.CONTEXT.md) |
| Edits made in the repository are invisible to the tool | [HLR-INTEROP.EXTERNAL-01](../artifacts/HLR/INTEROP.EXTERNAL.md) |

*Table: Limits of the predecessor at agent volume.*

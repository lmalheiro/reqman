---
version: 1
status: draft
title: Agent-scale requirements as code
coverage:
  refine:
  - UC-AGENT.CODE-01: "Show requirements as code at agent scale: a coding agent alters artifacts and code in one pull request, which continuous integration checks and a developer reviews artifact by artifact before it merges."
  deriveReqt:
  - REQ
---

reqman shall keep each specification as requirements as code at the volume of change that coding agents produce.

*Rationale:* this is reqman's goal. Software teams increasingly keep their specifications as requirements as code, and the predecessor toolchain does too ([the requirements-as-code appendix](../../sections/requirements-as-code.md)). Coding agents now write specification text and source code faster than people can read them line by line, and the predecessor's tools were not made for that volume. reqman keeps the approach and supplies the tools: checks while an artifact is written ([HLR-EDIT.VALIDATE-01](EDIT.VALIDATE.md)) and in continuous integration ([HLR-CHECK.CI-01](CHECK.CI.md)), review by artifact rather than by line ([HLR-COLLAB.DIGEST-01](COLLAB.DIGEST.md)), checked citations in code ([HLR-CODE.CITATIONS-01](CODE.CITATIONS.md)), and context served to agents in the slices they need ([HLR-AGENT.CONTEXT-01](AGENT.CONTEXT.md)). The volume to reach, in artifacts per specification and in artifacts and lines of source code per change set, is left to derived performance requirements.

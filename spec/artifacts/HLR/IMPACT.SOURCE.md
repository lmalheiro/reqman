---
version: 1
status: draft
title: Impact on source code
coverage:
  refine:
  - UC-IMPACT.ASSESS-01: Show the user finding the code that a change reaches, through the citations of the artifacts it alters and of their dependents.
  deriveReqt:
  - FRE-IMPACT.CITEDETAIL-01: "Specify each citation listed: its file and line, its kind (comment, implementation marker or test name), and the version it cites."
  - FRE-IMPACT.CODEREACH-01: List also the citations of the dependents the change reaches, up to the requested depth, since code usually cites the artifacts at the end of the refinement chain.
---

WHEN a user requests the impact of a change set, reqman shall list the location of every citation, in the governed system's source code, of an artifact the change set alters, under any of the artifact's versions.

*Rationale:* comments, implementation markers and test names cite artifacts. Code that cites a changed artifact, or an old version of it, may no longer do what the artifact now says.

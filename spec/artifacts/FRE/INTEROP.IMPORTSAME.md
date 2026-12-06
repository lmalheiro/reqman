---
version: 2
status: draft
title: Import checked against LaTeX
relationships:
  deriveReqt:
  - HLR-INTEROP.IMPORT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall report, in the checks of a specification that it imported from `reqman.sty`, the unmet coverage obligations, unaccounted artifacts and orphans that the predecessor's tracing report gives for that specification, but for the three differences below.

reqman leaves out the obligations of deprecated artifacts ([FRE-CHECK.UNMET-01](CHECK.UNMET.md)), counts no obligation as met by a deprecated artifact ([FRE-MODEL.MET-01](MODEL.MET.md)), and does not count as an orphan an artifact that has a terminal marker ([FRE-CHECK.ORPHAN-01](CHECK.ORPHAN.md)).

*Rationale:* the two tools judging one specification alike is how an import is known to be faithful. This document is the first such test: the bootstrap release holds it ([HLR-SCOPE.BOOTSTRAP-01](../HLR/SCOPE.BOOTSTRAP.md)).

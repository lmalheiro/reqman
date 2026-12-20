---
version: 1
status: draft
title: Unmet coverage report
coverage:
  refine:
  - UC-CHECK.AUDIT-01: Show a user, human or agent, requesting the checks of a specification and working through the unmet obligations and the plan of artifacts still to write.
  - UC-EDIT.RELATE-01: Show an author writing the artifact that an unmet obligation asks for.
  deriveReqt:
  - FRE-CHECK.UNMET-01: Specify each entry of the report (the declaring artifact, the relationship kind, and the type or named artifact required), and settle that the obligations of deprecated artifacts are left out.
  - FRE-CHECK.PLAN-01: "Specify the plan: each artifact that obligations name but the specification does not yet hold, with every obligation that names it and the note of each."
---

WHEN a user requests the checks of a project's specification, reqman shall report every coverage obligation that no artifact meets, with the artifact that declares it.

This includes obligations that name an artifact not yet written: together, they are the plan of the artifacts still to write.

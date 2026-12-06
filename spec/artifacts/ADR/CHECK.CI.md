---
version: 2
status: draft
title: CI compares base and head
relationships:
  satisfy:
  - FRE-CHECK.BASELINE-01
  - FRE-CHECK.CIREPORT-01
  - FRE-CHECK.LOCAL-01
  - FRE-INTEROP.EXTVERSION-02
  - FRE-AGENT.APPROVALREPO-01
  - FRE-CONFLICT.HUMAN-01
  trace:
  - ADR-CHECK.REPORT-01
  - ADR-ARCH.STORAGE-02
coverage:
  satisfy:
  - FDS
---

**Decision:** continuous integration runs `reqman check`, a command of the reqman program that needs no service.

- It checks the specification, and its traceability to source code, at two revisions: the change's head, and its base, the revision of the main line from which the change starts. A breach of the head counts as brought in if the base holds fewer breaches with its fingerprint than the head does. The fingerprint is the rule, the artifact's key or the file's path, and the words concerned, without the line numbers that unrelated edits move ([FRE-CHECK.BASELINE-01](../FRE/CHECK.BASELINE.md)).
- It reports every breach brought in, blocking or not, with its place, as text and in SARIF, and fails if one is blocking ([FRE-CHECK.CIREPORT-01](../FRE/CHECK.CIREPORT.md)).
- A developer or an agent runs the same command on a workstation, at the version of reqman that the project file pins, with the same result ([FRE-CHECK.LOCAL-01](../FRE/CHECK.LOCAL.md)).
- Among its default rules, blocking by default, one compares the base and the head, and reports each edit that reqman would have generated and that the change lacks: the next version of an artifact whose title or body it alters, or the update of a reference to an artifact to which it gives a new version ([FRE-INTEROP.EXTVERSION-02](../FRE/INTEROP.EXTVERSION.md)).
- A change whose commits name an agent as co-author fails if it adds a record that confirms, dismisses or resolves a conflict ([FRE-CONFLICT.HUMAN-01](../FRE/CONFLICT.HUMAN.md)).
- On a pull request that carries an agent's change, known from the co-authors its commits name ([ADR-ARCH.STORAGE-02](ARCH.STORAGE.md)), and that alters an accepted or implemented artifact, or sets a status to accepted, the check fails until a human user who may approve has approved the pull request. It reads the approvals through the code host's API. Those who may approve are listed in the project file or, where the service holds the project, hold a role that allows approving ([FRE-AGENT.APPROVALREPO-01](../FRE/AGENT.APPROVALREPO.md)).

**Context:** [HLR-CHECK.CI-01](../HLR/CHECK.CI.md) fails a change that brings in a blocking breach. Edits made outside reqman enter as change sets ([HLR-INTEROP.EXTERNAL-01](../HLR/INTEROP.EXTERNAL.md)); an agent's changes to what the project has agreed on wait for a human ([HLR-AGENT.APPROVAL-01](../HLR/AGENT.APPROVAL.md)); and only a human user settles a conflict ([HLR-CONFLICT.RECORD-01](../HLR/CONFLICT.RECORD.md)).

**Alternatives:**

- Checking the head alone: simpler, but a project could not adopt a rule before fixing every breach it already holds, and a change would fail for breaches it did not make.
- A check that calls the service: one place for every project's checks, but continuous integration would need a reachable service, which the bootstrap release does not provide.

**Consequences:** the check needs the base's history, so continuous integration fetches it; the check can keep the base's diagnostics by revision. The code hosts supported first are GitHub and GitLab, as for the predecessor's links to source code. Continuous integration must run the check again when a review is submitted, which both hosts allow.

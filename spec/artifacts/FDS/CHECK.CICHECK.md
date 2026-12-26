---
version: 3
status: draft
title: The CI check, base and head
relationships:
  satisfy:
  - ADR-CHECK.CI-02
  - REQ-SCOPE.VOLUME-01
  trace:
  - FDS-CHECK.PIPELINE-02
  - FDS-CODE.SCAN-04
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Continuous integration runs `reqman check` with the revisions of a change's base and head ([ADR-CHECK.CI-02](../ADR/CHECK.CI.md)). The command needs no service.

**Steps:**

1. Compare the running program's release with the one that the head's project file pins, and stop with an error that names both if they differ.
2. Read the base's state and citation index from the cache of continuous integration, keyed by the base's commit and the program's release, or compute them and keep them there.
3. Derive the head's state from the base's, reading again only the files of the specification that differ between the two revisions, and update the citation index, scanning again only the source files that differ.
4. Check the head ([FDS-CHECK.PIPELINE-02](CHECK.PIPELINE.md)), with the rules that compare the two revisions: an edit that reqman would have generated and that the change lacks, a next version or the update of a reference ([FRE-INTEROP.EXTVERSION-02](../FRE/INTEROP.EXTVERSION.md)); and, for a change whose commits name an agent as co-author, a record that it adds and that confirms, dismisses or resolves a conflict ([FRE-CONFLICT.HUMAN-01](../FRE/CONFLICT.HUMAN.md)), and, if it alters an accepted or implemented artifact or sets a status to accepted, the approval of the pull request, at its head, by an approver whom the project file lists, which the code host's API reports ([FRE-AGENT.APPROVALREPO-01](../FRE/AGENT.APPROVALREPO.md)).
5. Run the formal checks that the change touches ([FDS-FORMAL.RUN-02](FORMAL.RUN.md)).
6. Count as brought in the breaches of the head whose fingerprint the base's breaches do not hold, or hold fewer times. Where a breach of the base names an artifact to which the change gives its next version, or another key ([FDS-EDIT.RENAME-02](EDIT.RENAME.md)), compare it under the identifier that the artifact has in the head: the change has not made that breach.
7. Write the breaches brought in, with their places, as text and as SARIF; post the digest ([FDS-COLLAB.DIGEST-01](COLLAB.DIGEST.md)); and exit with a failure if one of the breaches is blocking ([FRE-CHECK.CIREPORT-01](../FRE/CHECK.CIREPORT.md)).

**Invariants:** steps 3 and 4 read only the files and lines that the change alters, and run the rules over the graph once, so the check's time grows with the size of the change and with the number of artifacts and relationships, which [REQ-SCOPE.VOLUME-01](../REQ/SCOPE.VOLUME.md) bounds. On a workstation, the same command, at the same release and with the same two revisions, gives the same result ([FRE-CHECK.LOCAL-01](../FRE/CHECK.LOCAL.md)).

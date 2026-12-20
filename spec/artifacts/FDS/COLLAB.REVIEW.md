---
version: 2
status: draft
title: Drafts, verdicts and approvals
relationships:
  satisfy:
  - ADR-COLLAB.CHANGESETS-01
  trace:
  - FDS-IMPACT.GENERATE-01
  - SDS-MODEL.STORE-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A change set is written as a draft, which records where each of its edits started, and is reviewed revision by revision ([ADR-COLLAB.CHANGESETS-01](../ADR/COLLAB.CHANGESETS.md)).

**Steps:**

1. Starting: the draft records the position of the log at which it starts, and each edit the version of the artifact, or the state of the section, from which it starts.
2. Editing: each edit of the author is stored with the draft, and the generated edits are computed again ([FDS-IMPACT.GENERATE-01](IMPACT.GENERATE.md)). The draft's revision is a SHA-256 digest of the author's edits and of the versions from which they start.
3. When a change set that touches an artifact or a section of the draft is accepted, the service computes the generated edits again, and marks for reconciliation each artifact and section that both alter.
4. Submitting makes the draft a change set that awaits review, with its digest ([FDS-COLLAB.DIGEST-01](COLLAB.DIGEST.md)).
5. A reviewer's verdict is stored on its own: an approval, which names the revision it approves; a request for changes, with its reasons; or a rejection, which ends the change set ([FRE-COLLAB.VERDICT-01](../FRE/COLLAB.VERDICT.md)). An approval counts only while the change set's revision is the one it names ([FRE-COLLAB.REAPPROVE-01](../FRE/COLLAB.REAPPROVE.md)).
6. Reconciliation shows each marked artifact or section three times: as it started, as the accepted change set left it, and as the draft leaves it. The author edits the draft's version, which then starts from the current one ([FRE-COLLAB.THREEWAY-01](../FRE/COLLAB.THREEWAY.md)).

In the bootstrap release, the draft is a branch of the user's clone, which submitting commits and pushes ([FDS-INTEROP.MAINLINE-02](INTEROP.MAINLINE.md)); its pull request takes the code host's review.

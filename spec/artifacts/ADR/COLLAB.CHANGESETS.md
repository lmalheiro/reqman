---
version: 1
status: draft
title: Change sets with base versions
relationships:
  satisfy:
  - FRE-COLLAB.VERDICT-01
  - FRE-COLLAB.REAPPROVE-01
  - FRE-COLLAB.THREEWAY-01
  - FRE-COLLAB.PERARTIFACT-01
  - FRE-VIEW.CHANGEBASE-01
  trace:
  - ADR-MODEL.LOG-02
coverage:
  satisfy:
  - FDS
---

**Decision:** where the service holds a specification, a change set being written is a draft in the store: its author's edits, the version of each artifact and the state of each section from which it started, and its generated edits ([ADR-IMPACT.PROPAGATE-01](IMPACT.PROPAGATE.md)). In a repository, a branch and its pull request play that part.

- A reviewer gives one of three verdicts: approval, a request for changes with its reasons, or rejection ([FRE-COLLAB.VERDICT-01](../FRE/COLLAB.VERDICT.md)).
- An approval names the revision of the change set that it approves, a digest of its edits. When the author changes the edits, the revision changes and earlier approvals lapse ([FRE-COLLAB.REAPPROVE-01](../FRE/COLLAB.REAPPROVE.md)).
- At acceptance, reqman compares, artifact by artifact and section by section, the versions that the change set started from with the current ones, and asks for reconciliation only where both have changed ([FRE-COLLAB.PERARTIFACT-01](../FRE/COLLAB.PERARTIFACT.md)). Reconciliation shows each such artifact as each change set left it, and as it was before both ([FRE-COLLAB.THREEWAY-01](../FRE/COLLAB.THREEWAY.md)).

**Context:** [HLR-COLLAB.REVIEW-01](../HLR/COLLAB.REVIEW.md) and [HLR-COLLAB.CONCURRENT-01](../HLR/COLLAB.CONCURRENT.md).

**Alternatives:**

- Locks on the artifacts being edited: nothing to reconcile, but an abandoned edit blocks everyone else, and agents edit many artifacts at once.
- One version for the whole specification, which any accepted change set moves: simple, but at the volume of agents nearly every change set would need reconciling.

**Consequences:** on a code host, approvals lapse where the host is set to dismiss stale approvals, and the CI check reads the host's state ([ADR-CHECK.CI-02](CHECK.CI.md)). Concurrent acceptance is among the first candidates for a TLA+ model ([the TLA+ appendix](../../sections/formal-verification-with-tla.md)).

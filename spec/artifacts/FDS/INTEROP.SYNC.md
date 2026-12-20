---
version: 2
status: draft
title: Keeping the two copies in step
relationships:
  satisfy:
  - ADR-INTEROP.SYNC-01
  - REQ-INTEROP.SYNCDELAY-01
  trace:
  - FDS-INTEROP.MAINLINE-02
  - FDS-COLLAB.ACCEPT-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

From the release after the bootstrap release, the service keeps a project's repository and its store in step, as a Git client of the repository ([ADR-INTEROP.SYNC-01](../ADR/INTEROP.SYNC.md)).

**Steps:**

1. Lease: one sync worker per project runs at a time, on the instance that holds the project's lease in the store, which it renews as a job runner renews a job's lease ([FDS-ARCH.JOBQUEUE-01](ARCH.JOBQUEUE.md)).
2. Inwards: when the code host reports a push to the main line, and at an interval that the operator sets, the worker fetches the main line. It takes each new commit that carries no change set's identifier written by reqman as a change set, as [FDS-INTEROP.MAINLINE-02](INTEROP.MAINLINE.md) describes, and accepts it as [FDS-COLLAB.ACCEPT-02](COLLAB.ACCEPT.md) does.
3. Clash: if such a commit alters an artifact or a section that a change set accepted in the service, and not yet pushed, also alters, the worker takes in neither and pushes neither, and opens their reconciliation ([FRE-INTEROP.SYNCCLASH-01](../FRE/INTEROP.SYNCCLASH.md)). If the two change one file in different artifacts or sections, the worker merges the texts of the file, as Git merges two branches.
4. Outwards: when a change set is accepted in the service, the worker writes each change set not yet pushed, in the order of acceptance, as one commit on the main line that it last fetched, holding the changed files and the files of the records written since the previous commit. The commit names the change set's author, its agents as co-authors, and the change set's identifier in a trailer. The worker then pushes, on the condition that the main line of the origin is still the one it fetched.
5. If the main line of the origin has moved, the push fails; the worker returns to step 2, and pushes after taking the new commits in ([FRE-INTEROP.SYNCORDER-01](../FRE/INTEROP.SYNCORDER.md)).

**Invariants:** the store records the last commit taken in and the last change set pushed. From them, reqman shows whether the two copies are in step, and lists the change sets waiting in each direction ([FRE-INTEROP.SYNCSTATE-01](../FRE/INTEROP.SYNCSTATE.md)). A change crosses at the first push or fetch after its acceptance; when the code host's report of a push is lost, the interval bounds the delay, and the operator sets it so that a change crosses within the *S* seconds of [REQ-INTEROP.SYNCDELAY-01](../REQ/INTEROP.SYNCDELAY.md).

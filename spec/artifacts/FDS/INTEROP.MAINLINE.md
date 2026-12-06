---
version: 2
status: draft
title: Change sets from the main line
relationships:
  satisfy:
  - ADR-ARCH.STORAGE-02
  - ADR-MODEL.LOG-01
  - REQ-ARCH.COMMIT-01
  trace:
  - SDS-ARCH.WORKSTATION-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

In the bootstrap release, the repository's main line is the log: the service on the workstation takes each step of the main line that reaches the repository's origin as one accepted change set ([ADR-ARCH.STORAGE-02](../ADR/ARCH.STORAGE.md), [ADR-MODEL.LOG-01](../ADR/MODEL.LOG.md)).

**Steps:**

1. Submitting through the service: a draft is a branch of the user's clone, which the service creates from the main line, and to whose working tree it writes the author's edits and the generated ones, all of them or none ([FRE-COLLAB.ATOMIC-01](../FRE/COLLAB.ATOMIC.md)). Submitting commits them, with the user as author and, for an agent's draft, the agent as co-author, under the name and the version that it declares and an address that the project file lists among the agents'. The service then pushes the branch, and the user opens its pull request on the code host.
2. The service fetches the main line from the clone's origin when the user opens the project, every minute while it is open, and whenever the user asks.
3. It walks the main line's first parents, from the last commit it took to the one fetched. Each commit on that walk is one change set: the merge of a pull request, a squashed merge, or a commit made on the main line itself. Its edits are the differences in the specification's directory between the commit's first parent and the commit.
4. The change set's authors are the authors of the commits it brings in. Each author or co-author whose address the project file lists among the agents' makes it an agent's change set, on behalf of its other authors or, if it has none, of the author of its commit on the main line ([HLR-AGENT.PROVENANCE-01](../HLR/AGENT.PROVENANCE.md)). Its description is the commit's message, its submission time that of its earliest commit, and its acceptance time that of the commit on the main line.
5. The service reads the change set's new states and checks them. It records in its store, as derived data, the change set, the commit it came from and the version of each artifact it produced, and sends the event of an accepted change set.

**Invariants:**

- A commit that has not reached the main line of the origin is not a change set, so a change set is accepted only once the repository holds it ([REQ-ARCH.COMMIT-01](../REQ/ARCH.COMMIT.md)).
- The code host must protect the main line from rewriting, and from any change whose check has not passed ([FDS-CHECK.CICHECK-02](CHECK.CICHECK.md)), so that the main line holds only change sets that reqman accepted as a whole. IF the last commit that the service took is no longer on the main line, THEN the service builds its index again from the main line, and tells the user.
- A change set that its check rejects never reaches the main line. Its record is its pull request on the code host: its author, its description and the time it was opened, with the failed run of the check and the time of that run.
- An earlier version of an artifact is read from the commit that produced it, which the store's index names ([FRE-MODEL.PAST-01](../FRE/MODEL.PAST.md)).
- The index of change sets can be built again from the history of the main line alone.

---
version: 1
status: draft
title: One digest for client and PR
relationships:
  satisfy:
  - FRE-COLLAB.DIGESTPR-01
  - FRE-COLLAB.DIGESTORDER-01
  - FRE-AGENT.APPROVALFOCUS-01
  trace:
  - ADR-MODEL.DIFF-02
  - ADR-CHECK.CI-02
coverage:
  satisfy:
  - FDS
---

**Decision:** the core library computes a change set's digest from the state it starts from and its edits: each artifact that it adds, alters or removes, with its differences ([ADR-MODEL.DIFF-02](MODEL.DIFF.md)), the breaches that it brings in, and the dependents that it would make suspect.

- Artifacts come in an order in which each follows the targets of its relationships that the change set also holds, ties broken by identifier; a cycle, which the checks report, is broken at the relationship that closes it ([FRE-COLLAB.DIGESTORDER-01](../FRE/COLLAB.DIGESTORDER.md)).
- Each artifact that needs a human user's approval is flagged with the reason: an accepted or implemented artifact altered, or a status set to accepted ([FRE-AGENT.APPROVALFOCUS-01](../FRE/AGENT.APPROVALFOCUS.md)).
- The clients render the digest. On a pull request, the CI check posts it as a comment, which it updates as the pull request changes ([FRE-COLLAB.DIGESTPR-01](../FRE/COLLAB.DIGESTPR.md)).

**Context:** [HLR-COLLAB.DIGEST-01](../HLR/COLLAB.DIGEST.md) presents a change set artifact by artifact, so that review keeps pace with agents ([HLR-SCOPE.RAC-01](../HLR/SCOPE.RAC.md)).

**Alternatives:**

- The code host's own review of files: familiar, but by file and line, the volume that people cannot read.
- A digest computed by each client: no comment to post, but reviewers on the code host would not see it.

**Consequences:** a digest grows with its change set; on a large pull request, the comment holds a summary, and links to the whole digest in a client.

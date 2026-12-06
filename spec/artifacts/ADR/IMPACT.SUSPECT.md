---
version: 2
status: draft
title: Suspect marks derived, not stored
relationships:
  satisfy:
  - FRE-IMPACT.MARK-02
  - FRE-IMPACT.REVIEWREC-01
  - FRE-IMPACT.PROPOSE-01
  - FRE-IMPACT.PROPOSED-01
  - FRE-AGENT.REVIEWQUEUE-01
  - FRE-AGENT.REVIEWBATCH-01
  - FRE-MODULE.UPSUSPECT-01
  trace:
  - ADR-MODEL.LOG-01
  - ADR-MODEL.RECORDS-01
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman writes no suspect mark: it derives the marks from the log ([ADR-MODEL.LOG-01](MODEL.LOG.md)) and the reviews ([ADR-MODEL.RECORDS-01](MODEL.RECORDS.md)).

- Each accepted alteration of an artifact, its removal or deprecation included ([FRE-IMPACT.REMOVAL-02](../FRE/IMPACT.REMOVAL.md)), makes suspect each artifact that then depended on it directly, or was in conflict with it, as the impact counts them ([ADR-IMPACT.GRAPH-01](IMPACT.GRAPH.md)). The mark holds what the log records of the alteration: the altered artifact, its versions before and after, and the change set that altered it ([FRE-IMPACT.MARK-02](../FRE/IMPACT.MARK.md)).
- A review is a record that names the dependent, the alteration it answers, the reviewer and the time, and either the verdict that the dependent still holds or the change set that revises it ([FRE-IMPACT.REVIEWREC-01](../FRE/IMPACT.REVIEWREC.md)). A review clears the mark of the alteration it answers and every earlier mark on the dependent, so that a mark lasts until the dependent's next review ([FRE-IMPACT.MARK-02](../FRE/IMPACT.MARK.md)).
- A change set may name the marks that it answers. reqman shows it with each suspect artifact it answers, naming the alteration ([FRE-IMPACT.PROPOSE-01](../FRE/IMPACT.PROPOSE.md)). When the change set is accepted, the same transaction records, for each mark it answers, a review that revises the artifact with that change set ([FRE-IMPACT.PROPOSED-01](../FRE/IMPACT.PROPOSED.md)).
- An agent's review of an accepted or implemented artifact is recorded as waiting, and counts once a human user's approval follows it ([HLR-AGENT.REVIEW-01](../HLR/AGENT.REVIEW.md)). reqman lists the waiting reviews, each with its artifact, the alteration and the agent's verdict ([FRE-AGENT.REVIEWQUEUE-01](../FRE/AGENT.REVIEWQUEUE.md)). A human user approves or rejects several at once, in one transaction ([FRE-AGENT.REVIEWBATCH-01](../FRE/AGENT.REVIEWBATCH.md)).
- When the change set that moves a dependency to another release is accepted, each alteration, deprecation or removal of an interface artifact between the two releases counts as an alteration accepted with it, so that the artifacts the move lists become suspect ([FRE-MODULE.UPSUSPECT-01](../FRE/MODULE.UPSUSPECT.md)).

**Context:** [HLR-IMPACT.SUSPECT-01](../HLR/IMPACT.SUSPECT.md) marks the direct dependents of an altered artifact until a review; [HLR-IMPACT.PROPOSAL-01](../HLR/IMPACT.PROPOSAL.md), [HLR-AGENT.REVIEW-01](../HLR/AGENT.REVIEW.md) and [HLR-MODULE.UPGRADE-01](../HLR/MODULE.UPGRADE.md) add revisions by agents, human consent, and the upgrade of a dependency.

**Alternatives:**

- Marks written when a change set is accepted: simple to read, but in the bootstrap release change sets are accepted on the code host, where reqman writes nothing, and written marks could disagree with the reviews.
- A fingerprint of the target stored with each relationship, as Doorstop does ([the requirements-as-code appendix](../../sections/requirements-as-code.md)): each review would edit the dependent's file, a change of text where the text does not change.

**Consequences:** the service keeps the open marks in an index, which it updates with each accepted change set and each review, and can rebuild from the log and the records. Marks and reviews are among the first candidates for a TLA+ model ([the TLA+ appendix](../../sections/formal-verification-with-tla.md)).

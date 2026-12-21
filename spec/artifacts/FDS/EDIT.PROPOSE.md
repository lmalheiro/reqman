---
version: 2
status: draft
title: Proposing from habits
relationships:
  satisfy:
  - ADR-EDIT.PROPOSE-01
  trace:
  - SDS-EDIT.CLIENTINDEX-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The client computes what it proposes for a new artifact or relationship from its index of the specification ([ADR-EDIT.PROPOSE-01](../ADR/EDIT.PROPOSE.md)).

**Steps:**

1. Two artifacts are joined: count the relationships between their two types in each direction. Take the direction with more of them, and in it the kind that occurs most. Without an example, the first artifact points at the second, with the kind that its type uses most.
2. If the relationship exists already, say so, and display the artifact that holds it. Otherwise, open that artifact for editing, with the relationship added, and its row in view.
3. An artifact starts another one: offer the types and the kinds that most often point at artifacts of its type, the most frequent first. From an unmet obligation, take the type and the kind that it asks for and, if it names an artifact, that one's SUBID.
4. Fill in the new artifact: the relationship; the SUBID of the artifact that it points at if its own type has none of that name, and otherwise the domain alone; the stereotype of its type; the first status; the set of obligations that occurs most among the artifacts of its type that are not deprecated; and, as its place, the one after the last artifact of its type and domain, or else the end of the section that holds the last one of its type. Where the specification has none of its type, there is neither, and the form asks for the place ([FRE-EDIT.NOPLACE-01](../FRE/EDIT.NOPLACE.md)). The place follows the type and the domain that the author gives, until they choose it themselves.
5. Open the proposal as an unsaved edit. Nothing is written before the author saves it.

**Invariants:** the same specification gives the same proposals.

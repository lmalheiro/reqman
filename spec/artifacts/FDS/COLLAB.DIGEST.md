---
version: 1
status: draft
title: Building and posting a digest
relationships:
  satisfy:
  - ADR-COLLAB.DIGEST-01
  trace:
  - FDS-MODEL.WORDDIFF-02
  - FDS-CHECK.CICHECK-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The core library computes a change set's digest; the clients render it, and the CI check posts it on the pull request ([ADR-COLLAB.DIGEST-01](../ADR/COLLAB.DIGEST.md)).

**Steps:**

1. Take the artifacts that the change set adds, alters or removes, each with its differences ([FDS-MODEL.WORDDIFF-02](MODEL.WORDDIFF.md)), the breaches it brings in, and the dependents it would make suspect ([FDS-IMPACT.TRAVERSE-01](IMPACT.TRAVERSE.md), at depth 1).
2. Order them: take, again and again, among the artifacts left, those whose relationships target none of the artifacts left, the smallest identifier first. When each artifact left targets another, a cycle remains: take its smallest identifier, setting aside the relationship that closes the cycle ([FRE-COLLAB.DIGESTORDER-01](../FRE/COLLAB.DIGESTORDER.md)).
3. Flag each artifact that needs a human user's approval, with the reason: an accepted or implemented artifact altered, or a status set to accepted ([FRE-AGENT.APPROVALFOCUS-01](../FRE/AGENT.APPROVALFOCUS.md)).
4. On a pull request, the CI check renders the digest as Markdown, and writes it in the pull request's comment that carries reqman's hidden marker: it creates the comment at the first run, and replaces its text at each later run ([FRE-COLLAB.DIGESTPR-01](../FRE/COLLAB.DIGESTPR.md)).

**Failures:** a digest longer than the code host allows in a comment is posted as its summary: the numbers of artifacts added, altered and removed, the flagged artifacts, and the breaches, with the whole digest attached to the run of continuous integration.

---
version: 1
status: draft
title: The digest of a change set
relationships:
  verify:
  - FRE-COLLAB.DIGESTORDER-01
  - FRE-COLLAB.DIGESTPARTS-01
  - FRE-COLLAB.DIGESTPR-01
  - FDS-COLLAB.DIGEST-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; surfaces, for the CI check, with a code host in the fixtures.

**Setup:** a change set that adds an HLR, two FREs that derive from it, an ADR that satisfies both, and an SDS that satisfies the ADR, in shuffled order; and alters an accepted artifact's status and relationships.

**Steps:**

1. Compute the digest. Expect the HLR, then the two FREs, the smaller identifier first, then the ADR, then the SDS ([FRE-COLLAB.DIGESTORDER-01](../FRE/COLLAB.DIGESTORDER.md)).
2. Add relationships that close a cycle among three artifacts of the change set. Expect the smallest identifier of the cycle first ([FDS-COLLAB.DIGEST-01](../FDS/COLLAB.DIGEST.md)).
3. Expect each artifact with its differences, the breaches the change set brings into it and the dependents it would make suspect, and the altered artifact's changes of status and relationships apart from those of its text ([FRE-COLLAB.DIGESTPARTS-01](../FRE/COLLAB.DIGESTPARTS.md), [FDS-COLLAB.DIGEST-01](../FDS/COLLAB.DIGEST.md)).
4. Run the CI check of a pull request twice. Expect one comment with reqman's hidden marker, created by the first run and replaced by the second, holding the digest ([FRE-COLLAB.DIGESTPR-01](../FRE/COLLAB.DIGESTPR.md)).
5. Run it on a pull request whose digest exceeds the code host's limit. Expect the summary in the comment, and the whole digest attached to the run ([FDS-COLLAB.DIGEST-01](../FDS/COLLAB.DIGEST.md)).

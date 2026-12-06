---
version: 1
status: draft
title: Generated edits of a change set
relationships:
  verify:
  - FRE-IMPACT.REFSHOWN-01
  - FRE-IMPACT.REFPAST-01
  - FRE-IMPACT.COPYVER-01
  - FRE-IMPACT.COPYLOCK-01
  - FDS-IMPACT.GENERATE-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; API.

**Setup:** an artifact A at version 03, which B targets with a relationship, C cites in a link of its body, and a section cites in its prose; a master M with copies K and L; and a release that holds them all.

**Steps:**

1. Alter A's body twice in one change set. Expect A at version 04, once, and the relationship, the link and the prose rewritten to cite version 04, without a new version of B, C or the section ([FDS-IMPACT.GENERATE-01](../FDS/IMPACT.GENERATE.md)).
2. Read the change set. Expect the rewritten references shown apart from the author's edits, as reqman's ([FRE-IMPACT.REFSHOWN-01](../FRE/IMPACT.REFSHOWN.md)).
3. While the change set is under review, accept another that gives D a new version, where the change set adds a reference to D. Expect the reference rewritten, and shown as reqman's ([FRE-IMPACT.REFSHOWN-01](../FRE/IMPACT.REFSHOWN.md), [FDS-IMPACT.GENERATE-01](../FDS/IMPACT.GENERATE.md)).
4. Accept the change set. Expect the earlier versions of B and C, the earlier state of the section, and the release to cite A at version 03 still ([FRE-IMPACT.REFPAST-01](../FRE/IMPACT.REFPAST.md)).
5. Alter M's body. Expect K and L to take M's title and body and each its next version, within the same change set ([FRE-IMPACT.COPYVER-01](../FRE/IMPACT.COPYVER.md)).
6. Alter K's body alone. Expect the change set rejected ([FRE-IMPACT.COPYLOCK-01](../FRE/IMPACT.COPYLOCK.md)).
7. Run `reqman fix` on a working copy that holds the edits of step 1. Expect the files that the service writes for the same change set ([FDS-IMPACT.GENERATE-01](../FDS/IMPACT.GENERATE.md)).

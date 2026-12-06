---
version: 1
status: draft
title: Code releases and their spec
relationships:
  verify:
  - FRE-MODULE.TRACKLIST-01
  - FRE-MODULE.CATCHUP-01
  - FRE-MODULE.UNTRACKEDRULE-01
  - FDS-MODULE.RELEASE-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; surfaces, with the system's repository.

**Setup:** the system's code released as 5.2, tracking release 1.0 of its specification, and as 5.3, tracking 2.0; and releases 2.1 and 2.2 of the specification, which add, alter, deprecate and remove artifacts.

**Steps:**

1. List the code's releases. Expect 5.2 with 1.0 and 5.3 with 2.0 ([FRE-MODULE.TRACKLIST-01](../FRE/MODULE.TRACKLIST.md)).
2. Select 5.3. Expect the artifacts that 2.1 and 2.2 add, alter, deprecate or remove ([FRE-MODULE.CATCHUP-01](../FRE/MODULE.CATCHUP.md), [FDS-MODULE.RELEASE-01](../FDS/MODULE.RELEASE.md)).
3. Release the code as 5.4 with a lock file that tracks a release of the specification tagged after it. Expect the breach of the default rule reported, and the change blocked ([FRE-MODULE.UNTRACKEDRULE-01](../FRE/MODULE.UNTRACKEDRULE.md)).

---
version: 1
status: draft
title: Moving a dependency
relationships:
  verify:
  - FRE-MODULE.UPREFS-01
  - FRE-MODULE.UPREMOVED-01
  - FRE-MODULE.UPSUSPECT-01
coverage:
  satisfy:
  - IMP
---

**Method:** API.

**Setup:** as for [TC-MODULE.UPGRADE-01](MODULE.UPGRADE.md), the altered interface artifact being at version 02 in 3.1 and 03 in 3.2.

**Steps:**

1. Prepare the change set that moves the dependency to 3.2. Expect each reference to the altered artifact updated to version 03 within it ([FRE-MODULE.UPREFS-01](../FRE/MODULE.UPREFS.md)).
2. Request its acceptance. Expect it kept unaccepted while the system references the removed artifact ([FRE-MODULE.UPREMOVED-01](../FRE/MODULE.UPREMOVED.md)).
3. Remove those references and accept it. Expect each artifact that the move lists marked suspect ([FRE-MODULE.UPSUSPECT-01](../FRE/MODULE.UPSUSPECT.md)).

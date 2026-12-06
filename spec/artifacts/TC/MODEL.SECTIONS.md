---
version: 1
status: draft
title: Sections and where artifacts sit
relationships:
  verify:
  - FRE-MODEL.SECTIONS-01
  - FRE-MODEL.PLACE-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; crate tests of the core library.

**Steps:**

1. Create sections nested three deep, set their order, and place prose and artifacts in each in a set order. Expect the sections, their prose and their artifacts read back in those orders ([FRE-MODEL.SECTIONS-01](../FRE/MODEL.SECTIONS.md)).
2. Move a section, and an artifact, to another parent section. Expect each listed once, in its new place, and the files of the two sections the only ones altered ([FRE-MODEL.SECTIONS-01](../FRE/MODEL.SECTIONS.md)).
3. Submit a change set that lists an artifact in a second section. Expect it rejected ([FRE-MODEL.PLACE-01](../FRE/MODEL.PLACE.md)).
4. Commit section files that list one artifact in two sections, and others that list an artifact in none. Expect the checks to report both artifacts ([FRE-MODEL.PLACE-01](../FRE/MODEL.PLACE.md)).

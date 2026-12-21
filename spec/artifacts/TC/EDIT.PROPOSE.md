---
version: 2
status: draft
title: Proposals and effects of an edit
relationships:
  verify:
  - FRE-EDIT.ONGRAPH-01
  - FRE-EDIT.STARTED-02
  - FRE-EDIT.EFFECT-01
  - FDS-EDIT.PROPOSE-02
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the front end; client, for the line drawn on the graph; API, for the effects.

**Steps:**

1. In a specification whose designs satisfy its requirements, join a requirement and a design, in either order. Expect the design proposed as the source of a satisfy relationship ([FRE-EDIT.ONGRAPH-01](../FRE/EDIT.ONGRAPH.md)).
2. Join two artifacts that are joined that way already. Expect no second relationship, and a message that says so ([FDS-EDIT.PROPOSE-02](../FDS/EDIT.PROPOSE.md)).
3. Start an artifact from an obligation that names a type, from one that names an artifact, and from a type chosen among those offered. Expect the type, the relationship, the SUBID, the obligations and the place that the design gives ([FRE-EDIT.STARTED-02](../FRE/EDIT.STARTED.md), [FDS-EDIT.PROPOSE-02](../FDS/EDIT.PROPOSE.md)).
4. Start one where an artifact of its type has the SUBID already. Expect the domain alone ([FDS-EDIT.PROPOSE-02](../FDS/EDIT.PROPOSE.md)).
5. Alter the body of an artifact to which two others refer, in two files, so that the edit settles one breach and brings in another. Expect the next version, two references in two files, one breach settled and one brought in, all before the edit is saved ([FRE-EDIT.EFFECT-01](../FRE/EDIT.EFFECT.md)).
6. Start an artifact of a type that the specification has none of. Expect neither obligations nor a place ([FRE-EDIT.STARTED-02](../FRE/EDIT.STARTED.md)). Give another new artifact the type and the domain of artifacts of another section. Expect its place after the last of them. Choose its place, change its type, and expect the place to stay ([FDS-EDIT.PROPOSE-02](../FDS/EDIT.PROPOSE.md)).

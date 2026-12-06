---
version: 2
status: draft
title: Relationships and obligations
relationships:
  verify:
  - FRE-MODEL.DANGLING-02
  - FRE-MODEL.MUTUAL-01
  - FRE-MODEL.MET-01
  - FRE-MODEL.MEETABLE-02
coverage:
  satisfy:
  - IMP
---

**Method:** API; crate tests of the core library.

**Setup:** the sample project, which depends on a release of another project with one artifact in its public interface and one outside it.

**Steps:**

1. Submit change sets that add relationships to an identifier that no artifact has, to the other project's interface artifact, and to its other artifact. Expect the second accepted, and the first and third rejected ([FRE-MODEL.DANGLING-02](../FRE/MODEL.DANGLING.md)).
2. Submit a change set that removes an artifact that a relationship of another artifact targets, and one that removes an artifact to which a narrative section refers. Expect each rejected, naming the relationship or the reference, and each accepted once it removes those too ([FRE-MODEL.DANGLING-02](../FRE/MODEL.DANGLING.md)).
3. Record in artifact A a conflict with artifact B. Expect the conflict among the relationships of both A and B ([FRE-MODEL.MUTUAL-01](../FRE/MODEL.MUTUAL.md)).
4. Give an artifact the obligation to be verified by a TC. Expect it unmet with a trace from a TC, met with a verify from a TC, and unmet again once that TC is deprecated ([FRE-MODEL.MET-01](../FRE/MODEL.MET.md)).
5. Give an artifact the obligation to be satisfied by one named ADR. Expect it unmet when another ADR satisfies the artifact, and met when the named one does ([FRE-MODEL.MET-01](../FRE/MODEL.MET.md)).
6. Submit change sets that declare an obligation whose kind is `implements`, and one whose type the project does not declare. Expect each rejected ([FRE-MODEL.MEETABLE-02](../FRE/MODEL.MEETABLE.md)).

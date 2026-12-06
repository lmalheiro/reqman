---
version: 1
status: draft
title: References only via interfaces
coverage:
  deriveReqt:
  - FRE-MODULE.WHY-01: "Specify what the rejection says: the reference, the release it names, and whether the artifact lies outside that release's interface or is absent from the release."
---

IF a change set adds a reference to an artifact of another project that is not in the public interface of a release on which the referencing project depends, THEN reqman shall reject the change set.

*Rationale:* the public interface is a contract. Outside it, a project may change its specification without breaking the projects that depend on it.

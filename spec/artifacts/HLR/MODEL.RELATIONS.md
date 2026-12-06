---
version: 1
status: draft
title: Typed relationships
coverage:
  deriveReqt:
  - FRE-MODEL.DANGLING-02: "Settle what a relationship may point at: an artifact of the project, or one in the public interface of a release the project depends on; a relationship to anything else is refused."
  - FRE-MODEL.MUTUAL-01: "Settle what relating both artifacts alike means for a conflict: it appears among the relationships of each artifact, whichever of them records it."
---

reqman shall record each relationship between two artifacts as one of the kinds deriveReqt, refine, satisfy, verify, trace, copy and conflict, directed from a source to a target, except a conflict, which relates both artifacts alike.

The meaning of each kind is that of the Refinement Model in the Introduction.

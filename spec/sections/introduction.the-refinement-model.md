---
title: The Refinement Model
---

Every element of a specification is an *artifact*: an identified, typed, statused unit with a title and a body. Artifacts are related by typed, directed relationships, and each declares what it expects further down the chain. The model takes its inspiration from SysML<sup>®</sup> requirement diagrams without following them strictly.

**Artifact types.** [The table of requirement stereotypes](introduction.the-refinement-model.md) lists the types this document uses, in the order a need is refined. A high-level requirement (HLR) states a stakeholder need without committing to a solution. Use cases (UC) refine it into behaviour; base and functional requirements (REQ, FRE) derive from it, still solution-neutral. Architecture decisions (ADR) choose among alternatives to satisfy them; structural and functional designs (SDS, FDS) realise the decisions. Test cases (TC) verify that requirements, decisions and designs hold, and implementations (IMP) are the markers in the source code that satisfy them. TC and IMP end the chain: they are *terminal*.

```latex
\includereqstereotypes
```

**Relationships.** A relationship is written in its source artifact and points at its target. [The table of relationship kinds](introduction.the-refinement-model.md) gives each kind, with the roles that it joins unless a project sets others ([FRE-CHECK.SETTINGS-01](../artifacts/FRE/CHECK.SETTINGS.md)). A design that realises a decision may satisfy it, as the designs of this document do, or refine it. The two say the same, so a project may settle on one of them and have its rules refuse the other.

| Relationship | From source to target | Meaning |
| --- | --- | --- |
| deriveReqt | requirement to the more abstract requirement or decision it derives from | The source adds detail or constraint to the target. |
| refine | use case or other element to a requirement; decision to a broader decision; design to the decision or the design that it works out | The source works the target out in more detail. |
| satisfy | decision, design or implementation to a requirement; design or implementation to a decision; implementation to a design or a test case | The source fulfils the target. |
| verify | test case to an artifact | The source shows that the target holds. |
| trace | any artifact to any artifact | A dependency no other kind describes. |
| copy | copy to master | The source repeats the target's text verbatim. |
| conflict | between two artifacts | The two impose incompatible obligations, pending a resolution. |

*Table: Relationship kinds.*

**Coverage obligations.** Each artifact that is not terminal declares the downstream coverage it needs: a kind of relationship from a type of artifact (“a use case must refine me”), a relationship from one specific artifact, named before it exists, with a note of what it must specify, or a terminal marker, with the reason no further coverage is needed. The Traceability Analysis chapter lists the obligations still unmet.

**Versions.** An identifier has the form `TYPE-SUBID-VERSION`: [HLR-MODEL.VERSION-01](../artifacts/HLR/MODEL.VERSION.md) is version 01 of a high-level requirement in the MODEL domain. When a change alters an artifact's title or body, the artifact takes its next version, once per change, and every reference follows. A change of status alone does not count.

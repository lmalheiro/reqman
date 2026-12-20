---
title: For reqman
---

**Verifying reqman.** A TLA+ model pays first where reqman is most exposed to concurrency and failure:

- change sets accepted while others are under way ([HLR-COLLAB.CONCURRENT-01](../artifacts/HLR/COLLAB.CONCURRENT.md), [HLR-COLLAB.STALE-01](../artifacts/HLR/COLLAB.STALE.md));
- suspect marks, and the reviews that clear them ([HLR-IMPACT.SUSPECT-01](../artifacts/HLR/IMPACT.SUSPECT.md), [HLR-AGENT.REVIEW-01](../artifacts/HLR/AGENT.REVIEW.md));
- the two copies of a specification, kept in step ([HLR-INTEROP.SYNC-01](../artifacts/HLR/INTEROP.SYNC.md));
- service instances that fail without losing an accepted change set ([HLR-ARCH.FAULT-01](../artifacts/HLR/ARCH.FAULT.md), [HLR-ARCH.DURABLE-01](../artifacts/HLR/ARCH.DURABLE.md)).

Such models are the formal-verification models that [HLR-ARCH.RUST-01](../artifacts/HLR/ARCH.RUST.md) exempts from Rust. Checked before the Rust is written, they find design errors while those are still cheap to fix, and trace validation could later hold the implementation to them. A model checker written in Rust, such as everystate, could run them in reqman's own continuous integration.

**TLA+ in the specifications reqman holds.** A functional design (FDS) could carry a TLA+ model whose invariants and temporal properties state formally what requirements state in prose, and whose model check verifies them by analysis. A parameter ([HLR-MODEL.PARAMETER-01](../artifacts/HLR/MODEL.PARAMETER.md)) would then be a constant that the model check sets. The state diagram tla-diagram draws comes from the checked model, where the one of [HLR-CODE.STATE-01](../artifacts/HLR/CODE.STATE.md) comes from the code: side by side, they let a reader compare the machine the design specifies with the machine the code makes. And a Mermaid diagram is text that lives in the repository and renders on its host, as requirements as code wants ([the requirements-as-code appendix](requirements-as-code.md)).

**What this asks of reqman.** The stakeholder has decided that reqman holds formal models among the artifacts of a specification, in a release after the bootstrap one ([HLR-FORMAL.ARTIFACT-01](../artifacts/HLR/FORMAL.ARTIFACT.md)). It links their properties to the requirements they formalise ([HLR-FORMAL.TRACE-01](../artifacts/HLR/FORMAL.TRACE.md)), checks them in continuous integration ([HLR-FORMAL.CHECK-01](../artifacts/HLR/FORMAL.CHECK.md)), and draws state diagrams from them ([HLR-FORMAL.DIAGRAM-01](../artifacts/HLR/FORMAL.DIAGRAM.md)). Which formal languages come first is for a decision to settle (ADR-FORMAL.LANGUAGES-02). TLA+ could come as an extension of the kind [HLR-CODE.LANGUAGES-01](../artifacts/HLR/CODE.LANGUAGES.md) allows, which reads the modules in the repository as it reads source code, and a model checker with a WebAssembly build could run in the service, in continuous integration, or in a browser.

**Limits.** A model check covers a finite instance, three change sets and two service instances say, not every size; beyond it lies proof, at a much greater cost. And a model is a second description of the system, which drifts from the code unless something, such as trace validation, holds the two together. Proofs about the Rust code itself ([the Charon and Aeneas appendix](rust-verification-with-charon-and-aeneas.md)) do not drift, since their model is generated from the code and a change that breaks a proof fails its check; but they reach only sequential code.

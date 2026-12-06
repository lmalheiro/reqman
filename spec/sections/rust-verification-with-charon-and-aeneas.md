---
title: Rust Verification with Charon and Aeneas
---

Charon and Aeneas are two open-source tools from one project, which together let a person, or an agent, prove properties of Rust code. Charon extracts what the Rust compiler knows about a crate into a file that other tools can read. Aeneas translates that file into a model of the code, made of pure functions, in a proof assistant such as Lean, where proofs about the model are written and checked. Where TLA+ checks a model of a design ([the TLA+ appendix](formal-verification-with-tla.md)), these tools prove properties of the code itself. This appendix describes both, and one industrial use of them: the verification of cryptographic code in Microsoft's SymCrypt library. It is background for how reqman's own Rust code may be verified ([HLR-ARCH.RUST-01](../artifacts/HLR/ARCH.RUST.md)), for how reqman may read Rust code for its views ([HLR-CODE.RUST-01](../artifacts/HLR/CODE.RUST.md)), and for how reqman may hold and trace proofs among the artifacts of a specification ([HLR-FORMAL.ARTIFACT-01](../artifacts/HLR/FORMAL.ARTIFACT.md)); it decides nothing.

[Charon](rust-verification-with-charon-and-aeneas.charon.md)

[Aeneas](rust-verification-with-charon-and-aeneas.aeneas.md)

[SymCrypt](rust-verification-with-charon-and-aeneas.symcrypt.md)

[For reqman](rust-verification-with-charon-and-aeneas.for-reqman.md)

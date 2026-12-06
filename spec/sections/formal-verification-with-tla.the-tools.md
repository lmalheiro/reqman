---
title: The Tools
---

[The table of TLA+ tools](formal-verification-with-tla.the-tools.md) lists the three classic tools, and the two newer ones this appendix was asked about.

| Tool | What it does |
| --- | --- |
| TLC | The reference model checker, written in Java. It explores every reachable state of a finite instance of a specification, whose constants a configuration file sets, and reports a behaviour that breaks a property as a trace from an initial state. |
| Apalache | A symbolic model checker, which hands the checking to an SMT solver. It is strongest on inductive invariants, which take a single step to check. |
| TLAPS | The TLA+ Proof System: machine-checked proofs of properties beyond any finite instance, at the price of writing the proofs. |
| everystate | A model checker written in Rust, with a WebAssembly build for JavaScript runtimes. It reads TLA+ specifications and TLC configuration files, needs no Java, and reports in TLC's format. It takes TLC as its reference, is tested against the TLA+ example specifications and TLC's own tests, and does not check proofs. MIT licence. |
| tla-diagram | A command-line tool, written in TypeScript for the Bun runtime, that draws state diagrams from a model-checked state graph (described below). Apache 2.0 licence. |

*Table: TLA+ tools.*

Research has also begun to hold implementations to their specifications. Trace validation checks a recorded run of the implementation against the specification, with the model checker, so that the code answers to the model that was verified.

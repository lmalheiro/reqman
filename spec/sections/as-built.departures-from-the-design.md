---
title: Departures from the Design
---

Much of the design has no code yet: the Traceability Analysis lists it. The table below lists what the program does already, and does in another way than the design. Each entry is either work that is left to do, or a design to reconsider.

| Design | What it says | What the program does |
| --- | --- | --- |
| [ADR-ARCH.CLIENTS-01](../artifacts/ADR/ARCH.CLIENTS.md), [SDS-ARCH.CLIENT-01](../artifacts/SDS/ARCH.CLIENT.md) | The desktop client is a window of its own, in a Tauri shell. | The editor opens in the user's browser. |
| [ADR-ARCH.TIERS-01](../artifacts/ADR/ARCH.TIERS.md), [SDS-ARCH.WORKSTATION-03](../artifacts/SDS/ARCH.WORKSTATION.md) | A service keeps its work in a store, tells its clients of events, and runs jobs. | The editor is a program of its own for one specification, which it holds in memory. It has no store and no jobs, and its page asks every two seconds whether anything is new. |
| [SDS-ARCH.CRATES-02](../artifacts/SDS/ARCH.CRATES.md) | Crates for the store, the service, the shell, the model of code and the build. The client of the API is generated from its description. | None of these crates exists. `reqman-import`, `reqman-ops` and `reqman-editor` do, and `reqman-api` is written by hand. |
| [ADR-INTEROP.FORMAT-03](../artifacts/ADR/INTEROP.FORMAT.md) | Everything reads the LaTeX sources. | The editor does. The commands and the agents' server read `spec/`, a copy in Markdown that `reqman import` writes; with `--force`, it takes away what the sources no longer hold. |
| [ADR-AGENT.PROTOCOL-01](../artifacts/ADR/AGENT.PROTOCOL.md), [SDS-AGENT.SURFACES-01](../artifacts/SDS/AGENT.SURFACES.md) | Commands and tools are made from the description of an HTTP API, and call it. | They are written by hand, and call the library of operations. |
| [FDS-INTEROP.MAINLINE-02](../artifacts/FDS/INTEROP.MAINLINE.md) | The service commits an edit to a branch of its author's, and pushes it. | The editor writes the files of the working copy. The user commits them. |
| [ADR-EDIT.EDITOR-02](../artifacts/ADR/EDIT.EDITOR.md), [FDS-EDIT.VALIDATE-03](../artifacts/FDS/EDIT.VALIDATE.md) | The client checks an edit itself, with the core library, on the artifacts around it. | The program checks it, on the whole specification. |
| [SDS-EDIT.CLIENTINDEX-03](../artifacts/SDS/EDIT.CLIENTINDEX.md) | The index in the client holds no bodies. | It holds the text of each, to search in. |
| [ADR-VIEW.GRAPH-01](../artifacts/ADR/VIEW.GRAPH.md), [SDS-VIEW.SCENE-01](../artifacts/SDS/VIEW.SCENE.md), [FDS-VIEW.DRAW-01](../artifacts/FDS/VIEW.DRAW.md) | WebGL2 draws the graph, and a web worker lays it out. | A two-dimensional canvas draws it, and the page lays it out itself. |
| [FDS-VIEW.PICTURE-02](../artifacts/FDS/VIEW.PICTURE.md) | LaTeX draws diagrams and formulas. | It draws the diagrams. The core library sets the formulas that it knows as MathML ([FDS-VIEW.FORMULA-01](../artifacts/FDS/VIEW.FORMULA.md)), and the others show as they are written. |
| [ADR-VIEW.PUBLISH-03](../artifacts/ADR/VIEW.PUBLISH.md), [SDS-VIEW.DOCUMENT-03](../artifacts/SDS/VIEW.DOCUMENT.md) | LaTeX sets the PDF, and draws the diagrams of the HTML. | `reqman publish` writes the HTML from the copy in Markdown, with its formulas as MathML and the diagrams of the bodies as code, and a Chromium prints it. The PDF of this document comes from the toolchain, and the editor offers that one to download. |
| [FDS-CHECK.CICHECK-02](../artifacts/FDS/CHECK.CICHECK.md) | The check of a change keeps the state of its base, and asks the code host for approvals. | It reads both states afresh, and knows nothing of approvals on the code host. |

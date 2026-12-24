---
version: 1
status: draft
title: Leptos front end in a Tauri shell
relationships:
  satisfy:
  - HLR-ARCH.DESKTOP-01
  - HLR-ARCH.WEB-01
  - HLR-ARCH.PLATFORMS-01
  - HLR-ARCH.ONECODE-01
  - HLR-TEST.GUI-01
  - HLR-ARCH.STANDALONE-01
  trace:
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
---

**Decision:** both clients are one front end, written in Rust with the Leptos framework and compiled once to WebAssembly: the first of the three ways that [the appendix on client technology](../../sections/one-code-base-for-both-clients.md) describes.

- The desktop client is that front end in a Tauri shell, which hosts it in the operating system's web view, starts or finds the service on the workstation, and provides windows, menus and file dialogs. The web client is the same front end, which the service delivers to a browser.
- In both clients, the front end reaches the service only through its HTTP API and its event channel ([ADR-ARCH.TIERS-01](ARCH.TIERS.md)). The work on a clone of a repository is done by the service that runs on the workstation ([ADR-ARCH.STORAGE-03](ARCH.STORAGE.md)).
- The views draw text, forms and documents as HTML, and graphs and diagrams on a canvas through WebGL2 ([ADR-VIEW.GRAPH-01](VIEW.GRAPH.md)).
- Automated tests drive the clients through WebDriver, and through the accessibility interface where no WebDriver reaches the web view ([ADR-TEST.TOOLS-01](TEST.TOOLS.md)).

**Context:** the views of the desktop client must compile unchanged for a browser ([HLR-ARCH.ONECODE-01](../HLR/ARCH.ONECODE.md)). The desktop client is primary ([HLR-ARCH.DESKTOP-01](../HLR/ARCH.DESKTOP.md)) and runs on Linux, macOS and Windows ([HLR-ARCH.PLATFORMS-01](../HLR/ARCH.PLATFORMS.md)); the web client is secondary ([HLR-ARCH.WEB-01](../HLR/ARCH.WEB.md)). Automated tests must drive each client's graphical interface ([HLR-TEST.GUI-01](../HLR/TEST.GUI.md)). The appendix weighs the three ways by the size of graph each keeps fluid, by rich text and accessibility, by layout, threads and source code, and by the differences between web views.

**Alternatives:**

- Dioxus, built natively for the desktop and to WebAssembly for the web: no boundary between the front end and the shell, but two builds to test, and a renderer of its own that is still maturing.
- A toolkit that draws its own widgets, such as egui or Slint: the most fluid large graphs, but rich-text editing, documents and accessibility would be reqman's to make, most of all in a browser, and tests could not read what it draws without an accessibility layer of its own.
- A front end written in JavaScript: the widest choice of components, but outside [HLR-ARCH.RUST-01](../HLR/ARCH.RUST.md), and two code bases for the views.

**Consequences:**

- Tauri runs on Linux with WebKitGTK, which Debian 13 packages, on macOS with WKWebView, and on Windows with WebView2 ([REQ-ARCH.OSLIST-01](../REQ/ARCH.OSLIST.md), [REQ-ARCH.DEBPKG-01](../REQ/ARCH.DEBPKG.md)). The three engines differ, so the client tests run on each ([REQ-TEST.GUIOS-01](../REQ/TEST.GUIOS.md)).
- The views reach the shell only through an interface that the web client also implements ([REQ-ARCH.SHELL-01](../REQ/ARCH.SHELL.md)), and run in the browsers of [REQ-ARCH.BROWSERS-01](../REQ/ARCH.BROWSERS.md). The web client leaves out the work on a clone ([REQ-ARCH.WEBOPS-01](../REQ/ARCH.WEBOPS.md)).
- Through the web view, the clients take the platform's text layout, selection, editors and accessibility. A graph drawn on a canvas describes what it draws to the accessibility interface, which the tests read too.
- The appendix's prototype is still to be built. The decision stands if the canvas keeps the graph of [REQ-VIEW.FLUID-01](../REQ/VIEW.FLUID.md) fluid in WebKitGTK on Debian 13. If it does not, the graph views alone move to a toolkit that draws on the GPU, inside the same page.

---
version: 1
status: draft
title: Front end, shell and hosts
relationships:
  satisfy:
  - ADR-ARCH.CLIENTS-01
  - REQ-ARCH.SHELL-01
  - REQ-ARCH.WEBOPS-01
  - REQ-ARCH.LOCALREPO-01
  trace:
  - SDS-ARCH.CRATES-02
  - SDS-ARCH.API-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Both clients are the crate `reqman-ui`, compiled to WebAssembly. The desktop client hosts it in a Tauri shell, `reqman-desktop`; the web client is the same build, which the service serves to browsers ([ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md)).

**Elements:**

- The views, written as Leptos components, and their router.
- The API client of [SDS-ARCH.API-01](ARCH.API.md) and the connection to the event channel: the only ways in which the views reach the service.
- The project index of [SDS-EDIT.CLIENTINDEX-02](EDIT.CLIENTINDEX.md), which the events keep current.
- Two web workers: one runs the core library for the editor's checks, the other the layout of graphs.
- The canvas of [SDS-VIEW.SCENE-01](VIEW.SCENE.md), and the editor's binding to CodeMirror.
- The `Shell` trait, the views' only access to their host. It reports the host's capabilities, and offers the opening and saving of files, the choice of a directory, windows, menus, the opening of a page in the system's browser, and the address of the service on the workstation. `reqman-desktop` implements it with Tauri's commands. `reqman-ui` implements it for browsers with what a page can do, a file input to open, a download to save and a tab for a window, and answers the rest as unsupported ([REQ-ARCH.SHELL-01](../REQ/ARCH.SHELL.md)).

**Invariants:**

- A view offers an operation on a clone of a repository only when the shell reports a service on the workstation, which the browsers' implementation never does. Every other operation is offered in both hosts ([REQ-ARCH.WEBOPS-01](../REQ/ARCH.WEBOPS.md)).
- The desktop shell starts the workstation's service, or finds it running, and the views reach it as they reach a service in a cloud, so every operation of the desktop client works on a local clone ([SDS-ARCH.WORKSTATION-02](ARCH.WORKSTATION.md)).

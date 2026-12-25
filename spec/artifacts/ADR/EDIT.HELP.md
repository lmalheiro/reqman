---
version: 1
status: draft
title: Help carried in each release
relationships:
  satisfy:
  - FRE-EDIT.HELPREACH-01
  - FRE-EDIT.HELPLATEX-01
  - FRE-EDIT.HELPUSE-01
  - FRE-EDIT.HELPHERE-01
  trace:
  - ADR-VIEW.WORKSPACE-01
  - ADR-EDIT.PREVIEW-01
coverage:
  satisfy:
  - FDS
---

**Decision:** the help is a set of pages that each release of reqman carries, which every client shows from a menu of help.

- The pages are written in Markdown, in reqman's repository, under `docs/help`, and the editor's program takes them in when it is built ([FRE-EDIT.HELPHERE-01](../FRE/EDIT.HELPHERE.md)).
- A menu of help stands in the bar at the top of the page, after the menu of the project, in every client and for every user, and a key opens the help too. A page of help opens in the middle of the page, in place of the graph, as a diagram shown large does, so that an edit in the panel stays as it was ([FRE-EDIT.HELPREACH-01](../FRE/EDIT.HELPREACH.md)).
- One page tells how to use the clients, operation by operation, with their controls and keys ([FRE-EDIT.HELPUSE-01](../FRE/EDIT.HELPUSE.md)). The others tell the model, and the LaTeX of each construct: artifacts, relationships and obligations, text, formulas, references, and each kind of diagram ([FRE-EDIT.HELPLATEX-01](../FRE/EDIT.HELPLATEX.md)).
- Each example of LaTeX shows, beside its source, what it gives. The service draws it as it draws the diagrams of a body ([ADR-EDIT.PREVIEW-01](EDIT.PREVIEW.md)), with the preamble of a new specification, so that it draws alike whatever specification is open.

**Context:** [HLR-EDIT.HELP-01](../HLR/EDIT.HELP.md). reqman works without a network ([HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md)). The page of a client has a bar at the top and a middle part that shows the graph or a diagram ([ADR-VIEW.WORKSPACE-01](VIEW.WORKSPACE.md)).

**Alternatives:**

- The README and pages on the web: written once, but read through a network, and about the latest release.
- A manual in PDF: well printed, but read in another program, away from the edit.
- Manual pages: the habit on Linux, but none on Windows, and no pictures.
- The pages compiled into the page's WebAssembly: no request, but every load of the page would carry them, and their examples could not be drawn without the service.

**Consequences:** the program grows by the size of the pages. A change of the LaTeX or of a client changes its page of help in the same change, and a test draws every example. Without LaTeX on the machine, an example shows its source alone. The examples use identifiers under `docs`, which reqman's checks of its own code do not read.

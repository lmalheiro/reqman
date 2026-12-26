---
title: Packages
---

Three programs come out of the workspace. `reqman-editor` is the editor with its graph: a program with a small HTTP server, and a page that the browser shows. `reqman-desktop` is the desktop client: the same server and page in one process, with the page in a window of its own ([FDS-ARCH.WINDOW-02](../artifacts/FDS/ARCH.WINDOW.md)). `reqman` holds the commands, and the server for agents. All stand on one core library, which holds the model and every rule, and which reads no file, opens no connection and asks for no time ([SDS-ARCH.CRATES-02](../artifacts/SDS/ARCH.CRATES.md)). [The diagram of the packages](as-built.packages.md) has an arrow for each dependency between two crates, and the table below it lists the modules of each, with the designs that it serves most.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \umlpackage[minimum width=116mm, minimum height=10mm]{cli}{0, 0}{reqman-cli}{the program \texttt{reqman}}
    \umlpackage[minimum width=28mm, minimum height=14mm]{mcp}{0, -2.1}{reqman-mcp}{the tools that it\\offers to agents}
    \umlpackage[minimum width=30mm, minimum height=14mm]{publish}{8.6, -2.1}{reqman-publish}{one HTML page, and\\a PDF printed of it}
    \umlpackage[minimum width=49mm, minimum height=14mm]{ops}{0, -4.8}{reqman-ops}{where a specification lies, and\\what commands do with it}
    \umlpackage[minimum width=34mm, minimum height=14mm]{import}{5.6, -5.8}{reqman-import}{reads the LaTeX sources,\\and edits them}
    \umlpackage[minimum width=21mm, minimum height=14mm]{git}{0, -7.6}{reqman-git}{runs the\\program \texttt{git}}
    \umlpackage[minimum width=22mm, minimum height=14mm]{code}{2.7, -7.6}{reqman-code}{finds citations\\in the code}
    \umlpackage[minimum width=162mm, minimum height=10mm]{editor}{0, -10.4}{reqman-editor}{the program \texttt{reqman-editor}}
    \umlpackage[minimum width=28mm, minimum height=90mm]{core}{13.4, 0}{reqman-core}{the model, its\\files, and every\\rule: no input,\\no output, and\\no clock}
    \umlpackage[minimum width=28mm, minimum height=14mm]{layout}{0, -12.6}{reqman-layout}{the positions\\of a graph}
    \umlpackage[minimum width=42mm, minimum height=14mm]{ui}{4.8, -12.6}{reqman-ui}{the page of the editor, in\\the browser}
    \umlpackage[minimum width=46mm, minimum height=14mm]{api}{11.6, -12.6}{reqman-api}{what the page and the program\\say to each other}
    \umlpackage[minimum width=40mm, minimum height=14mm]{desktop}{9.6, -15.2}{reqman-desktop}{the program \texttt{reqman-desktop}:\\the editor in a window}
    \umluses{cli}{down=20mm}{mcp}{}
    \umluses{cli}{down=39mm}{ops}{}
    \umluses{cli}{down=70mm}{import}{}
    \umluses{cli}{down=101mm}{publish}{}
    \umluses{mcp}{down=20mm}{ops}{}
    \umluses{ops}{down=12mm}{git}{}
    \umluses{ops}{down=38mm}{code}{}
    \umluses{ops}{right=12mm}{import}{}
    \umluses{ops}{right=4mm}{core}{}
    \umluses{publish}{right=7mm}{core}{}
    \umluses{import}{right=7mm}{core}{}
    \umluses{code}{right=7mm}{core}{}
    \umluses{editor}{up=12mm}{git}{}
    \umluses{editor}{up=24mm}{ops}{}
    \umluses{editor}{up=38mm}{code}{}
    \umluses{editor}{up=73mm}{import}{}
    \umluses{editor}{up=148mm}{core}{}
    \umluses{editor}{down=139mm}{api}{}
    \umluses{ui}{left=7mm}{layout}{}
    \umluses{ui}{right=7mm}{api}{}
    \umluses{editor}{down=69mm}{ui}{is built with}
    \umluses{desktop}{up=8mm}{editor}{}
    \umluses{desktop}{up=30mm}{api}{}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Packages: the crates of the workspace.}
  \label{fig:built-crates}
\end{figure}
```

*Figure: Packages: the crates of the workspace.*

| Crate | Modules | What it holds |
| --- | --- | --- |
| `reqman-core` | `model`, `ident`, `state`, `format`, `rules`, `check`, `marks`, `impact`, `edits`, `cite`, `records`, `diff`, `render`, `math` | The model, its files and its rules, and every computation over them, down to the HTML of a text and its formulas ([SDS-MODEL.CORE-02](../artifacts/SDS/MODEL.CORE.md), [SDS-CHECK.REGISTRY-02](../artifacts/SDS/CHECK.REGISTRY.md), [SDS-CHECK.DIAGNOSTIC-01](../artifacts/SDS/CHECK.DIAGNOSTIC.md), [FDS-IMPACT.MARKS-01](../artifacts/FDS/IMPACT.MARKS.md), [FDS-IMPACT.TRAVERSE-02](../artifacts/FDS/IMPACT.TRAVERSE.md), [FDS-VIEW.FORMULA-01](../artifacts/FDS/VIEW.FORMULA.md)). |
| `reqman-import` | `latex`, `convert`, `label`, `source`, `arrange`, `narrative` | The LaTeX sources, read as data and edited in place: the artifacts, and what a section has of its own ([FDS-INTEROP.READ-01](../artifacts/FDS/INTEROP.READ.md), [FDS-EDIT.INPLACE-04](../artifacts/FDS/EDIT.INPLACE.md), [FDS-EDIT.ARRANGE-01](../artifacts/FDS/EDIT.ARRANGE.md), [FDS-EDIT.NARRATIVE-01](../artifacts/FDS/EDIT.NARRATIVE.md)). |
| `reqman-editor` | `server`, `http`, `access`, `session`, `problems`, `text`, `bench`, `log`, `drawing`, `overview`, `builds`, `confine`, `consent`, `data`, `pdf`, `skills`, `start`, `help` | The editor's program: its server, the specification that it has open, the drawings and the PDF that LaTeX makes and the user's word on that, the skills for agents as the page shows them, a new specification with its sample, and the help ([FDS-EDIT.KEEP-01](../artifacts/FDS/EDIT.KEEP.md), [FDS-INTEROP.NOTICE-01](../artifacts/FDS/INTEROP.NOTICE.md), [FDS-VIEW.PICTURE-03](../artifacts/FDS/VIEW.PICTURE.md), [FDS-VIEW.BUILD-01](../artifacts/FDS/VIEW.BUILD.md), [FDS-VIEW.CONSENT-01](../artifacts/FDS/VIEW.CONSENT.md), [FDS-VIEW.DOWNLOAD-03](../artifacts/FDS/VIEW.DOWNLOAD.md), [FDS-VIEW.CHANGEBASE-01](../artifacts/FDS/VIEW.CHANGEBASE.md), [FDS-TENANT.ENTRY-02](../artifacts/FDS/TENANT.ENTRY.md), [FDS-ARCH.NOREPO-02](../artifacts/FDS/ARCH.NOREPO.md), [FDS-ARCH.PROGRAMS-02](../artifacts/FDS/ARCH.PROGRAMS.md), [FDS-INTEROP.GITREAD-02](../artifacts/FDS/INTEROP.GITREAD.md), [FDS-EDIT.NEWSPEC-04](../artifacts/FDS/EDIT.NEWSPEC.md), [FDS-EDIT.SAMPLE-01](../artifacts/FDS/EDIT.SAMPLE.md), [FDS-EDIT.NARRATIVE-01](../artifacts/FDS/EDIT.NARRATIVE.md), [FDS-EDIT.INSERT-01](../artifacts/FDS/EDIT.INSERT.md), [FDS-EDIT.HELP-01](../artifacts/FDS/EDIT.HELP.md), [FDS-AGENT.SKILLINSTALL-01](../artifacts/FDS/AGENT.SKILLINSTALL.md)). |
| `reqman-desktop` | `recent`, `welcome` | The desktop client: the editor's server and page in one process, the page in a window of its own, the specifications that it opened lately, and the page that it shows while none is open ([FDS-ARCH.WINDOW-02](../artifacts/FDS/ARCH.WINDOW.md), [FDS-EDIT.NEWSPEC-04](../artifacts/FDS/EDIT.NEWSPEC.md), [FDS-EDIT.SWITCH-02](../artifacts/FDS/EDIT.SWITCH.md), [FDS-EDIT.WELCOME-01](../artifacts/FDS/EDIT.WELCOME.md)). |
| `reqman-ui` | `index`, `route`, `places`, `marks`, `view`, `scene`, `starts`, `drawing`, `builds`, `keys`, `snippets`, `skills`, `page` | The editor's page, compiled to WebAssembly ([SDS-VIEW.WORKSPACE-06](../artifacts/SDS/VIEW.WORKSPACE.md), [SDS-VIEW.SCENE-01](../artifacts/SDS/VIEW.SCENE.md), [FDS-VIEW.NAVIGATE-01](../artifacts/FDS/VIEW.NAVIGATE.md), [FDS-VIEW.RETURN-01](../artifacts/FDS/VIEW.RETURN.md), [FDS-VIEW.BUILD-01](../artifacts/FDS/VIEW.BUILD.md), [FDS-VIEW.DOWNLOAD-03](../artifacts/FDS/VIEW.DOWNLOAD.md), [FDS-VIEW.CHANGEBASE-01](../artifacts/FDS/VIEW.CHANGEBASE.md), [FDS-VIEW.CONSENT-01](../artifacts/FDS/VIEW.CONSENT.md), [FDS-EDIT.PREVIEW-01](../artifacts/FDS/EDIT.PREVIEW.md), [FDS-EDIT.PROPOSE-02](../artifacts/FDS/EDIT.PROPOSE.md), [FDS-EDIT.ARRANGE-01](../artifacts/FDS/EDIT.ARRANGE.md), [FDS-ARCH.NOREPO-02](../artifacts/FDS/ARCH.NOREPO.md), [FDS-EDIT.SWITCH-02](../artifacts/FDS/EDIT.SWITCH.md), [FDS-EDIT.NARRATIVE-01](../artifacts/FDS/EDIT.NARRATIVE.md), [FDS-EDIT.INSERT-01](../artifacts/FDS/EDIT.INSERT.md), [FDS-EDIT.HELP-01](../artifacts/FDS/EDIT.HELP.md), [FDS-AGENT.SKILLINSTALL-01](../artifacts/FDS/AGENT.SKILLINSTALL.md)). |
| `reqman-api` |  | What the page and the program say to each other, as JSON. |
| `reqman-layout` | `layered`, `pack`, `ring` | The positions of a graph's nodes and edges ([FDS-VIEW.DRAW-01](../artifacts/FDS/VIEW.DRAW.md)). |
| `reqman-git` | `names`, `programs`, `merge` | The history of a repository, read with the program `git` so that no program of the repository's starts, where the names in a project lead, where each program that reqman runs is found, and the merge of three texts ([FDS-INTEROP.GITREAD-02](../artifacts/FDS/INTEROP.GITREAD.md), [FDS-INTEROP.ELSEWHERE-01](../artifacts/FDS/INTEROP.ELSEWHERE.md), [FDS-INTEROP.MAINLINE-02](../artifacts/FDS/INTEROP.MAINLINE.md), [FDS-ARCH.PROGRAMS-02](../artifacts/FDS/ARCH.PROGRAMS.md), [FDS-AGENT.SKILLINSTALL-01](../artifacts/FDS/AGENT.SKILLINSTALL.md)). |
| `reqman-code` |  | The scan of the code for citations ([FDS-CODE.SCAN-04](../artifacts/FDS/CODE.SCAN.md)). |
| `reqman-ops` | `sources`, `reading`, `text`, `skills` | Where a specification lies on the machine, for the editor and for the commands, what the commands and the agents' tools do with it, and the skills for agents, with their way into a repository ([FDS-INTEROP.READ-01](../artifacts/FDS/INTEROP.READ.md), [FDS-INTEROP.ELSEWHERE-01](../artifacts/FDS/INTEROP.ELSEWHERE.md), [FDS-CHECK.CICHECK-03](../artifacts/FDS/CHECK.CICHECK.md), [FDS-IMPACT.GENERATE-01](../artifacts/FDS/IMPACT.GENERATE.md), [SDS-AGENT.SKILLS-01](../artifacts/SDS/AGENT.SKILLS.md), [FDS-AGENT.SKILLINSTALL-01](../artifacts/FDS/AGENT.SKILLINSTALL.md)). |
| `reqman-publish` |  | The specification as one HTML page, and its print as a PDF ([SDS-VIEW.DOCUMENT-03](../artifacts/SDS/VIEW.DOCUMENT.md)). |
| `reqman-mcp` |  | The tools for agents, over the Model Context Protocol ([SDS-AGENT.SURFACES-02](../artifacts/SDS/AGENT.SURFACES.md)). |
| `reqman-cli` |  | The commands of the program `reqman` ([ADR-AGENT.PROTOCOL-01](../artifacts/ADR/AGENT.PROTOCOL.md)). |

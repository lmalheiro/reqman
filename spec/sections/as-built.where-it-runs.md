---
title: Where It Runs
---

The programs run on the user's own machine, as [the deployment diagram](as-built.where-it-runs.md) shows. The editor is one process for each open specification. It listens on the loopback interface alone. Its address holds a key that it draws at each start and that the page sends with each request, so that no other page of the browser, and no other user of the machine, reaches the specification through it. Started with `--share`, it knows people by a session instead, and a proxy of the user's answers for it on the internet ([FDS-TENANT.ENTRY-02](../artifacts/FDS/TENANT.ENTRY.md)).

The desktop client, `reqman-desktop`, is such a process with a window of its own. It serves the page in the same way, on a port that follows from the path of the main file, and its web view, WebKitGTK on Linux and WebView2 on Windows, shows the page in the place of the browser ([FDS-ARCH.WINDOW-02](../artifacts/FDS/ARCH.WINDOW.md)). A link to the web opens in the system's browser, and what the page saves goes among the user's downloads. Where the specification lies in no Git repository, or Git lacks files of its base, the editor and the client show it for reading alone ([FDS-ARCH.NOREPO-02](../artifacts/FDS/ARCH.NOREPO.md), [FDS-INTEROP.GITREAD-02](../artifacts/FDS/INTEROP.GITREAD.md)). Where a directory holds no specification, both offer to start one there: `reqman-editor` names its command `new`, and the client asks. Then `start()` writes the files of the template under `docs`, and makes the directory a Git repository where it lies in none ([FDS-EDIT.NEWSPEC-04](../artifacts/FDS/EDIT.NEWSPEC.md)). The template is a small specification of its own, which the program takes in when it is built: a sample of each type of artifact and of each kind of diagram, with the name and the title still to be filled in ([FDS-EDIT.SAMPLE-01](../artifacts/FDS/EDIT.SAMPLE.md)). The client turns its window to another specification when the page's menu of the project asks it, through the web view rather than the server: it serves the other on that one's own port, and keeps the list of those opened lately in reqman's directory of the user's data ([FDS-EDIT.SWITCH-02](../artifacts/FDS/EDIT.SWITCH.md)). While no specification is open, at its start or after the user closed one, no server runs, and the window shows a page that the client hands to the web view itself: a new specification, one that exists, or one of those opened lately ([FDS-EDIT.WELCOME-01](../artifacts/FDS/EDIT.WELCOME.md)).

LaTeX draws, and builds the PDF, in a temporary directory. On Linux, the kernel holds it to the files of the one specification ([REQ-INTEROP.SANDBOX-01](../artifacts/REQ/INTEROP.SANDBOX.md)). Where nothing does, as on Windows, it runs on a specification that reqman started there, and on any other only once the user has agreed ([FDS-VIEW.CONSENT-01](../artifacts/FDS/VIEW.CONSENT.md)). `python3` runs the toolchain's own post-processor, which lays out the overview of the domains, the diagram of a domain and a local diagram, and for the PDF the tables and the report too. Where one of these programs is missing, the editor shows the source of a diagram instead, and says what a build of the PDF lacks. reqman looks for each of these programs first in the directories of its own installation, which the installer of Windows fills, and then on the `PATH`, where Debian's archive puts them. On Windows, none of them opens a window: the desktop client has no console that they could share ([FDS-ARCH.PROGRAMS-02](../artifacts/FDS/ARCH.PROGRAMS.md)). A specification that holds no `reqman.sty` is drawn, and built, with the copy that reqman was built with. The PDF of the specification goes beside the main file, where the user's own build leaves it, too ([FDS-VIEW.BUILD-01](../artifacts/FDS/VIEW.BUILD.md)). The editor hands on what is there, whoever built it ([FDS-VIEW.DOWNLOAD-03](../artifacts/FDS/VIEW.DOWNLOAD.md)).

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \umlnode[minimum width=46mm, minimum height=12mm]{theirs}{3.9, 3.6}{program}{browser}{\texttt{reqman-ui}, as WebAssembly}
    \umlnodes{other}{device}{another person’s machine}{(theirs)}
    \umlnode[minimum width=45mm, minimum height=12mm]{checks}{11.8, 3.6}{program}{reqman}{\texttt{reqman check -{}-base}}
    \umlnodes{ci}{device}{continuous integration}{(checks)}
    \umlnode[minimum width=36mm, minimum height=14mm]{proxy}{4.4, 0}{program}{a proxy}{brings the TLS, if the\\editor is shared}
    \umlnode[minimum width=36mm, minimum height=14mm]{browser}{0, 0}{program}{browser}{\texttt{reqman-ui},\\as WebAssembly}
    \umlnode[minimum width=29mm, minimum height=14mm]{users}{8.5, 0}{files}{the user’s data}{\texttt{users.toml},\\\texttt{trusted.toml}}
    \umlnode[minimum width=39mm, minimum height=14mm]{agent}{12.4, 0}{program}{an agent’s host}{has an agent work on\\the specification}
    \umlnode[minimum width=114mm, minimum height=12mm]{editor}{0, -3}{program}{reqman-editor}{one process for each open specification, on the loopback interface}
    \umlnode[minimum width=39mm, minimum height=12mm]{reqman}{12.4, -3}{program}{reqman}{a command, or the\\MCP server}
    \umlnode[minimum width=33mm, minimum height=14mm]{latex}{0, -5.8}{program}{pdflatex}{and \texttt{pdftocairo}: diagrams\\and the PDF, confined}
    \umlnode[minimum width=30mm, minimum height=14mm]{python}{3.95, -5.8}{program}{python3}{and \texttt{dot}: lay out\\the toolchain’s graphs}
    \umlnode[minimum width=49mm, minimum height=14mm]{git}{8.1, -5.8}{program}{git}{reads the history, for both}
    \umlnode[minimum width=24mm, minimum height=14mm]{chromium}{13.6, -5.8}{program}{chromium}{prints a PDF}
    \umlnode[minimum width=25mm, minimum height=14mm]{temp}{0, -8.8}{files}{temporary}{gone when the\\editor stops}
    \umlnode[minimum width=131mm, minimum height=14mm]{project}{2.9, -8.8}{files}{the repository}{\texttt{docs/*.tex}, the master, and its PDF; \texttt{spec/}, the copy that the commands read;\\\texttt{reqman.toml}; the code; and \texttt{.git}}
    \umlnodes{own}{device}{the user’s machine}{(proxy)(browser)(users)(agent)(editor)(reqman)(latex)(python)(git)(chromium)(temp)(project)}
    \umluses[pos=0.3]{theirs}{--}{theirs.south |- proxy.north}{HTTPS}
    \umluses{proxy}{--}{proxy.south |- editor.north}{HTTP}
    \umluses{browser}{--}{browser.south |- editor.north}{HTTP, JSON}
    \umluses{users.south |- editor.north}{--}{users}{reads,\\writes}
    \umluses{agent}{--}{reqman}{JSON-RPC}
    \umluses{latex.north |- editor.south}{--}{latex}{starts}
    \umluses{python.north |- editor.south}{--}{python}{starts}
    \umluses{[xshift=-12mm]git.north |- editor.south}{--}{[xshift=-12mm]git.north}{starts}
    \umluses{[xshift=3mm]reqman.south west}{--}{[xshift=3mm]reqman.south west |- git.north}{}
    \umluses{chromium.north |- reqman.south}{--}{chromium.north}{starts}
    \umluses{[xshift=72mm]editor.south west}{--}{[xshift=72mm]editor.south west |- project.north}{reads,\\writes}
    \umluses[pos=0.83]{[xshift=8mm]reqman.south west}{--}{[xshift=8mm]reqman.south west |- project.north}{reads,\\writes}
    \umluses{[xshift=10mm]latex.south west}{--}{[xshift=10mm]latex.south west |- temp.north}{writes}
    \umluses{git}{--}{git.south |- project.north}{reads}
    \umluses{[xshift=31mm]latex.south west}{--}{[xshift=31mm]latex.south west |- project.north}{reads}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Deployment: the programs, where they run, and the files that they use.}
  \label{fig:built-deployment}
\end{figure}
```

*Figure: Deployment: the programs, where they run, and the files that they use.*

What reqman keeps lies in the repository, apart from what concerns one user of one machine. Its directory of that user's data holds `users.toml`, the list of the people who may open a shared editor; `trusted.toml`, the list of the specifications that LaTeX may run on where nothing holds it; and the desktop client's list of those opened lately. The edits that are not saved yet are in the storage of the browser, or in that of the desktop client's web view, which lies in the same directory.

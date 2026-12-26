---
title: Domains
---

The part of an identifier's SUBID before the first dot names the artifact's *domain*, the concern it belongs to. The high-level requirements fall into these domains:

- **SCOPE:** the goal of reqman, what each release contains, and how reqman is used to build itself.
- **MODEL:** the artifacts, types, relationships, obligations, versions and history a specification is made of.
- **EDIT:** writing artifacts.
- **CHECK:** reports of gaps and rule breaches in a specification, on request and in continuous integration.
- **IMPACT:** what a change reaches, and how it is carried to what it reaches.
- **CONFLICT:** finding, recording and resolving incompatible artifacts.
- **VIEW:** graphs of the specification, reading it in a client, and the published document.
- **CODE:** the source code of the governed system, its views and languages, and its links to the artifacts.
- **TEST:** the results of a governed system's tests against its test cases, and the automated tests that verify reqman itself.
- **FORMAL:** formal models and proofs in a specification: their links to the requirements they formalise, their checks, the axioms they rest on, and the diagrams drawn from them.
- **MODULE:** specifications as packages of their source projects, the releases of code that track their releases, and their dependencies on the public interfaces of other specifications.
- **AGENT:** AI agents as users, and the skills that reqman gives them.
- **COLLAB:** change sets, review, concurrent work and discussion.
- **INTEROP:** exchange with version control, with the LaTeX toolchain and with other requirement tools.
- **ARCH:** tiers, clients, deployment, scaling and implementation language.
- **TENANT:** accounts, groups, roles and users.

[The domain overview](introduction.domains.md) shows the domains with their artifact counts and the relationships between them.

```latex
\begin{figure}[tb]
\centering
\adjustbox{max width=\linewidth}{\reqoverviewdiagram}
\caption{Domain overview.}
\label{fig:overview}
\end{figure}
```

*Figure: Domain overview.*

A domain can also be drawn whole, as [the diagram of the domain TENANT](introduction.domains.md) shows: each artifact stands to the right of those that it answers, and a count on a card gives the relationships that lead out of the part.

```latex
\reqdomaindiagram[1.35\linewidth]{TENANT}{The domain TENANT: its artifacts and the relationships between them.}
```

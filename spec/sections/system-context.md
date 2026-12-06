---
title: System Context
---

[The context diagram](system-context.md) shows reqman among its users and the systems it exchanges information with.

```latex
\begin{figure}[tb]
\centering
\adjustbox{max width=\linewidth}{%
\begin{tikzpicture}[
    font=\small,
    sys/.style={draw, thick, rounded corners, fill=blue!8, align=center,
                minimum width=3.6cm, minimum height=2.4cm},
    actor/.style={draw, rounded corners, fill=yellow!15, align=center,
                  minimum width=3.4cm, minimum height=1.1cm},
    ext/.style={draw, rounded corners, fill=black!4, align=center,
                minimum width=3.4cm, minimum height=1.1cm},
    flow/.style={{Stealth}-{Stealth}, thin},
    lbl/.style={font=\scriptsize, fill=white, inner sep=1pt, align=center}]
  \node[sys]   (rm)    at (0, 0)      {\textbf{reqman}\\[3pt] clients\\service};
  \node[actor] (human) at (-5.4, 1.6) {Human users\\(authors, reviewers,\\developers)};
  \node[actor] (agent) at (-5.4, -1.6) {AI agents};
  \node[actor] (op)    at (0, -3.4)   {Operator};
  \node[ext]   (ci)    at (-5.4, -3.8) {Continuous\\integration};
  \node[ext]   (other) at (0, 3.4)    {Specifications of\\other projects};
  \node[ext]   (tools) at (5.4, 3.4)  {Other requirement\\tools};
  \node[ext]   (vcs)   at (5.4, 1.4)  {Version-control\\repository};
  \node[ext]   (code)  at (5.4, -0.6) {Source code of the\\governed system};
  \node[ext]   (doc)   at (5.4, -2.6) {Published document\\(PDF, HTML)};
  \node[ext]   (formal) at (5.4, -4.6) {Formal-verification\\tools};
  \draw[flow] (human) -- node[lbl] {desktop or\\web client} (rm);
  \draw[flow] (agent) -- node[lbl] {agent\\interface} (rm);
  \draw[flow] (op)    -- node[lbl] {deploy, run} (rm);
  \draw[flow] (ci)    -- node[lbl] {checks,\\test results} (rm);
  \draw[flow] (other) -- node[lbl] {public interfaces} (rm);
  \draw[flow] (tools) -- node[lbl] {exchange} (rm);
  \draw[flow] (vcs)   -- node[lbl] {specification\\as text} (rm);
  \draw[-{Stealth}, thin] (code) -- node[lbl] {structure,\\markers} (rm);
  \draw[-{Stealth}, thin] (rm)   -- node[lbl] {publish} (doc);
  \draw[flow] (formal) -- node[lbl] {check models\\and proofs} (rm);
\end{tikzpicture}%
}
\caption{System context of reqman.}
\label{fig:context}
\end{figure}
```

*Figure: System context of reqman.*

[Users](system-context.users.md)

[External Systems](system-context.external-systems.md)

[Predecessor Toolchain](system-context.predecessor-toolchain.md)

---
title: tla-diagram
---

A full state graph is unreadable once a model counts retries or carries flags: it has hundreds of states. tla-diagram runs everystate on a specification, or reads the state graph that TLC or everystate wrote out. It projects the reachable states onto the one or two variables the user names, typically a lifecycle status, and merges the edges that carry the same action. It writes the result as a Mermaid state diagram, which GitHub renders where it stands, or as a self-contained HTML and SVG explorer. In its README's example, a payment lifecycle with 21 reachable states projects onto 9 states of its status variable, from created and authorizing to captured, refunded and reversed, each edge named after the action that takes it, such as Authorize or DisputeWon. Its authors use it as a design-first gate for stateful and concurrent features.

Two cautions apply. Projection merges the states that agree on the chosen variables, so an edge between two projected states means that some underlying state takes that action, not that every one does: the diagram summarises the checked graph faithfully, and does not replace the model. And the tool is young, at version 0.1.0 with no release yet; its approach matters more here than the tool itself.

---
version: 1
status: draft
title: State diagrams of formal models
coverage:
  refine:
  - UC-FORMAL.EXPLORE-01: Show a reader projecting a model's states onto a status variable to see the lifecycle the model allows, and setting it beside the one the code makes.
  deriveReqt:
  - FRE-FORMAL.INITIAL-01: Mark on the diagram the values that the selected variables take in the model's initial states.
  - FRE-FORMAL.BOUND-01: "Settle what happens when a model has more reachable states than the project's limit: the diagram is drawn from the states reached within it, and says so."
  - FRE-FORMAL.COMPARE-01: Let a reader set the model's diagram beside the state machine diagram that the code makes (HLR-CODE.STATE-01).
---

WHEN a human user selects a formal model and one or more of its variables, reqman shall display, as a UML state machine diagram, the values that those variables take in the model's reachable states, with the actions that change them.

An action appears between two values when some reachable state with the first value takes it to a state with the second, though not every such state need do so.

*Rationale:* the stakeholder's answer. A model's full state graph is unreadable beyond the smallest models; projected onto the variables a reader cares about, such as a status, it shows the lifecycle the model allows ([the TLA+ appendix](../../sections/formal-verification-with-tla.md)). Beside the diagram that [HLR-CODE.STATE-01](CODE.STATE.md) draws from the code, it lets a reader compare the machine the design specifies with the machine the code makes.

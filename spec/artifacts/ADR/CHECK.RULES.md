---
version: 1
status: draft
title: Rules in the core, set per project
relationships:
  satisfy:
  - FRE-CHECK.ROLES-01
  - FRE-CHECK.MECHANICAL-01
  - FRE-CHECK.ADOPT-01
  - FRE-CHECK.SETTINGS-01
  - FRE-CHECK.RULECHANGE-01
  - FRE-AGENT.RULEDOC-01
  - FRE-AGENT.RULEBLOCK-01
  trace:
  - ADR-MODEL.CORE-02
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** each rule is a function of the core library ([ADR-MODEL.CORE-02](MODEL.CORE.md)), registered with an identifier, its kind, relationship rule or writing rule, its default state, on or off and blocking or not, its settings with their defaults, and a description: an explanation, an example of a breach and an example of its fix.

- A project adopts rules in its project file. It turns each default rule on or off, and marks each rule that is on as blocking a change or not ([FRE-CHECK.ADOPT-01](../FRE/CHECK.ADOPT.md)). It changes their settings: the list of vague terms, the list of escape clauses, the limit on the length of a title, and the roles allowed at each end of each relationship kind ([FRE-CHECK.SETTINGS-01](../FRE/CHECK.SETTINGS.md)). The project file is a file of the specification, so a change to it applies only through an accepted change set ([FRE-CHECK.RULECHANGE-01](../FRE/CHECK.RULECHANGE.md)).
- The relationship rules check the roles at each end of each relationship against those settings, whose defaults are the [table of relationship kinds](../../sections/introduction.the-refinement-model.md) ([FRE-CHECK.ROLES-01](../FRE/CHECK.ROLES.md)).
- The mechanical writing rules check the statement of each artifact whose type has the requirement role: the binding word exactly once, no vague term and no escape clause of the project's lists, and an EARS pattern, recognised by its keywords and their order. They also check the length of every title ([FRE-CHECK.MECHANICAL-01](../FRE/CHECK.MECHANICAL.md)).
- An agent that asks for the authoring rules receives each with its description ([FRE-AGENT.RULEDOC-01](../FRE/AGENT.RULEDOC.md)), and whether the project makes it blocking ([FRE-AGENT.RULEBLOCK-01](../FRE/AGENT.RULEBLOCK.md)).

**Context:** a project adopts its rules ([HLR-CHECK.RULES-01](../HLR/CHECK.RULES.md)), which reqman checks ([HLR-CHECK.STRUCTURE-01](../HLR/CHECK.STRUCTURE.md), [HLR-CHECK.QUALITY-01](../HLR/CHECK.QUALITY.md)) and explains to agents ([HLR-AGENT.GUIDANCE-01](../HLR/AGENT.GUIDANCE.md)). The predecessor's skills hold the rules as prose that agents read, and that nothing checks.

**Alternatives:**

- Rules written by projects in a declarative language: projects could add their own, but most rules concern the graph of relationships or the shape of sentences, which such languages express poorly.
- Rules as extensions, WebAssembly components like the language extensions ([ADR-CODE.PLUGINS-01](CODE.PLUGINS.md)): left for the day a project needs a rule of its own.

**Consequences:** a rule's description is written once, beside its code, and serves the clients, the documents and the agents alike. A new default rule comes with a release of reqman, on for projects created after it, and off for existing ones until they adopt it, so that an upgrade fails no project's continuous integration.

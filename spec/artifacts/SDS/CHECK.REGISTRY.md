---
version: 2
status: draft
title: Registry of rules
relationships:
  satisfy:
  - ADR-CHECK.RULES-01
  trace:
  - SDS-MODEL.CORE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The rules form a registry in the core library ([ADR-CHECK.RULES-01](../ADR/CHECK.RULES.md)). Each entry is a value with these parts.

**Elements:**

- An identifier, such as `coverage.unmet` or `writing.vague`, and the rule's kind: relationship rule or writing rule.
- Its default state: on or off, and blocking or not.
- The release of reqman that added it.
- Its settings, each with a type, a default and a description, such as the list of vague terms, the list of escape clauses, the longest title, and the roles allowed at each end of each relationship kind.
- Its description: an explanation, an example of a breach and an example of its fix, in Markdown, written beside the rule's code.
- The function that checks a state with the project's settings, and returns diagnostics ([SDS-CHECK.DIAGNOSTIC-01](CHECK.DIAGNOSTIC.md)).

**Invariants:** a project's rules are the registry's, each in its default state, except that a default rule added by a release later than the one whose default rules the project took, which its project file records ([SDS-INTEROP.PROJECTFILE-01](INTEROP.PROJECTFILE.md)), is off; the entries of the project file then override both ([FRE-CHECK.ADOPT-01](../FRE/CHECK.ADOPT.md)). The same registry serves the checks, the editor, the documents, and the agents that ask for the authoring rules, each rule with its description and whether the project makes it blocking ([FRE-AGENT.RULEDOC-01](../FRE/AGENT.RULEDOC.md), [FRE-AGENT.RULEBLOCK-01](../FRE/AGENT.RULEBLOCK.md)).

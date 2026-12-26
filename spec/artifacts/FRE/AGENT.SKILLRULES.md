---
version: 1
status: draft
title: Project's rules in the skills
relationships:
  deriveReqt:
  - HLR-AGENT.SKILLS-01
  - HLR-AGENT.GUIDANCE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

The skills that reqman installs shall have the agent take the artifact types, the relationship rules and the writing rules from reqman, as the project has adopted them.

They come from the operation that returns a project's authoring rules ([HLR-AGENT.GUIDANCE-01](../HLR/AGENT.GUIDANCE.md)). For a machine where reqman is not installed, the skills hold the rules that reqman sets by default, and have the agent say that it followed those.

*Rationale:* a project declares its own types, may allow other relationships than reqman does by default, and may adopt other rules. A skill that held them would be wrong for the next project, and outdated in this one once the project changes them.

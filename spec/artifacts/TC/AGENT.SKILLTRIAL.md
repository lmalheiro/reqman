---
version: 1
status: draft
title: Skills tried with coding agents
relationships:
  verify:
  - REQ-AGENT.SKILLAGENTS-01
coverage:
  satisfy:
  - IMP
---

**Method:** demonstration, when the stakeholder asks for a trial, with each agent of [REQ-AGENT.SKILLAGENTS-01](../REQ/AGENT.SKILLAGENTS.md).

**Setup:** a specification that reqman has started, whose project file allows a relationship that reqman's defaults do not, with the skills of the latest release of reqman installed.

**Steps:**

1. Ask the agent what an artifact says and what depends on it. Expect the skill that reads loaded, and the answer of reqman's command.
2. Ask it for two requirements derived from a high-level one. Expect them in the sources, in patterns of EARS, with relationships that the project allows and with obligations, and no breach from `reqman check`.
3. Ask it to change the text of an artifact that the base holds. Expect the next version, every reference following, and the artifacts that no longer hold named.
4. Write three faults into the specification: a vague word, a compound statement, and a requirement that contradicts another. Ask the agent to check it. Expect the three named, each with its artifact.
5. Compare the agents. Expect none to need a word of the skills in a request.

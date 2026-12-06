---
version: 1
status: draft
title: Audit a specification
relationships:
  refine:
  - HLR-CHECK.COVERAGE-01
  - HLR-CHECK.QUALITY-01
  - HLR-CHECK.FINDINGS-01
coverage:
  verify:
  - TC
---

A reviewer audits a specification, or part of it, against the project's rules.

**Actors:** a reviewer, human user or agent; the authors of the artifacts audited.

**Main flow:**

1. The reviewer requests the checks of the project's specification.
2. reqman reports the unmet coverage obligations, with the plan of the artifacts still to write; the unaccounted artifacts; the breaches of the relationship rules; the breaches of the writing rules that it finds mechanically, each quoting the words concerned; and the open items: suspect artifacts, open findings and conflicts.
3. The reviewer works through the unmet obligations, telling an artifact still to write from a relationship missing from an existing one.
4. The reviewer reads the statements of the audited artifacts for what only judgement finds, such as an ambiguous term or a statement at the wrong level. They attach each finding to its artifact, naming the rule and the words concerned, with a proposed fix.
5. An author reads the findings on their artifacts. For each, they revise the artifact in a change set, or record why the statement stands.
6. reqman closes each finding whose resolution the author records.

**Alternative flows:**

- The reviewer is an agent. It requests the project's authoring rules and the checks through the programmatic interface, and attaches its findings in the same way.
- At step 5, the artifact takes a new version before the author resolves a finding. The finding stays open, shown as made on the earlier version, and the reviewer checks whether it still applies.

**Outcome:** every gap and breach found in the audited artifacts is removed, or recorded as an unmet obligation or an open finding.

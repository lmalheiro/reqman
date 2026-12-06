---
version: 1
status: draft
title: Exchange with another tool
relationships:
  refine:
  - HLR-INTEROP.EXCHANGE-01
coverage:
  verify:
  - TC
---

A project exchanges its specification with a partner who keeps requirements in another tool.

**Actors:** a maintainer, a human user; the partner, outside reqman.

**Main flow:**

1. The maintainer exports the specification for the partner's tool. reqman reports what of each artifact the export cannot carry.
2. The partner imports it into their tool, alters some artifacts, and sends it back.
3. The maintainer imports the returned specification. reqman matches each artifact to the one it left as, and takes the partner's alterations as one change set.
4. The project reviews the change set, and accepts it.

**Outcome:** the partner's changes enter the specification through the same review as any other.

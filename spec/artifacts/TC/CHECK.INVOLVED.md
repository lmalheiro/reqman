---
version: 1
status: draft
title: Artifacts named in each breach
relationships:
  verify:
  - FRE-CHECK.INVOLVED-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library.

**Setup:** a specification that breaches each rule which concerns more than one artifact, or an artifact and something that it names.

**Steps:**

1. Check the specification. Expect each breach's message to name the artifact that it lies in and every other one that has a part in it, by identifier with version: both ends of a relationship whose kind does not join their roles, each artifact along a cycle, a copy and its master, and the target of a relationship that no artifact is ([FRE-CHECK.INVOLVED-01](../FRE/CHECK.INVOLVED.md)).
2. Do the same with this specification, having given one of its relationships a kind that its ends do not allow. Expect the message to tell which of the artifact's relationships is at fault ([FRE-CHECK.INVOLVED-01](../FRE/CHECK.INVOLVED.md)).

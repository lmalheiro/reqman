---
version: 3
status: draft
title: Identifiers, keys and versions
relationships:
  verify:
  - FRE-MODEL.GRAMMAR-02
  - FRE-MODEL.UNIQUE-01
  - FRE-MODEL.NEXTVERSION-01
  - FRE-MODEL.FORMERKEY-02
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; API.

**Steps:**

1. Parse `FRE-CHECK.RUN-01`, `HLR-A-100` and `ADR-ARCH.TIERS2.X-07`. Expect each accepted, with its prefix, SUBID and version ([FRE-MODEL.GRAMMAR-02](../FRE/MODEL.GRAMMAR.md)).
2. Parse identifiers with a hyphen too many, as `FRE-CHECK-RUN-01`; with an empty name, as `FRE-CHECK..RUN-01` and `FRE-.RUN-01`; with a version of one digit, as `FRE-CHECK.RUN-1`, or not of digits, as `FRE-CHECK.RUN-0A`; with a name that holds an underscore, a space or a small letter, as `FRE-CHECK.RUN_X-01`, `FRE-CHECK.RUN X-01` and `FRE-check.RUN-01`; with a prefix that holds a digit, as `FR2-CHECK.RUN-01`; and with a version of zero, as `FRE-CHECK.RUN-00`, or of three digits that begin with a zero, as `FRE-CHECK.RUN-001`. Expect each refused ([FRE-MODEL.GRAMMAR-02](../FRE/MODEL.GRAMMAR.md)).
3. Submit a change set that adds `FRE-CHECK.RUN-02` to a project that holds `FRE-CHECK.RUN-01`, then one that adds two new artifacts with the same prefix and SUBID. Expect each rejected, naming the two artifacts ([FRE-MODEL.UNIQUE-01](../FRE/MODEL.UNIQUE.md)).
4. Alter and accept artifacts at versions 01, 09, 99 and 100. Expect versions 02, 10, 100 and 101 ([FRE-MODEL.NEXTVERSION-01](../FRE/MODEL.NEXTVERSION.md)).
5. Submit a change set that changes the SUBID of an accepted artifact, and one that changes its type, neither of which keeps the earlier key as a former key. Expect each rejected ([FRE-MODEL.FORMERKEY-02](../FRE/MODEL.FORMERKEY.md)).

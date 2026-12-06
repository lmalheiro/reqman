---
version: 1
status: draft
title: Delay before breaches show
relationships:
  verify:
  - REQ-EDIT.DELAY-01
coverage:
  satisfy:
  - IMP
---

**Method:** measurement, with the desktop client on the workstation that [REQ-EDIT.DELAY-01](../REQ/EDIT.DELAY.md) names.

**Setup:** a generated specification of *A* artifacts.

**Steps:**

1. Edit an artifact so that it refers to an identifier that no artifact has. Expect the breach displayed within *V* milliseconds of the edit ([REQ-EDIT.DELAY-01](../REQ/EDIT.DELAY.md)).
2. Edit an artifact so that it closes a cycle of derivation. Expect the breach displayed within *V* milliseconds of the edit ([REQ-EDIT.DELAY-01](../REQ/EDIT.DELAY.md)).

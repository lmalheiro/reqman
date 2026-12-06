---
version: 1
status: draft
title: Rate as instances are added
relationships:
  verify:
  - REQ-ARCH.MIX-01
coverage:
  satisfy:
  - IMP
---

**Method:** measurement, on the cluster of [TC-ARCH.DEPLOY-01](ARCH.DEPLOY.md).

**Setup:** a load generator that sends requests in the mix of [REQ-ARCH.MIX-01](../REQ/ARCH.MIX.md), *R* per cent of them reads.

**Steps:**

1. Measure the highest rate that one instance sustains, then two, and so on up to the *M* of [HLR-ARCH.SCALE-01](../HLR/ARCH.SCALE.md). Expect each added instance to raise the rate by at least *N* per cent of one instance's rate ([REQ-ARCH.MIX-01](../REQ/ARCH.MIX.md)).

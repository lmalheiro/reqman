---
version: 1
status: draft
title: Graph kept fluid
relationships:
  verify:
  - REQ-VIEW.FLUID-01
coverage:
  satisfy:
  - IMP
---

**Method:** measurement, with the desktop client, and with the web client in each browser of [REQ-ARCH.BROWSERS-01](../REQ/ARCH.BROWSERS.md), on the workstation that [REQ-VIEW.FLUID-01](../REQ/VIEW.FLUID.md) names.

**Setup:** a generated graph of *G* artifacts with their relationships.

**Steps:**

1. Zoom in and out, and pan, continuously for thirty seconds, counting the frames drawn. Expect at least *F* frames in each second ([REQ-VIEW.FLUID-01](../REQ/VIEW.FLUID.md)).

---
version: 1
status: draft
title: The same checks in each tier
relationships:
  verify:
  - FDS-CHECK.PIPELINE-02
coverage:
  satisfy:
  - IMP
---

**Method:** API; surfaces; client.

**Steps:**

1. Check the sample project through the service, through `reqman check` on a working copy, and in the desktop client. Expect the three reports equal ([FDS-CHECK.PIPELINE-02](../FDS/CHECK.PIPELINE.md)).
2. Run the checks of the service with its rules in parallel, and in turn. Expect equal reports ([FDS-CHECK.PIPELINE-02](../FDS/CHECK.PIPELINE.md)).
3. Commit a file whose front matter breaks its schema. Expect the file reported by the reading ([FDS-CHECK.PIPELINE-02](../FDS/CHECK.PIPELINE.md)).
4. Request the checks of a generated specification of *A* artifacts. Expect them run as a job of the service, whose result the user receives when it ends ([FDS-CHECK.PIPELINE-02](../FDS/CHECK.PIPELINE.md)).

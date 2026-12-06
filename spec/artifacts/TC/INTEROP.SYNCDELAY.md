---
version: 1
status: draft
title: Time for a change to cross
relationships:
  verify:
  - REQ-INTEROP.SYNCDELAY-01
coverage:
  satisfy:
  - IMP
---

**Method:** measurement, with the cloud configuration and a code host in the fixtures.

**Steps:**

1. Accept a change set in the service. Expect its commit on the origin's main line within *S* seconds of the acceptance ([REQ-INTEROP.SYNCDELAY-01](../REQ/INTEROP.SYNCDELAY.md)).
2. Push a commit to the origin's main line. Expect its change set accepted in the service within *S* seconds ([REQ-INTEROP.SYNCDELAY-01](../REQ/INTEROP.SYNCDELAY.md)).
3. Repeat step 2 with the code host's report of the push dropped. Expect the change set accepted within *S* seconds ([REQ-INTEROP.SYNCDELAY-01](../REQ/INTEROP.SYNCDELAY.md)).

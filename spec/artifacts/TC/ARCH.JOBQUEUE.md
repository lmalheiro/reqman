---
version: 1
status: draft
title: Jobs leased from the store
relationships:
  verify:
  - REQ-ARCH.JOBS-01
  - FDS-ARCH.JOBQUEUE-01
coverage:
  satisfy:
  - IMP
---

**Method:** API, with two instances; and on a workstation.

**Steps:**

1. Queue a hundred jobs. Expect each answered at once with its identifier, and run once, by one of the two runners ([FDS-ARCH.JOBQUEUE-01](../FDS/ARCH.JOBQUEUE.md)).
2. Stop the instance that runs a job. Expect the other to run it once the lease has expired, counting a second attempt, and one result ([REQ-ARCH.JOBS-01](../REQ/ARCH.JOBS.md)).
3. Pause a runner for longer than its lease, then let it go on. Expect it to stop the job and write nothing, and the other runner's result to stand ([FDS-ARCH.JOBQUEUE-01](../FDS/ARCH.JOBQUEUE.md)).
4. Queue a job that fails at each attempt. Expect it marked failed at the operator's limit, with its last error in its final event ([FDS-ARCH.JOBQUEUE-01](../FDS/ARCH.JOBQUEUE.md)).
5. On a workstation, stop the process during a job and start it again. Expect the job run again ([REQ-ARCH.JOBS-01](../REQ/ARCH.JOBS.md)).

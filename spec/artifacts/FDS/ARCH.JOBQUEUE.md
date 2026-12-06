---
version: 1
status: draft
title: Jobs leased from the store
relationships:
  satisfy:
  - REQ-ARCH.JOBS-01
  trace:
  - SDS-ARCH.INSTANCE-01
  - SDS-MODEL.STORE-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Work that the service does apart from the request that asks for it runs as a job, which any instance can run, and which another runs again if the first fails ([REQ-ARCH.JOBS-01](../REQ/ARCH.JOBS.md)).

**Steps:**

1. A request that asks for long work writes a job to the store, with its kind, its project, its input and a count of attempts, and answers with the job's identifier.
2. Each instance's job runner takes the oldest queued job, or a running job whose lease has expired, in a transaction that skips the jobs that other runners are taking, and writes its own identity and a lease that ends 30 seconds later.
3. While it runs the job, the runner renews the lease every 10 seconds, and writes the job's progress as events.
4. The runner writes the job's result, marks the job done and writes its final event, in one transaction that commits only if the runner still holds the lease. A result is keyed by its job, so a job run twice leaves one result.

**Failures:** when an instance fails, its leases expire, and another runner takes its jobs at step 2, counting a further attempt. A job whose attempts reach the limit that the operator sets is marked failed, with the error of its last attempt, which its final event reports. A runner that finds, on renewing, that another runner has taken its job stops it and writes nothing. On a workstation, a job that was running when the process stopped runs again at its next start.

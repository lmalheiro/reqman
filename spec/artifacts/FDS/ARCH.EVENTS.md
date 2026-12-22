---
version: 1
status: draft
title: Events and reconnection
relationships:
  satisfy:
  - REQ-ARCH.RESUME-01
  trace:
  - SDS-ARCH.API-01
  - SDS-ARCH.INSTANCE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Events reach every client whose user may read them, and a client that loses its connection receives, once connected again, the events it missed, without any action of its user ([REQ-ARCH.RESUME-01](../REQ/ARCH.RESUME.md)).

**Steps:**

1. The transaction that accepts a change set, writes a notification or ends a job also writes its event to the store's table of events, which numbers the events of each account in sequence. When the transaction commits, the store notifies the instances.
2. On a notification, each instance reads the new events, drops the cache entries that they make stale, and sends each event to the connections whose user may read its project.
3. A client connects to the event channel with its credential, the projects it follows, and the sequence number of the last event it received. The instance sends the later events of those projects from the store, then the new ones as they come.
4. Client and instance exchange a heartbeat every 20 seconds. A client that misses two takes the connection as lost, as it does when the connection closes.
5. The client connects again through the load balancer, and so to any instance, after a delay that starts at half a second and doubles at each failure up to 30 seconds, with a random part, so that the clients of a failed instance do not all return at once. It sends the sequence number of the last event it received, and resumes at step 3.

**Failures:** the store keeps events for a period that the operator sets. A client whose last event is older than the oldest kept is told to reload, and reads its project index and its views again ([SDS-EDIT.CLIENTINDEX-03](../SDS/EDIT.CLIENTINDEX.md)). On a workstation, the one process forwards events in memory, and keeps them in its store as a service in a cloud does.

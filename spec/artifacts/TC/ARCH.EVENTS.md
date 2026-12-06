---
version: 1
status: draft
title: Events and reconnection
relationships:
  verify:
  - REQ-ARCH.RESUME-01
  - FDS-ARCH.EVENTS-01
coverage:
  satisfy:
  - IMP
---

**Method:** API, with two instances behind a load balancer; client, for the reload.

**Steps:**

1. Connect a client to one instance, and accept a change set through the other. Expect the event at the client, and at no client of a user who may not read the project ([FDS-ARCH.EVENTS-01](../FDS/ARCH.EVENTS.md)).
2. Stop the client's instance while change sets are accepted. Expect the client to connect again to the other instance, with no action of its user, and to receive each event it missed, once and in order ([REQ-ARCH.RESUME-01](../REQ/ARCH.RESUME.md)).
3. Drop the heartbeats of a connection without closing it. Expect the client to take it as lost after two missed heartbeats ([FDS-ARCH.EVENTS-01](../FDS/ARCH.EVENTS.md)).
4. Stop an instance that holds a hundred clients. Expect their delays before connecting again to start at half a second, to double up to thirty seconds, and to be spread rather than equal ([FDS-ARCH.EVENTS-01](../FDS/ARCH.EVENTS.md)).
5. Connect a client whose last event is older than the oldest kept. Expect it told to reload, and its project index and views read again ([FDS-ARCH.EVENTS-01](../FDS/ARCH.EVENTS.md)).

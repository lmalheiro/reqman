---
version: 1
status: draft
title: Messages and notifications
relationships:
  satisfy:
  - ADR-COLLAB.THREADS-01
  trace:
  - FDS-ARCH.EVENTS-01
  - FDS-MODEL.OPENITEMS-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Threads and their messages are records ([ADR-COLLAB.THREADS-01](../ADR/COLLAB.THREADS.md)). The notifications they cause reach users through the event channel, a list, and e-mail.

**Steps:**

1. Opening a thread writes a record that names its artifact by key. Posting writes a message record, which follows the thread's latest record and names the artifact's version when it was posted ([FRE-COLLAB.THREADVERSIONS-01](../FRE/COLLAB.THREADVERSIONS.md)).
2. The service reads the mentions in the message's text: a user name after an at sign, of a user who may read the project.
3. It writes a notification for each user mentioned and each user who has posted in the thread, except the author, and sends each through the event channel to that user's connected clients.
4. Where the operator has set up an e-mail relay and the user has asked for e-mail, a job sends the notification by e-mail, and tries again if the relay fails.
5. Users see their notifications in a list. A notification that its reader marks as seen is removed.
6. Resolving a thread, and reopening it, write records that follow its latest record ([FRE-COLLAB.THREADRESOLVE-01](../FRE/COLLAB.THREADRESOLVE.md)).

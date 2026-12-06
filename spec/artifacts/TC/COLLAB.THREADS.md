---
version: 1
status: draft
title: Threads and notifications
relationships:
  verify:
  - FRE-COLLAB.THREADVERSIONS-01
  - FRE-COLLAB.MENTION-01
  - FRE-COLLAB.THREADRESOLVE-01
  - FDS-COLLAB.THREADS-01
coverage:
  satisfy:
  - IMP
---

**Method:** API, with a mail relay in the fixtures.

**Steps:**

1. Post in a thread on an artifact at version 01, give the artifact a new version, and post again. Expect the thread with version 02, each message marked with its version ([FRE-COLLAB.THREADVERSIONS-01](../FRE/COLLAB.THREADVERSIONS.md)).
2. Post a message that mentions a user, in a thread where two others have posted, one of them the message's author. Expect a notification for the user mentioned and the other poster, none for the author, each sent to that user's connected clients ([FRE-COLLAB.MENTION-01](../FRE/COLLAB.MENTION.md), [FDS-COLLAB.THREADS-01](../FDS/COLLAB.THREADS.md)).
3. Mention a user who may not read the project. Expect no notification ([FDS-COLLAB.THREADS-01](../FDS/COLLAB.THREADS.md)).
4. With a user who asked for e-mail, make the relay fail once. Expect the notification sent by e-mail at the second attempt; mark it as seen, and expect it removed from the list ([FDS-COLLAB.THREADS-01](../FDS/COLLAB.THREADS.md)).
5. Resolve the thread, then reopen it. Expect it resolved, then open ([FRE-COLLAB.THREADRESOLVE-01](../FRE/COLLAB.THREADRESOLVE.md)).

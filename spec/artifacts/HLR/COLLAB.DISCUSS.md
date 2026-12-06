---
version: 1
status: draft
title: Discussion threads
coverage:
  refine:
  - UC-COLLAB.DISCUSS-01: Show users, human and agent, discussing an artifact or a change set in a thread until the question is settled.
  deriveReqt:
  - FRE-COLLAB.THREADVERSIONS-01: Settle that a thread follows its artifact through its later versions, each message marked with the version it was posted on.
  - FRE-COLLAB.THREADRESOLVE-01: Let a user mark a thread resolved, and reopen it.
  - FRE-COLLAB.MENTION-01: Notify the users that a message mentions, and those who take part in its thread.
---

reqman shall let users post messages, and replies to them, in threads attached to an artifact or a change set, recording the author and the time of each message.

*Rationale:* the stakeholder wants threads of reqman's own rather than the review comments of a version-control host, which attach to lines of a file rather than to artifacts. The first release that meets this requirement can offer plain threads; notifications, mentions and the resolution of a thread can follow as derived requirements. Whether a thread follows its artifact from one version to the next is for those requirements to settle too.

---
version: 1
status: draft
title: Asking before LaTeX draws
relationships:
  satisfy:
  - ADR-VIEW.CONSENT-01
  - REQ-VIEW.CONSENT-01
  trace:
  - FDS-VIEW.PICTURE-03
  - FDS-EDIT.NEWSPEC-02
  - FDS-TENANT.ENTRY-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Where the system does not hold LaTeX as [FDS-VIEW.PICTURE-03](VIEW.PICTURE.md) has it, the user of the workstation settles whether LaTeX draws a specification ([ADR-VIEW.CONSENT-01](../ADR/VIEW.CONSENT.md)).

**Steps:**

1. reqman starts each run of LaTeX within the confinement, also the one that reads the preamble ahead of the first drawing. Where the system cannot hold the run, reqman starts it all the same only if the specification is on the list of those that the user allowed. Otherwise LaTeX does not start, and the client learns that the drawing waits for the user, and what the system lacks.
2. In the place of the picture, the client shows that reqman asks first, with a button, and the source of the drawing. The button opens the question. It says that LaTeX runs the macros of the specification, that nothing on this system keeps them from reading any file of the user's, and why; and it advises to agree only to a specification of people whom the user trusts.
3. When the user agrees, reqman puts the main file on the list, by its full path. The list is `trusted.toml`, in the user's data directory. The client asks again for each drawing on display, and for the others once they show.
4. reqman reads the list for each drawing. Once the user has taken a line out of it, the question comes back.
5. A specification that reqman starts on such a system goes on the list at once ([FDS-EDIT.NEWSPEC-02](EDIT.NEWSPEC.md)).

**Failures:** where the list cannot be read or written, the answer counts until reqman ends, and the client says so. Where the machine lacks LaTeX, reqman names what is missing, and asks nothing.

**Invariants:** only the user of the workstation puts a specification on the list. The request of a person who signed in ([FDS-TENANT.ENTRY-02](TENANT.ENTRY.md)) is refused, and nothing is drawn for them on such a system. The examples of the help take no answer, since reqman wrote them. Where the system holds LaTeX, reqman asks nothing, and writes no list.

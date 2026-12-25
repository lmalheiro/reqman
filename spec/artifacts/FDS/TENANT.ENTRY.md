---
version: 2
status: draft
title: Entry to a workstation
relationships:
  satisfy:
  - ADR-TENANT.PASSWORD-01
  - REQ-TENANT.REACH-01
  trace:
  - SDS-ARCH.WORKSTATION-03
  - FDS-TENANT.AUTHORISE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The user of a workstation opens its service to other machines, for one specification and for the people whom they name ([ADR-TENANT.PASSWORD-01](../ADR/TENANT.PASSWORD.md)).

**Steps:**

1. Naming people: a command of the program adds a person to the list of a specification, by a name and a role. It draws a password of 20 letters and digits, 100 random bits, shows it once, and keeps its SHA-256 digest. Other commands give a person another role, draw a new password, and take a person off. The list lies in the user's data directory, outside every repository, where only the user can read it.
2. Opening: the user starts the service with the address at which browsers reach it. reqman takes an address with TLS, or, to try it out, one of the workstation itself. It listens on the loopback interface, on the port to which the user's proxy hands the requests. It does not start if that port is taken, or if nobody is on the list.
3. Signing in: whoever has no session gets a page that asks for a name and a password, and tells nothing of the specification. If the two are right, the service opens a session: it draws a secret of 256 bits, keeps its digest, and sets the secret in a cookie, which the browser sends to this address alone, over TLS, and shows to no script. A wrong name and a wrong password get the same answer.
4. Each request: the service refuses a request that names another host than the address, and one without a session. It reads the person's entry in the list again, and refuses an operation that the role there does not allow, with the role that does ([FDS-TENANT.AUTHORISE-01](TENANT.AUTHORISE.md)). It also refuses a request for data without a header that only its own page sends, since a browser sends the cookie with the requests of other sites' pages too.
5. The end of a session: when the person signs out; when nobody has used it for the period that the user sets, 12 hours by default, not counting what an open page asks by itself; after 30 days; and once the person is off the list or has a new password.
6. Limits: a connection brings one request. Its head and its body each have a time and a size, small ones as long as the sender has not signed in. Up to 512 connections are open at a time, and drawings take up to 8 of the 32 requests that the service works on at once. LaTeX draws only within the confinement of [FDS-VIEW.PICTURE-03](VIEW.PICTURE.md), and for a reader only what the specification holds.
7. The page: it says who is signed in, and offers them only the operations of their role ([FRE-TENANT.OFFERED-01](../FRE/TENANT.OFFERED.md)), which it asks for every two seconds. Who signs out with edits unsaved has the browser keep them or discard them. It shows the ones it keeps to nobody who signs in there under another name.

**Reach:** the service sends no file but those of its page, which are part of the program, and the PDF of the specification ([FDS-VIEW.DOWNLOAD-02](VIEW.DOWNLOAD.md)). An author's edit brings no input into the sources ([FDS-EDIT.INPLACE-04](EDIT.INPLACE.md)), so the service reads no file on their behalf that it did not read before, and LaTeX is confined. The page is not told in which directory of the workstation the files lie. The PDF is sent as it was built, though, and its links to source code name that directory where the project's repository is on no code host.

**Failures:** if the list cannot be read, the service lets nobody in, those with a session included. It tells them that it cannot, and the user why. When it stops, every session ends.

**Invariants:**

- What people write is shown as text: it adds no element and no script to a page, and its links lead to web pages and mail addresses, or nowhere.
- A person takes back only their own edits.
- The service's output tells the user who signed in and out, who saved what, and what was refused; the last at most once a minute, since a stranger can cause it at any rate. It never holds a password.

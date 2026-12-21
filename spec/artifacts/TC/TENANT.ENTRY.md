---
version: 1
status: draft
title: Entry to a workstation
relationships:
  verify:
  - FRE-TENANT.NAMED-01
  - REQ-TENANT.REACH-01
  - FDS-TENANT.ENTRY-02
coverage:
  satisfy:
  - IMP
---

**Method:** API, as a proxy hands the requests on; client, for the page.

**Setup:** a small specification that holds a diagram, open to other machines at an address with TLS; a file outside the specification's directory.

**Steps:**

1. Open the service while nobody is on the list, with an address without TLS, and on a port that is taken. Expect each refused, with the reason ([FDS-TENANT.ENTRY-02](../FDS/TENANT.ENTRY.md)).
2. Without a session, request the page, each of its files, the specification's data and a path that does not exist, then the page under another host. Expect the page to sign in for the first, the rest refused, and nothing of the specification in any answer ([FRE-TENANT.NAMED-01](../FRE/TENANT.NAMED.md)).
3. Sign in with a wrong name, with a wrong password, and with both right but typed in capitals and without hyphens. Expect the first two refused with the same answer, and a session from the third. Read the list. Expect no password in it, and only the user able to read it ([FDS-TENANT.ENTRY-02](../FDS/TENANT.ENTRY.md)).
4. Send the session's cookie without the header of the service's page, and send a sign-in from the page of another site. Expect both refused ([FDS-TENANT.ENTRY-02](../FDS/TENANT.ENTRY.md)).
5. As a reader and as an author, request each operation, and have a diagram of one's own drawn. Expect what the role allows served, and the rest refused, with the role that it takes. Exchange the two roles between two requests. Expect the second request answered by the new role ([FDS-TENANT.ENTRY-02](../FDS/TENANT.ENTRY.md)).
6. End a session in each of the ways that the design lists. Expect the next request refused. Make the list unreadable. Expect everybody refused, and the reason in the service's output alone ([FDS-TENANT.ENTRY-02](../FDS/TENANT.ENTRY.md)).
7. As two authors, save one edit each, then take back the one made first, as its author. Expect the other author's edit kept. Read the service's output. Expect who saved what, and no password ([FDS-TENANT.ENTRY-02](../FDS/TENANT.ENTRY.md)).
8. Hold 60 requests half sent, and send one that declares a terabyte. Expect an author served within 3 seconds, and the large request refused ([FDS-TENANT.ENTRY-02](../FDS/TENANT.ENTRY.md)).
9. As an author, bring an input of the file outside the specification into each field of an artifact, in turn, and draw a passage that embeds the file. Expect each refused, the sources as they were, and nothing of the file in an answer ([REQ-TENANT.REACH-01](../REQ/TENANT.REACH.md)).
10. As an author, save a body that holds HTML, a script, and a link of each scheme that browsers know. Open it as a reader, and follow the links. Expect the text as it was written, links to web pages and mail addresses alone, and no script run ([FDS-TENANT.ENTRY-02](../FDS/TENANT.ENTRY.md)).
11. Open the page as a reader. Expect no edit offered. Make the reader an author, and expect the edits offered without another sign-in. Leave an edit unsaved, sign out and have it kept, and sign in under another name, then under the first. Expect the edit shown under the first name alone ([FRE-TENANT.OFFERED-01](../FRE/TENANT.OFFERED.md), [FDS-TENANT.ENTRY-02](../FDS/TENANT.ENTRY.md)).

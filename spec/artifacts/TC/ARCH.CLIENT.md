---
version: 1
status: draft
title: Front end, shell and hosts
relationships:
  verify:
  - REQ-ARCH.SHELL-01
  - REQ-ARCH.WEBOPS-01
  - SDS-ARCH.CLIENT-01
coverage:
  satisfy:
  - IMP
---

**Method:** inspection, with scripted steps; client.

**Steps:**

1. Search the front end's code for calls to the desktop shell outside the `Shell` trait. Expect none ([REQ-ARCH.SHELL-01](../REQ/ARCH.SHELL.md)).
2. Compare the front end that the service serves with the one in the desktop package. Expect the same build ([SDS-ARCH.CLIENT-01](../SDS/ARCH.CLIENT.md)).
3. List the operations that each client offers, as the client tests record them. Expect the web client to offer each operation of the desktop client, except those on a clone of a repository ([REQ-ARCH.WEBOPS-01](../REQ/ARCH.WEBOPS.md)).
4. In a browser, call each capability of the `Shell` trait that the browser lacks. Expect it answered as unsupported ([SDS-ARCH.CLIENT-01](../SDS/ARCH.CLIENT.md)).

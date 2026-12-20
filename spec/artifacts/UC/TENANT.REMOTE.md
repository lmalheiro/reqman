---
version: 1
status: draft
title: Work from another device
relationships:
  refine:
  - HLR-TENANT.REMOTE-01
  - HLR-ARCH.PHONE-01
coverage:
  verify:
  - TC
---

A developer works from a phone on the specification that is open on their workstation, and lets a colleague read it.

**Actors:** a developer, who runs the service on their workstation; a colleague.

**Main flow:**

1. On the workstation, the developer names themselves as an author of the specification and the colleague as a reader, and hands the colleague what they need to sign in.
2. The developer starts the service, and gives it the address at which it is reached from the internet.
3. On the phone, the developer opens the address, signs in, and finds the specification as the workstation has it.
4. The developer edits an artifact there. The files on the workstation hold the edit at once.
5. The colleague signs in on their own machine, and reads the artifact as edited. The client offers the colleague no edit.
6. The developer takes the colleague off again. The colleague's next request is refused.
7. Back at the workstation, the developer reviews in the repository what was edited, commits it, and stops the service. Nothing answers at the address any more.

**Alternative flows:**

- Somebody else finds the address. They are asked to sign in, and learn nothing of the specification, not even its title.
- The colleague requests an edit without the client. reqman refuses it, and names the role that it takes.

**Outcome:** the specification was read and edited from other machines by the people whom the developer named, and by nobody else.

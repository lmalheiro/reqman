---
version: 1
status: draft
title: Working from another device
relationships:
  verify:
  - UC-TENANT.REMOTE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** a workstation with a specification in a clone, and a proxy that answers at an address over TLS; a phone, and a second machine.

**Steps:**

1. Main flow, steps 1 and 2: name an author and a reader, and start the service with the address. Expect a password shown for each, and the two names in the service's output.
2. Main flow, step 3: open the address on the phone, and sign in as the author. Expect the specification as on the workstation, and nothing that the phone's window cuts off.
3. Main flow, step 4: edit an artifact on the phone. Expect the edit in the workstation's files.
4. Main flow, step 5: sign in as the reader on the second machine. Expect the artifact as edited, and no edit offered.
5. Main flow, step 6: take the reader off the list. Expect the reader's next request refused.
6. Main flow, step 7: list the changes in the clone, then stop the service. Expect the edit among the changes, not yet committed, and no answer at the address.
7. Alternative flow, somebody else: open the address, and do not sign in. Expect a page that asks for a name and a password, and holds no word of the specification.
8. Alternative flow, a reader's edit without the client: expect it refused, with the role that it takes.

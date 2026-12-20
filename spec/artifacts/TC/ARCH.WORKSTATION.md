---
version: 2
status: draft
title: The service on a workstation
relationships:
  verify:
  - REQ-ARCH.SINGLE-01
  - REQ-ARCH.LOCALREPO-01
  - SDS-ARCH.WORKSTATION-03
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop client, under each system of [REQ-ARCH.OSLIST-01](../REQ/ARCH.OSLIST.md); inspection, with scripted steps.

**Steps:**

1. Start the desktop client. Expect one reqman process, with its store in the user's data directory, and no other service started ([REQ-ARCH.SINGLE-01](../REQ/ARCH.SINGLE.md)).
2. Connect to the process from another machine. Expect it refused: the process listens on the loopback interface alone ([SDS-ARCH.WORKSTATION-03](../SDS/ARCH.WORKSTATION.md)).
3. Read the file that names the port and the secret, as the user and as another user. Expect it readable by the user alone, and its secret drawn again at each start ([SDS-ARCH.WORKSTATION-03](../SDS/ARCH.WORKSTATION.md)).
4. Run a command, and the MCP server for an agent. Expect each to find the process through the file, the command to authenticate with the file's secret, and the MCP server with the agent's token ([SDS-ARCH.WORKSTATION-03](../SDS/ARCH.WORKSTATION.md)).
5. Open a project from a clone, and carry out each operation that the desktop client offers. Expect each to work on the clone ([REQ-ARCH.LOCALREPO-01](../REQ/ARCH.LOCALREPO.md)).
6. Watch the process's network traffic during the steps above. Expect connections only to the remotes of the clone and of its dependencies ([SDS-ARCH.WORKSTATION-03](../SDS/ARCH.WORKSTATION.md)).

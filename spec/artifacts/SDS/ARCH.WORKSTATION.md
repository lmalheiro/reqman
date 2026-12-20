---
version: 3
status: draft
title: The service on a workstation
relationships:
  satisfy:
  - ADR-ARCH.TIERS-01
  - ADR-ARCH.STORAGE-03
  - ADR-TENANT.AUTH-02
  - REQ-ARCH.SINGLE-01
  - REQ-ARCH.LOCALREPO-01
  trace:
  - SDS-ARCH.INSTANCE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

On a workstation, the service is one process of the reqman program, run by the user. It needs no other service: its store is an SQLite database in the user's data directory ([REQ-ARCH.SINGLE-01](../REQ/ARCH.SINGLE.md)).

**Elements:**

- The process listens on the loopback interface only, on a port that the system assigns, or on one that the user names for a proxy in front of it ([FDS-TENANT.ENTRY-01](../FDS/TENANT.ENTRY.md)). It writes the port and a secret, drawn at random at each start, to a file in the user's runtime directory that only the user can read ([ADR-TENANT.AUTH-02](../ADR/TENANT.AUTH.md)).
- The desktop client and the reqman program's commands read that file to find the service and to authenticate to it. The MCP server reads it to find the service only, and authenticates with the token of the agent that runs it ([ADR-TENANT.AUTH-02](../ADR/TENANT.AUTH.md)). The desktop shell starts the process when the file names none that answers.
- The store holds the agents' tokens, the jobs, the events and the caches. From the release after the bootstrap release, it also holds the logs and records of the projects that the user keeps in the service.
- Clones: the user opens a project by choosing the directory of a clone of its repository. The service records the clone's path and reads the specification from it: the main line as the project's accepted state, and the working tree for the user's drafts ([FDS-INTEROP.MAINLINE-02](../FDS/INTEROP.MAINLINE.md), [FDS-COLLAB.REVIEW-02](../FDS/COLLAB.REVIEW.md)).
- One account, of the user who runs the process. Agents obtain their tokens from it as from a service in a cloud. The user may let other people in to a specification that is open there ([FDS-TENANT.ENTRY-01](../FDS/TENANT.ENTRY.md)).

**Invariants:** every operation of the desktop client applies to a project opened from a clone ([REQ-ARCH.LOCALREPO-01](../REQ/ARCH.LOCALREPO.md)). The process reaches the network only to fetch from and push to the remotes of its clones and of the specifications they depend on.

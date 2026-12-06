---
version: 1
status: draft
title: Extensions and their host
relationships:
  verify:
  - SDS-CODE.EXTENSIONS-01
  - SDS-CODE.MODEL-01
  - FRE-CODE.TRANSFOUND-01
  - FRE-CODE.PARTIAL-01
  - FRE-CODE.DESCRIPTORS-01
  - REQ-CODE.SANDBOX-01
coverage:
  satisfy:
  - IMP
---

**Method:** API, with extensions built for the tests.

**Steps:**

1. Add to a running service an extension that reads a small language, and read a repository in that language. Expect the extension loaded without a restart, and a model of code in the published format, each element with its file and lines ([SDS-CODE.EXTENSIONS-01](../SDS/CODE.EXTENSIONS.md), [SDS-CODE.MODEL-01](../SDS/CODE.MODEL.md)).
2. Read a repository with an extension that finds transitions in the code, where markers declare others. Expect both shown, those found marked apart ([FRE-CODE.TRANSFOUND-01](../FRE/CODE.TRANSFOUND.md)).
3. Read a repository with an extension that fails on one file. Expect the views drawn from the rest, naming that file ([FRE-CODE.PARTIAL-01](../FRE/CODE.PARTIAL.md)).
4. Read a Dockerfile, a Compose file, Kubernetes manifests, and a format of descriptors that a test extension adds. Expect the nodes and programs of each in the model ([FRE-CODE.DESCRIPTORS-01](../FRE/CODE.DESCRIPTORS.md)).
5. Load an extension that imports an interface of WASI for files, sockets, the environment or processes. Expect it refused. Run one that asks the host's file interface for a path outside the repository. Expect the request refused ([REQ-CODE.SANDBOX-01](../REQ/CODE.SANDBOX.md)).
6. Run an extension that exceeds its memory limit, and one that exceeds its time limit. Expect each stopped, and its files reported as left out ([SDS-CODE.EXTENSIONS-01](../SDS/CODE.EXTENSIONS.md)).

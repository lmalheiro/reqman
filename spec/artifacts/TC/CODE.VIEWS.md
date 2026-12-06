---
version: 1
status: draft
title: Building the source-code views
relationships:
  verify:
  - FRE-CODE.EXTERNAL-01
  - FRE-CODE.PKGOPEN-01
  - FRE-CODE.ROLLUP-01
  - FRE-CODE.DEPLOYMAP-01
  - SDS-CODE.VIEWKINDS-01
  - FDS-CODE.VIEWBUILD-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop and the web client; API.

**Setup:** the Rust workspace of [TC-CODE.RUSTREAD-01](CODE.RUSTREAD.md), whose code cites artifacts, with a type of states and its transition markers, a Compose file and Kubernetes manifests.

**Steps:**

1. Open the package view, then hide and show the outside packages. Expect the workspace's packages and their dependencies as dashed arrows, and the outside packages in a group of their own, hidden and shown ([FRE-CODE.EXTERNAL-01](../FRE/CODE.EXTERNAL.md), [SDS-CODE.VIEWKINDS-01](../SDS/CODE.VIEWKINDS.md)).
2. Open a package. Expect its modules and the dependencies between them ([FRE-CODE.PKGOPEN-01](../FRE/CODE.PKGOPEN.md)).
3. Expect on each package and module the artifacts that the elements inside it implement or verify ([FRE-CODE.ROLLUP-01](../FRE/CODE.ROLLUP.md)).
4. Open a function's sequence view. Expect a lifeline for each type or module that its calls reach, in the order of their first calls, and the messages in the order of the calls ([SDS-CODE.VIEWKINDS-01](../SDS/CODE.VIEWKINDS.md), [FDS-CODE.VIEWBUILD-01](../FDS/CODE.VIEWBUILD.md)).
5. Open the state machine view of the type of states. Expect its states as rounded boxes, and its transitions as arrows labelled with their functions ([SDS-CODE.VIEWKINDS-01](../SDS/CODE.VIEWKINDS.md)).
6. Open the deployment view. Expect the machines, containers and workloads as nodes, the programs that they run as deployed artifacts, and the connections as communication paths ([FRE-CODE.DEPLOYMAP-01](../FRE/CODE.DEPLOYMAP.md)).
7. Follow an element of each view to its source. Expect its file and lines at the revision read; and expect the omissions of the model named beside each view ([FDS-CODE.VIEWBUILD-01](../FDS/CODE.VIEWBUILD.md)).

---
version: 1
status: draft
title: Deployment on Kubernetes
relationships:
  verify:
  - REQ-ARCH.CLOUDS-01
  - REQ-ARCH.REPLICA-01
  - SDS-ARCH.DEPLOY-02
coverage:
  satisfy:
  - IMP
---

**Method:** inspection, with scripted steps, on clusters of each version of Kubernetes that its project supports, with each version of PostgreSQL that its project supports.

**Steps:**

1. Deploy the release's manifests. Expect several instances on separate nodes, and the API tests passed against the deployment ([REQ-ARCH.CLOUDS-01](../REQ/ARCH.CLOUDS.md), [SDS-ARCH.DEPLOY-02](../SDS/ARCH.DEPLOY.md)).
2. Read the manifests and the image. Expect no facility of one cloud provider, and the program run by a user other than the superuser ([SDS-ARCH.DEPLOY-02](../SDS/ARCH.DEPLOY.md)).
3. Update to a later release while clients make requests. Expect the migration Job to run before the new instances start, each new instance ready before an old one stops, and no request failed ([SDS-ARCH.DEPLOY-02](../SDS/ARCH.DEPLOY.md)).
4. Drain the node of one instance. Expect at least one instance kept running, its clients told to connect again, and the stopped instance taking no job ([SDS-ARCH.DEPLOY-02](../SDS/ARCH.DEPLOY.md)).
5. Commit a transaction, then stop the primary database's machine. Expect the transaction on the standby that takes over, and the database's settings to require a standby's write before each commit; and expect no instance on the database's machines ([REQ-ARCH.REPLICA-01](../REQ/ARCH.REPLICA.md)).

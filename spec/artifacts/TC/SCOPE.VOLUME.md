---
version: 1
status: draft
title: Check time at agent volume
relationships:
  verify:
  - REQ-SCOPE.VOLUME-01
coverage:
  satisfy:
  - IMP
---

**Method:** measurement, on the machine that [REQ-SCOPE.VOLUME-01](../REQ/SCOPE.VOLUME.md) names.

**Setup:** a generated specification of *A* artifacts in a repository, with source code that cites them; and a pull request that alters *C* of its artifacts and *L* lines of its source code.

**Steps:**

1. Run the CI check of the pull request with the result of its base in the cache. Expect the check's result within *K* seconds of its start ([REQ-SCOPE.VOLUME-01](../REQ/SCOPE.VOLUME.md)).
2. Run it again with an empty cache. Expect the check's result within *K* seconds of its start ([REQ-SCOPE.VOLUME-01](../REQ/SCOPE.VOLUME.md)).

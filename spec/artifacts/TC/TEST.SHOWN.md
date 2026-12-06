---
version: 1
status: draft
title: Results on graphs, documents, agents
relationships:
  verify:
  - FRE-TEST.MARK-01
  - FRE-TEST.DOCRESULTS-01
  - FRE-TEST.AGENTRESULTS-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop and the web client; API; surfaces.

**Setup:** the sample project, with a run in which test cases are passed, failed and not run.

**Steps:**

1. Open the graph. Expect each test case marked with its latest result ([FRE-TEST.MARK-01](../FRE/TEST.MARK.md)).
2. Publish the specification. Expect each test case with its latest result, and the revision and time of the run ([FRE-TEST.DOCRESULTS-01](../FRE/TEST.DOCRESULTS.md)).
3. As an agent, request a test case, and a requirement that test cases verify. Expect with each the results that the client shows ([FRE-TEST.AGENTRESULTS-01](../FRE/TEST.AGENTRESULTS.md)).

---
version: 1
status: draft
title: Stale citations and source links
relationships:
  verify:
  - FRE-CODE.CITEFIX-01
  - FRE-CODE.CITEDEPRECATED-01
  - FRE-CODE.SOURCELINK-01
coverage:
  satisfy:
  - IMP
---

**Method:** API, with a repository in the fixtures.

**Steps:**

1. Cite an artifact at version 01 after it has taken version 02. Expect the citation reported with version 02 ([FRE-CODE.CITEFIX-01](../FRE/CODE.CITEFIX.md)).
2. Cite a deprecated artifact. Expect the citation reported with its file and line ([FRE-CODE.CITEDEPRECATED-01](../FRE/CODE.CITEDEPRECATED.md)).
3. Follow the link of a citation, with the project's link template set to a repository's web view, then with none. Expect the citation's file and line at the revision read: in the web view, then in the local copy ([FRE-CODE.SOURCELINK-01](../FRE/CODE.SOURCELINK.md)).

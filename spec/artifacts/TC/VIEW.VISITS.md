---
version: 1
status: draft
title: Going back and forth
relationships:
  verify:
  - FRE-VIEW.BACK-01
  - FRE-VIEW.FORWARD-01
  - FDS-VIEW.RETURN-01
coverage:
  satisfy:
  - IMP
---

**Method:** client; crate tests of the front end, for the notes of the history.

**Steps:**

1. Open a section, then an artifact, centre the graph on the artifact, then open a second artifact. Go back. Expect the first artifact, with the graph centred on it. Go back again. Expect the section ([FRE-VIEW.BACK-01](../FRE/VIEW.BACK.md)).
2. Go forward twice. Expect the first artifact, then the second, each with the graph as it was ([FRE-VIEW.FORWARD-01](../FRE/VIEW.FORWARD.md)).
3. Go back, then open a third artifact. Expect nothing to go forward to ([FRE-VIEW.FORWARD-01](../FRE/VIEW.FORWARD.md)).
4. Open two artifacts, delete the first, and go back. Expect it passed over ([FRE-VIEW.BACK-01](../FRE/VIEW.BACK.md)).
5. Open sixty artifacts one after the other, and go back as far as the page leads. Expect at least the last fifty, the latest first ([FRE-VIEW.BACK-01](../FRE/VIEW.BACK.md)).
6. Go back with the page's button, forward with the browser's, back with the browser's, and load the page again. At each step, expect the page's buttons to name, and to lead to, the artifacts before and after the one displayed ([FDS-VIEW.RETURN-01](../FDS/VIEW.RETURN.md)).

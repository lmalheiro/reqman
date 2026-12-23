---
version: 1
status: draft
title: A domain drawn in the document
relationships:
  verify:
  - FRE-VIEW.DOCDOMAIN-01
  - FDS-VIEW.DOCDOMAIN-01
coverage:
  satisfy:
  - IMP
---

**Method:** inspection, with scripted steps, of a published document and of a client.

**Steps:**

1. Write a specification with a domain whose artifacts hold relationships of every kind among them, one relationship to another domain, one artifact whose obligations are all met and one with an obligation unmet. Ask for the domain's diagram in a section's text, and publish. Expect, at that place, one card for each of the domain's artifacts, in the columns of the chains of relationships, with the identifier, the status, the sign of the coverage and the title; a line for each relationship within the domain; a count of one on the card whose relationship leads out of it; and a legend ([FRE-VIEW.DOCDOMAIN-01](../FRE/VIEW.DOCDOMAIN.md), [FDS-VIEW.DOCDOMAIN-01](../FDS/VIEW.DOCDOMAIN.md)).
2. Select a card in the PDF. Expect its artifact shown ([FDS-VIEW.DOCDOMAIN-01](../FDS/VIEW.DOCDOMAIN.md)).
3. Ask for the diagram of a domain with more than fourteen artifacts of one column. Expect several parts, with one figure number and one caption, continued, and each artifact in one part alone ([FDS-VIEW.DOCDOMAIN-01](../FDS/VIEW.DOCDOMAIN.md)).
4. Open the section in a client. Expect the parts drawn in the text, one under another ([FDS-VIEW.DOCDOMAIN-01](../FDS/VIEW.DOCDOMAIN.md)).
5. Ask for a domain that no artifact belongs to, and publish. Expect a document that says so in the place of the diagram, and a warning ([FDS-VIEW.DOCDOMAIN-01](../FDS/VIEW.DOCDOMAIN.md)).

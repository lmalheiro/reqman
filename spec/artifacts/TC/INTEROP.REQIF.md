---
version: 1
status: draft
title: Exchanging ReqIF files
relationships:
  verify:
  - FRE-INTEROP.TOOLS-01
  - FRE-INTEROP.ROUNDTRIP-01
  - FRE-INTEROP.EXCHLOSS-01
  - FDS-INTEROP.REQIF-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library, with files that each tool of the list *T* wrote; and, once per release of reqman, an exchange by hand with each tool.

**Steps:**

1. Export the sample project. Expect a file valid against the schema of ReqIF 1.2, with a type per artifact type, a relation type per relationship kind, and the sections' tree ([FDS-INTEROP.REQIF-01](../FDS/INTEROP.REQIF.md)).
2. Export it again after an artifact takes a new version. Expect each object's identifier unchanged ([FDS-INTEROP.REQIF-01](../FDS/INTEROP.REQIF.md)).
3. For each tool of the list, import the file that the tool wrote back with two artifacts altered, one through its Markdown and one through its XHTML, and one artifact added. Expect each matched to the artifact it left as, both alterations taken, the new artifact added, and all three in one change set ([FRE-INTEROP.ROUNDTRIP-01](../FRE/INTEROP.ROUNDTRIP.md), [FRE-INTEROP.TOOLS-01](../FRE/INTEROP.TOOLS.md)).
4. Expect, for the export and for each import, what of each artifact the exchange could not carry reported ([FRE-INTEROP.EXCHLOSS-01](../FRE/INTEROP.EXCHLOSS.md)).
5. By hand, export to each tool, alter an artifact there, and import it back. Expect the alteration as a change set ([FRE-INTEROP.TOOLS-01](../FRE/INTEROP.TOOLS.md)).

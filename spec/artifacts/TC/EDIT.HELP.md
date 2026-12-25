---
version: 1
status: draft
title: Reading the help
relationships:
  verify:
  - UC-EDIT.HELP-01
  - FRE-EDIT.HELPREACH-01
  - FRE-EDIT.HELPLATEX-01
  - FRE-EDIT.HELPUSE-01
  - FRE-EDIT.HELPHERE-01
  - FDS-EDIT.HELP-01
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of the service and of the page; client, on Debian 13 and on Windows 11, without a network.

**Setup:** a small specification; a shared editor with a reader signed in.

**Steps:**

1. In the desktop client, in a web browser and as the reader, with an unsaved edit in the form where one may edit, open the menu of help, and choose a page; then press F1. Expect the page in place of the graph, and the form as it was left. Close the help. Expect the graph back ([FRE-EDIT.HELPREACH-01](../FRE/EDIT.HELPREACH.md)).
2. For each construct that [FRE-EDIT.HELPLATEX-01](../FRE/EDIT.HELPLATEX.md) lists, expect a page that shows its LaTeX and what that gives. Expect every example drawn without an error.
3. For each entry of the list of keys and of the menus, expect the page on the clients to name it, with its control or its key ([FRE-EDIT.HELPUSE-01](../FRE/EDIT.HELPUSE.md)).
4. Without a network, open each page. Expect it whole, its pictures included, and the menu to name the release that `reqman --version` names ([FRE-EDIT.HELPHERE-01](../FRE/EDIT.HELPHERE.md)).
5. Go from one page of help to another, then back and forward with the browser's arrows. Expect each page in turn ([FDS-EDIT.HELP-01](../FDS/EDIT.HELP.md)).

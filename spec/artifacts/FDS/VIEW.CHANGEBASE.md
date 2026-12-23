---
version: 1
status: draft
title: Showing the base of the changes
relationships:
  satisfy:
  - ADR-COLLAB.CHANGESETS-01
  trace:
  - FDS-INTEROP.NOTICE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

In the bootstrap release, the draft is the working copy of the repository, and the accepted state is the main line where the branch at hand left it ([ADR-COLLAB.CHANGESETS-01](../ADR/COLLAB.CHANGESETS.md)). The page of a client on a workstation names both at its top, and tells more of them on request.

**Steps:**

1. The service finds the main line: the first branch that the repository holds of those that the project file names, or else of `main` and `master`, taking the copy fetched from the origin before the repository's own. The base is the last commit that the main line and the commit checked out share. Without a main line, the base is the commit checked out.
2. With the base, the service notes the branch checked out, or that none is, the commit checked out, and how many commits it and the main line each hold since the base. It notes them again whenever it reads the specification again ([FDS-INTEROP.NOTICE-01](INTEROP.NOTICE.md)), and the revision goes up when one of them has changed.
3. The bar at the top of the page names the branch, or else the commit, beside the main line ([FRE-VIEW.CHANGEBASE-01](../FRE/VIEW.CHANGEBASE.md)). Without a base, it says that nothing is compared.
4. When the user selects it, a sheet says what is compared with what: the main line at the base, where the branch left it; the files of the working copy as they stand, committed or not, with the commits of the branch since the base; the commits of the main line since then, which the comparison leaves out; and that the marks of changes, the versions that edits make and the dependents that may have to follow come from this comparison. It leads to the list of changes.

**Invariants:** the page names branches and commits, and no directory, also where several people share the editor ([FDS-TENANT.ENTRY-02](TENANT.ENTRY.md)).

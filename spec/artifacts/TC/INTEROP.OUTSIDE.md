---
version: 2
status: draft
title: Edits made outside reqman
relationships:
  verify:
  - FRE-INTEROP.EXTVERSION-02
  - FRE-INTEROP.FIXUP-01
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces, for `reqman check` and `reqman fix`.

**Steps:**

1. Check a change that alters an artifact's body without its next version; one that alters only its status; one that alters its body with its next version and updates the references to it; and one that alters its body with its next version but leaves a reference in another artifact's body at the earlier version. Expect the first and the last reported as blocking breaches, and not the others ([FRE-INTEROP.EXTVERSION-02](../FRE/INTEROP.EXTVERSION.md)).
2. Run `reqman fix` on the first change. Expect the artifact at its next version and the references to it updated, as the service does in a change set, and the check passed ([FRE-INTEROP.FIXUP-01](../FRE/INTEROP.FIXUP.md)).

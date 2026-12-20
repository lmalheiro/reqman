---
version: 1
status: draft
title: Generating a change set's edits
relationships:
  satisfy:
  - ADR-IMPACT.PROPAGATE-01
  trace:
  - SDS-MODEL.CORE-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The core library computes a change set's generated edits from the state it starts from, the author's edits, and the change sets accepted since it started. reqman computes them again whenever one of those changes, and once more at acceptance ([ADR-IMPACT.PROPAGATE-01](../ADR/IMPACT.PROPAGATE.md)).

**Steps:**

1. Apply the author's edits to the start state.
2. Versions: give each artifact whose title or body differs from its start version the next version, once per change set. An artifact whose title and body equal those of its start version keeps that version ([FRE-MODEL.UNDONE-02](../FRE/MODEL.UNDONE.md)).
3. Copies: give each copy of a master that step 2 versions the master's title and body, and the copy's own next version ([FRE-IMPACT.COPYVER-01](../FRE/IMPACT.COPYVER.md)).
4. References: map each superseded identifier to its successor: those of steps 2 and 3; those that change sets accepted since the start have given; and, where the change set moves a dependency to another release, those that the later release gives. Rewrite with this map every relationship, obligation, and link in the titles and bodies of artifacts and in the prose of sections. A reference update gives no artifact a new version.
5. Refusals: list, for acceptance to refuse, each copy that an author's edit makes differ from its master, each reference to an artifact that an accepted change set has removed, and each reference to an interface artifact that the later release of a dependency no longer offers ([FRE-IMPACT.COPYLOCK-01](../FRE/IMPACT.COPYLOCK.md), [FRE-COLLAB.STALEGONE-01](../FRE/COLLAB.STALEGONE.md), [FRE-MODULE.UPREMOVED-01](../FRE/MODULE.UPREMOVED.md)).

**Invariants:** each generated edit is labelled as reqman's, apart from the author's edits, in the change set and in its differences ([FRE-IMPACT.REFSHOWN-01](../FRE/IMPACT.REFSHOWN.md)). The command `reqman fix` takes the same steps in a working copy, from the change's base, and writes the result to its files ([FRE-INTEROP.FIXUP-01](../FRE/INTEROP.FIXUP.md)).

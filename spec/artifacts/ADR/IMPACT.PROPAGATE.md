---
version: 1
status: draft
title: Generated edits beside the author's
relationships:
  satisfy:
  - FRE-IMPACT.REFSHOWN-01
  - FRE-IMPACT.COPYVER-01
  - FRE-IMPACT.COPYLOCK-01
  - FRE-COLLAB.STALEGONE-01
  - FRE-MODULE.UPREFS-01
  - FRE-MODULE.UPREMOVED-01
  - FRE-INTEROP.FIXUP-01
  - FRE-EDIT.EFFECT-01
  trace:
  - ADR-MODEL.CORE-03
  - ADR-MODEL.LOG-02
coverage:
  satisfy:
  - FDS
---

**Decision:** a change set holds two kinds of edits: its author's, and those that reqman generates from them. reqman computes the generated edits again from the state the change set starts from whenever the author's edits or that state change, and once more at acceptance. They are:

- the next version of each artifact whose title or body the author alters ([HLR-MODEL.VERSION-01](../HLR/MODEL.VERSION.md));
- the update of each reference to an artifact that takes a new version in the change set ([HLR-IMPACT.REFERENCES-01](../HLR/IMPACT.REFERENCES.md)), that a change set accepted since this one started has given a new version ([HLR-COLLAB.STALE-01](../HLR/COLLAB.STALE.md)), or, when a dependency moves to another release, that the later release gives a new version ([FRE-MODULE.UPREFS-01](../FRE/MODULE.UPREFS.md));
- the alteration of each copy of an altered master, with the copy's next version ([FRE-IMPACT.COPYVER-01](../FRE/IMPACT.COPYVER.md)).

reqman shows the generated edits apart from the author's ([FRE-IMPACT.REFSHOWN-01](../FRE/IMPACT.REFSHOWN.md)). It refuses to accept the change set while a copy differs from its master, which only an author's edit to the copy can cause ([FRE-IMPACT.COPYLOCK-01](../FRE/IMPACT.COPYLOCK.md)); while the change set references an artifact that an accepted change set has removed ([FRE-COLLAB.STALEGONE-01](../FRE/COLLAB.STALEGONE.md)); and while it references an interface artifact that the later release of a dependency no longer offers ([FRE-MODULE.UPREMOVED-01](../FRE/MODULE.UPREMOVED.md)). The reqman program computes the same edits in a working copy, against the change's base, and writes them to its files ([FRE-INTEROP.FIXUP-01](../FRE/INTEROP.FIXUP.md)).

**Context:** versions, references and copies follow an artifact's change within the change set that makes it ([HLR-IMPACT.REFERENCES-01](../HLR/IMPACT.REFERENCES.md), [HLR-IMPACT.COPIES-01](../HLR/IMPACT.COPIES.md), [HLR-COLLAB.STALE-01](../HLR/COLLAB.STALE.md)), and so must the changes made outside reqman ([HLR-INTEROP.EXTERNAL-01](../HLR/INTEROP.EXTERNAL.md)).

**Alternatives:**

- Edits generated once, when the author makes the edit that calls for them: simpler, but out of date as soon as another change set is accepted.
- Updates made after acceptance, in a change set of their own: the history would hold states whose references point at superseded versions, and there would be a second change set to review.

**Consequences:** the generated edits are a function of the start state and the author's edits, so the clients, the service and the program generate the same ones ([ADR-MODEL.CORE-03](MODEL.CORE.md)). The differences of a change set show both kinds, labelled ([ADR-MODEL.DIFF-02](MODEL.DIFF.md)).

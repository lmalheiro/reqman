---
version: 2
status: draft
title: Checking an edit as it is made
relationships:
  satisfy:
  - ADR-EDIT.EDITOR-01
  - REQ-EDIT.DELAY-01
  trace:
  - SDS-EDIT.CLIENTINDEX-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A client checks each edit of an artifact itself, against its project index, and shows the breaches before the user submits ([ADR-EDIT.EDITOR-01](../ADR/EDIT.EDITOR.md)).

**Steps:**

1. On each edit of a form or of the body, the client sends the artifact's candidate state to the checker's worker. An edit that comes while a check runs replaces the check's input, so that the worker checks only the latest.
2. The worker parses the candidate with the core library, and runs on it the rules that concern one artifact.
3. It puts the candidate in its copy of the index, and runs the rules over the graph on the candidate's neighbourhood only: the obligations that the candidate declares, whose kind and type must exist ([FRE-MODEL.MEETABLE-02](../FRE/MODEL.MEETABLE.md)); the identifiers it shares; the targets of its relationships and references, which must exist ([FRE-MODEL.DANGLING-02](../FRE/MODEL.DANGLING.md)); the artifacts that it leaves without a relationship; and the cycles through it, which a search from the candidate finds.
4. The client places each breach at the field or passage that holds it, naming its rule ([FRE-EDIT.BREACHAT-01](../FRE/EDIT.BREACHAT.md)), and lists the breaches that the edit brings in through other artifacts, naming them ([FRE-EDIT.BREACHWIDE-01](../FRE/EDIT.BREACHWIDE.md)).

**Offers:** when the user types the start of an identifier, or opens a link, the editor lists the artifacts of the index, and of the dependencies' interfaces, whose identifier or title holds the text typed so far, letter case aside, each with its identifier, title, type and status ([FRE-EDIT.OFFER-01](../FRE/EDIT.OFFER.md)). Picking one inserts a link to its file, whose text is its current identifier ([FRE-EDIT.PICK-01](../FRE/EDIT.PICK.md)).

**Invariants:** the work of steps 2 and 3 grows with the candidate's neighbourhood rather than with the specification, and runs off the thread that draws the page, so that the breaches show within the *V* milliseconds of [REQ-EDIT.DELAY-01](../REQ/EDIT.DELAY.md).

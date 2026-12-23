---
version: 2
status: draft
title: Forms and a checked LaTeX editor
relationships:
  satisfy:
  - FRE-EDIT.ATTRIBUTES-01
  - FRE-EDIT.LINKS-01
  - FRE-EDIT.BREACHAT-01
  - FRE-EDIT.BREACHWIDE-01
  - FRE-EDIT.OFFER-01
  - FRE-EDIT.PICK-01
  trace:
  - ADR-MODEL.CORE-03
  - ADR-ARCH.CLIENTS-01
  - ADR-INTEROP.FORMAT-03
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** a client edits an artifact in two parts, and checks each edit itself.

- Attributes, relationships and coverage obligations are set in forms, which write the arguments and the macros of its environment. Type, stereotype and status are chosen among the values that the project allows, and the SUBID and the title are written as plain text ([FRE-EDIT.ATTRIBUTES-01](../FRE/EDIT.ATTRIBUTES.md)). Relationships and obligations are added and removed by choosing their kind and their target artifact, artifact type or terminal marker, with their note or reason written as plain text ([FRE-EDIT.LINKS-01](../FRE/EDIT.LINKS.md)).
- The body is written as LaTeX in a text editor, CodeMirror, beside a preview that renders it as documents do, its diagrams drawn by LaTeX. Typing the start of an identifier, or opening a link, offers the artifacts of the project and of the interfaces of its dependencies whose identifier or title holds the text typed so far, letter case aside, each with its identifier, title, type and status ([FRE-EDIT.OFFER-01](../FRE/EDIT.OFFER.md)). Picking one inserts a link to its current version ([FRE-EDIT.PICK-01](../FRE/EDIT.PICK.md)).
- The client checks each edit with the core library ([ADR-MODEL.CORE-03](MODEL.CORE.md)), compiled into it, against an index of the whole project that it holds and keeps current through the event channel: the identifier, type, status, relationships and obligations of every artifact, without the bodies. It shows each breach at the field or the passage that holds it, naming the rule ([FRE-EDIT.BREACHAT-01](../FRE/EDIT.BREACHAT.md)), and each breach that the edit brings in through other artifacts, naming them ([FRE-EDIT.BREACHWIDE-01](../FRE/EDIT.BREACHWIDE.md)).

**Context:** a human user sets an artifact's attributes and links without writing markup ([HLR-EDIT.STRUCTURED-01](../HLR/EDIT.STRUCTURED.md)), sees breaches before submitting ([HLR-EDIT.VALIDATE-01](../HLR/EDIT.VALIDATE.md)), and is offered artifacts to reference ([HLR-EDIT.REFERENCE-01](../HLR/EDIT.REFERENCE.md)). Bodies are written in the specification's text format ([ADR-INTEROP.FORMAT-03](INTEROP.FORMAT.md)), an assumed answer ([Open Questions](../../sections/introduction.open-questions.md)).

**Alternatives:**

- A rich-text editor that writes LaTeX behind the scenes: easier for some users, but it would have to write again every passage that it shows, against [FRE-EDIT.INPLACE-01](../FRE/EDIT.INPLACE.md), and tables, mathematics and diagrams fit it poorly.
- Checks on the service at each edit: no library in the client, but a round trip per edit, and no checks while the connection is down.

**Consequences:** the index grows with the artifacts and relationships, not with the bodies, so that of a large specification fits in a client; [REQ-EDIT.DELAY-01](../REQ/EDIT.DELAY.md) bounds the delay. The breaches carry their places as the checks' diagnostics do ([ADR-CHECK.REPORT-01](CHECK.REPORT.md)). CodeMirror is written in JavaScript and is bound to the Rust front end by glue code, which [HLR-ARCH.RUST-01](../HLR/ARCH.RUST.md) allows.

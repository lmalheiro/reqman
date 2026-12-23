---
version: 1
status: draft
title: Drawing a domain in the document
relationships:
  satisfy:
  - ADR-VIEW.PUBLISH-03
  trace:
  - FDS-VIEW.PUBLISH-03
  - FDS-VIEW.PICTURE-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A text asks for the diagram of a domain with `\reqdomaindiagram[\emphwidth]{\emphdomain}{\emphcaption}`, and the package takes in what publishing writes for it ([ADR-VIEW.PUBLISH-03](../ADR/VIEW.PUBLISH.md)). The diagram is the client's graph of the domain ([FRE-VIEW.DRILLDOWN-01](../FRE/VIEW.DRILLDOWN.md)), cut into parts that each fit a page.

**Steps:**

1. The package notes the domain where the text names it. Publishing takes the domain's artifacts in the order of the document, and the relationships between them.
2. Give each artifact a column: the number of relationships on the longest chain from it to an artifact that has none of its own in the domain. What the others answer stands on the left.
3. Group the artifacts. Each artifact that has no relationship of its own in the domain starts a group, in the order of the document, with every artifact from which a chain of relationships leads to it. An artifact belongs to the first group that holds it. Groups that follow one another share a part as long as no column of the part holds more than fourteen artifacts.
4. Lay out each part with Graphviz, the columns from left to right, and draw it with TikZ. Each artifact is a card, which leads to the artifact, with a bar in the colour of its type, its identifier, its status, one sign of its coverage, whole when every obligation is met and hollow when one is not, and its title. A card also counts the relationships of its artifact that the part does not show. Each relationship is a grey line with an arrowhead at its target: whole for one that answers a requirement, dashed for one that derives or refines, dotted for a trace. A legend under the part names them.
5. The package sets each part in a figure, the later ones continuing the first one's number and caption, no wider than the width given. A client that shows the text draws the parts one under another, without the figure ([FDS-VIEW.PICTURE-02](VIEW.PICTURE.md)).

**Failures:** where no artifact belongs to the domain, the document says so in the place of the diagram, and publishing warns.

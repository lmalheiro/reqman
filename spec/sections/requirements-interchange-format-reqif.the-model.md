---
title: The Model
---

An exchange is an XML document, a `.reqif` file; a `.reqifz` file is a ZIP archive that holds one or more such documents with the files their text embeds, such as images. A document has a header, which names it, the tools involved and the time it was written, and a content made of the elements in [the table of ReqIF elements](requirements-interchange-format-reqif.the-model.md). Tool extensions carry anything else, for the tools that understand them.

| Element | Role |
| --- | --- |
| Datatype definition | The type of an attribute's values: Boolean, integer, real, date, string, enumeration, or XHTML for formatted text. |
| Spec type | The type of a spec object, spec relation, specification or relation group, with the attributes its instances carry. |
| Spec object | An item of the exchange, a requirement for instance, with a value for each attribute of its type. |
| Spec relation | A typed, directed link from a source spec object to a target spec object. |
| Specification | A tree of nodes that places spec objects in the order of a document. One spec object can appear in several specifications. |
| Relation group | The spec relations between two specifications. |

*Table: ReqIF elements.*

Every element that can be identified carries an identifier meant to last for the element's whole life, so that a tool receiving a later exchange updates the elements it already holds instead of duplicating them, and the time of the element's last change, from which the receiver learns what changed. An attribute, or a node of a specification, can be marked as editable or not: the sender tells the receiver what it may change before the exchange comes back. This is how partners make round trips, each editing its own attributes.

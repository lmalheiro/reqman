---
title: Principles
---

OSLC applies the principles of Linked Data to lifecycle tools:

- Each resource, a requirement or a test case for instance, has an HTTP address and stays in the tool that owns it. Another tool links to it by that address instead of holding a copy.
- Resources are described in RDF, as Turtle, JSON-LD or RDF/XML, and read and changed over HTTP. Core 3.0 builds on the Linked Data Platform of the W3C.
- A tool publishes service providers, typically one per project, and the services each offers: creation factories that create resources, query capabilities that search them, and dialogs.
- Delegated dialogs let one tool show another tool's dialog for selecting or creating a resource, so that a user picks the target of a link in the tool that owns it. Previews show a compact view of a linked resource where the link appears.
- Resource shapes describe the properties of each kind of resource, for the tools that read or create it.

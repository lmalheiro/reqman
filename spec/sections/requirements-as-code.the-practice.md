---
title: The Practice
---

- **Text beside the code.** Each requirement is a block of text with an identifier, in a file of the governed system's repository. The specification and the code share one history, one set of branches and one set of release tags.
- **Pull requests as change control.** A change to a requirement is reviewed, discussed and merged like a change to code, often in the same pull request as the code it concerns.
- **Traceability in continuous integration.** Each pull request runs tools that check the links between requirements, and from requirements to code and tests, and fail the request when a link breaks or coverage falls short.
- **Documents built from the text.** The readable specification, with its tables and traceability reports, is generated from the files, as this document is.

What the practice gives up is what a requirement database offers: structured editing, an index of the links that is always current, views beyond the document, and change management that understands requirements rather than lines of text.

---
version: 1
status: draft
title: Release a specification
relationships:
  refine:
  - HLR-MODULE.RELEASE-01
  - HLR-MODULE.INTERFACE-01
coverage:
  verify:
  - TC
---

A project's maintainer releases its specification.

**Actor:** a maintainer, a human user.

**Main flow:**

1. The maintainer marks which artifacts form the specification's public interface, in a change set that the project accepts.
2. The maintainer requests the checks. Among them, reqman reports the references from interface artifacts to artifacts outside the interface. The maintainer adds those artifacts to the interface, or removes the references.
3. The maintainer requests a release labelled 2.0.
4. reqman creates the release: a labelled state of the specification that no later change alters, marked under its label in the repository.

**Alternative flows:**

- At step 3, the label is already in use. reqman refuses it.
- At step 4, the specification breaches a blocking rule. reqman refuses the release, naming the breaches.

**Outcome:** the release exists. Other projects may depend on its public interface, and releases of the code may track it.

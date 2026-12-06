---
version: 1
status: draft
title: Explore the source code
relationships:
  refine:
  - HLR-CODE.PACKAGES-01
  - HLR-CODE.UML-01
  - HLR-CODE.SEQUENCE-01
  - HLR-CODE.STATE-01
  - HLR-CODE.DEPLOYMENT-01
coverage:
  verify:
  - TC
---

A human user explores the governed system's code through its views, from its packages down to its behaviour and deployment.

**Actor:** a human user, such as a developer or a reviewer.

**Main flow:**

1. The user opens the package view: the source project's packages with the dependencies between them, the outside packages hidden. Each package shows the artifacts that its elements implement or verify.
2. The user opens a package to see its modules and their dependencies.
3. The user selects types of one module, and displays them as a class diagram with the relationships between them. They hide the methods.
4. The user selects a function and displays its calls as a sequence diagram, then deepens it by one level, then by another. A call through a trait object appears as a call to the trait, with the implementations it may reach.
5. The user selects a type whose values are the states of a state machine, and displays its state machine diagram: the states, and the transitions between them that the code makes.
6. The user opens the deployment diagram drawn from the repository's deployment descriptors, to see where the system's programs run and how they connect.

**Outcome:** the user understands how the code is built, behaves and is deployed, and which artifacts each part of it meets.

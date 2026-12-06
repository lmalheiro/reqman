---
version: 1
status: draft
title: Exploring the source code
relationships:
  verify:
  - UC-CODE.EXPLORE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with a Rust workspace in the fixtures whose code cites artifacts, and which holds a Compose file.

**Steps:**

1. Main flow, steps 1 and 2: request the package view, then a package. Expect the workspace's crates and their dependencies, without the outside packages, each with the artifacts that its elements implement or verify; then the package's modules and their dependencies.
2. Main flow, step 3: request the class diagram of three types of a module, without methods. Expect the types, their relationships, and no method.
3. Main flow, step 4: request the sequence diagram of a function, then deepen it twice. Expect its calls, then those one and two levels further, and a call through a trait object as a call to the trait with the implementations that it may reach.
4. Main flow, step 5: request the state machine diagram of a type of states. Expect its states and the transitions that the code makes.
5. Main flow, step 6: request the deployment diagram. Expect the programs that the Compose file runs, where they run, and how they connect.

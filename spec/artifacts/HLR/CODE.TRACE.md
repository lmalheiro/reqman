---
version: 1
status: draft
title: Traceability to source code
coverage:
  refine:
  - UC-CODE.CITE-01: Show a developer or a coding agent declaring in code the artifacts it implements or verifies, and the links appearing on those artifacts.
  deriveReqt:
  - FRE-CODE.MARKERS-01: Read the implementation markers that the predecessor toolchain reads, so that existing code keeps its links, each with the relationship it declares.
  - FRE-CODE.TESTNAMES-01: Settle how a test declares the artifacts it verifies, for instance by its name, as the test cases of the predecessor's projects do.
  - FRE-CODE.SOURCELINK-01: "Specify where a link to code leads: the file and line, at a stated revision, in the repository's web view where the project sets one."
---

reqman shall link each artifact to every location in the governed system's source code at which the code declares that it implements or verifies the artifact.

Today these declarations are the implementation markers in Rust comments, which the predecessor toolchain reads.

---
version: 1
status: draft
title: Tests that verify by name
relationships:
  deriveReqt:
  - HLR-CODE.TRACE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall link each artifact, as verified, to every test whose name cites the artifact in the form that the project sets.

*Rationale:* the tests of the predecessor's projects are named after the test cases they carry out. The project sets the form, since most languages allow neither hyphens nor dots in a function's name.

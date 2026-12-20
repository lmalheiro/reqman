---
version: 4
status: draft
title: Develop reqman with reqman
relationships:
  refine:
  - HLR-SCOPE.BOOTSTRAP-01
coverage:
  verify:
  - TC
---

The reqman development team takes this specification over from the LaTeX toolchain into the bootstrap release, and specifies the next release with it.

**Actors:** the developers of reqman, who are human users, and the coding agents that act for them.

**Preconditions:** the bootstrap release runs on the developers' workstations, under Debian GNU/Linux 13; this specification is in reqman's repository, written with `reqman.sty`.

**Main flow:**

1. A developer imports this specification into a project of the bootstrap release ([UC-INTEROP.IMPORT-03](INTEROP.IMPORT.md)), and compares the result with the predecessor's tracing report.
2. The sources stay in the repository as they are, in the text format that the bootstrap release reads and writes. From then on, the developers edit, check and publish the specification with reqman alone.
3. A developer writes the artifacts of the next release in the desktop client ([UC-EDIT.ARTIFACT-03](EDIT.ARTIFACT.md)), in change sets.
4. Coding agents implement them, citing the artifacts in the code ([UC-AGENT.CODE-01](AGENT.CODE.md)); continuous integration checks each pull request ([UC-CHECK.CI-01](CHECK.CI.md)).
5. When an accepted artifact changes, the developers assess the impact of the change, and review the dependents it makes suspect ([UC-IMPACT.ASSESS-01](IMPACT.ASSESS.md), [UC-IMPACT.REVIEW-02](IMPACT.REVIEW.md)).
6. The developers publish the specification of the next release ([UC-VIEW.PUBLISH-02](VIEW.PUBLISH.md)).

**Alternative flows:**

- At step 1, the import reports constructs that reqman's text format cannot express, such as a macro that this document defines. They stay in the sources, and the developers rewrite those that readers of the clients should see otherwise.

**Outcome:** the next release of reqman is specified, checked and traced with the bootstrap release, and the predecessor's post-processor and scripts are no longer needed.

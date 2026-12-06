---
version: 2
status: draft
title: Taking this specification over
relationships:
  verify:
  - UC-SCOPE.BOOTSTRAP-02
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with the bootstrap release, under Debian GNU/Linux 13.

**Setup:** a clone of reqman's repository at a commit where this specification is still written with `reqman.sty`, with the JSON export and the tracing report that the LaTeX toolchain built from it.

**Steps:**

1. Main flow, steps 1 and 2: import the specification into a new project. Expect the project to hold the artifacts of the JSON export, with the same identifiers, titles, statuses, stereotypes, relationships and coverage obligations; its checks to report the unmet obligations, orphans and unaccounted artifacts of the tracing report; and the repository to hold the specification in reqman's text format.
2. Main flow, steps 3 and 4: submit a change set that adds an artifact of the next release, then a pull request whose code cites it. Expect the change set accepted, the pull request's check passed, and the citation listed with the artifact.
3. Main flow, step 5: alter an accepted artifact. Expect the impact of the change set to list the artifact's dependents, and each of them marked suspect. Review one of them, and expect its mark cleared and the others' kept.
4. Main flow, step 6: publish the specification. Expect a document that holds every artifact of the project, built without the LaTeX toolchain.
5. Alternative flow at step 1: import a specification whose chapter holds a TikZ figure. Expect the import to report the figure, with its section and its place in the section's text, as a construct that reqman's text format cannot express. Rewrite it in that format, and expect no block marked as LaTeX left in the section.

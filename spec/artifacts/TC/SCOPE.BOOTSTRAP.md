---
version: 4
status: draft
title: Taking this specification over
relationships:
  verify:
  - UC-SCOPE.BOOTSTRAP-04
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with the bootstrap release, under Debian GNU/Linux 13.

**Setup:** a clone of reqman's repository at a commit where the predecessor's toolchain still builds this specification, without its project file, and with the JSON export and the tracing report that the toolchain made of it.

**Steps:**

1. Main flow, steps 1 and 2: import the specification into a new project. Expect the project to hold the artifacts of the JSON export, with the same identifiers, titles, statuses, stereotypes, relationships and coverage obligations; its checks to report the unmet obligations, orphans and unaccounted artifacts of the tracing report; and the repository to hold the LaTeX sources as they were, and a project file.
2. Main flow, steps 3 and 4: submit a change set that adds an artifact of the next release, then a pull request whose code cites it. Expect the change set accepted, the pull request's check passed, and the citation listed with the artifact.
3. Main flow, step 5: alter an accepted artifact. Expect the impact of the change set to list the artifact's dependents, and each of them marked suspect. Review one of them, and expect its mark cleared and the others' kept.
4. Main flow, step 6: publish the specification. Expect a PDF and an HTML document, each with every artifact of the project, made without the predecessor's post-processor and scripts.
5. Alternative flow at step 1: import a specification of which a chapter uses a macro that the specification defines itself. Expect the import to report each use, with its section and its line, as a construct that reqman's text format cannot express, and the passage unchanged in its source. Write one of these passages again in that format, and expect the next reading to report the others alone.

---
version: 1
status: draft
title: Releasing a specification
relationships:
  verify:
  - UC-MODULE.RELEASE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Steps:**

1. Main flow, step 1: mark artifacts as the public interface, in a change set that is accepted. Expect them marked.
2. Main flow, step 2: request the checks. Expect each reference from an interface artifact to an artifact outside the interface reported. Add the referenced artifacts to the interface, and expect no report.
3. Main flow, steps 3 and 4: request a release labelled 2.0. Expect the release created, its tag in the repository, and its state unchanged by a later change set.
4. Alternative flow at step 3: request another release labelled 2.0. Expect it refused.
5. Alternative flow at step 4: request a release while the specification breaches a blocking rule. Expect it refused, naming the breaches.

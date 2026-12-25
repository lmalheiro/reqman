---
version: 1
status: draft
title: The user asked before LaTeX draws
relationships:
  satisfy:
  - HLR-ARCH.STANDALONE-01
  trace:
  - ADR-INTEROP.FORMAT-03
  - ADR-ARCH.INSTALL-01
coverage:
  satisfy:
  - FDS
---

**Decision:** where the operating system does not hold LaTeX to the files of a specification, reqman asks the user of the workstation before LaTeX draws anything of one that they did not start with reqman.

- The question stands in the place of the pictures. To read, check and edit a specification takes no answer, since none of that runs LaTeX.
- The question says what the answer is about: LaTeX runs the macros of the specification, and nothing on this system keeps those from reading any file of the user's.
- One answer covers all the drawings of the specification, in each later run of reqman too. reqman keeps it in the user's data directory, outside every repository, where the user can take it back. In the specification's own files, it would come from whoever wrote them.
- A specification that reqman started there counts as allowed: its macros are reqman's, and its author is the user.
- Nobody else answers. For the people whom the user lets in from other machines, reqman draws nothing on such a system ([FDS-VIEW.PICTURE-03](../FDS/VIEW.PICTURE.md)).

**Context:** the stakeholder's answer of 25 December 2026. [REQ-INTEROP.SANDBOX-01](../REQ/INTEROP.SANDBOX.md) holds LaTeX to the files of the specification, and on Linux the kernel does so. On Windows, nothing does yet. LaTeX had a setting that refused other files, but TeX Live 2026, which reqman's installer brings ([ADR-ARCH.INSTALL-01](ARCH.INSTALL.md)), gave it up. Whoever has a specification drawn there lets the macros of its authors read any file of theirs.

**Alternatives:**

- LaTeX held by the means of Windows, in an AppContainer: no question, and a stronger protection than the judgement of a user who has not read the macros, but more work. It can follow, and the question then ends there.
- A warning in the help alone, as until now: nothing in the user's way, but the first picture is drawn before anybody reads it.
- No drawing on such a system: safe, but against [HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md), by which reqman displays all the LaTeX of a specification on Windows too.
- The question at the opening of the specification: asked in one place, but also of those who only read, and before they have seen anything by which to judge.
- A question for each diagram, or again whenever a macro changes: closer to what LaTeX runs, but whoever is asked often agrees without reading.

**Consequences:**

- The answer is about the people who write the specification, not about what its files hold on that day: it goes on counting when they change, as with a pull.
- It is about the main file in its place. reqman asks again about a clone in another directory or on another machine, and once about a specification that an earlier release of reqman started.
- A user may agree who should not. Even then, LaTeX's own settings keep the macros from running programs, and from writing elsewhere.

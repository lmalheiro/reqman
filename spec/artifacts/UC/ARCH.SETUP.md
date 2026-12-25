---
version: 2
status: draft
title: Start on a bare machine
relationships:
  refine:
  - HLR-ARCH.STANDALONE-01
coverage:
  verify:
  - TC
---

A developer installs reqman on a machine that has nothing else for it, and works there on a specification.

**Actors:** a developer, a human user.

**Preconditions:** the machine runs a system for which reqman has a version ([REQ-ARCH.OSLIST-01](../REQ/ARCH.OSLIST.md)), and holds a clone of the repository of a specification written with `reqman.sty`. Nothing is installed on it for reqman: no LaTeX, no Git and no Python.

**Main flow:**

1. The developer installs reqman's package for the system, in one step.
2. The developer starts reqman from the system's menu of applications, and chooses the specification's main file. reqman opens it in a window of its own.
3. reqman displays the specification: its outline, its graph, and each artifact's text, with the diagrams that LaTeX draws, the domain overview among them.
4. The developer edits an artifact, and saves the edit. The files of the clone hold it, and reqman marks it as a change since the main line.
5. The developer closes the window. Nothing of reqman goes on running.

**Alternative flows:**

- At step 2, the developer chooses a specification that lies outside a Git repository. reqman displays it, offers no edit, and says that edits need a Git repository.
- At step 2, the developer has no specification yet. reqman offers to start one, in a directory that the developer chooses, and opens it ([UC-EDIT.NEWSPEC-02](EDIT.NEWSPEC.md)).
- At step 3, a diagram uses a LaTeX package that neither reqman's installation nor the specification holds. In the diagram's place, reqman shows its source and names the file that LaTeX did not find. Once the developer has added the package's files to the specification's, reqman draws the diagram.
- At step 3, the system does not hold LaTeX to the files of the specification, as Windows does not yet. In the place of each diagram, reqman shows its source, and asks whether LaTeX may draw. The developer trusts the people who wrote the specification, and agrees. reqman draws the diagrams, and does not ask again ([REQ-VIEW.CONSENT-01](../REQ/VIEW.CONSENT.md)).
- At step 3, the developer follows a link to a web page in an artifact's text. The system's web browser opens it, and reqman's window stays as it was.
- After step 4, the developer has a coding agent of their choice review the edited artifact against the writing rules. reqman keeps the agent's findings with the artifact ([REQ-AGENT.ANYAGENT-01](../REQ/AGENT.ANYAGENT.md)).

**Outcome:** the developer has read, drawn and edited the specification with reqman alone.

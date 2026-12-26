---
version: 1
status: draft
title: Git kept from starting programs
relationships:
  satisfy:
  - REQ-INTEROP.GITREAD-01
  trace:
  - ADR-ARCH.STORAGE-03
  - ADR-ARCH.INSTALL-01
  - ADR-VIEW.CONSENT-01
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman reads every repository as though a stranger had prepared it. It runs Git with settings of its own, which count before those of the repository, and with commands that only read.

- The commands are those that Git has for scripts, such as `rev-list`, `diff-tree` and `cat-file`. Those for people, such as `log`, `show`, `status` and `diff`, heed more of a repository's settings: they check signatures, and pass files through filters, with the programs named there.
- reqman's settings turn off what Git still heeds with the others: the program that says which files changed, the hooks, and a directory that is laid out as a repository itself, which a clone can bring too.
- While reqman reads, Git fetches nothing. A partial clone leaves objects at its origin until somebody reads them, and its settings name the program that fetches them. reqman says instead which object is missing, and how to fetch them all.
- reqman itself compares the files as they stand with a revision, since Git would pass them through the filters first.
- reqman asks nobody whether they trust a repository, and alters none of its settings.
- reqman commits only in a repository that it made, where no settings and no hooks count but the user's ([FDS-EDIT.NEWSPEC-03](../FDS/EDIT.NEWSPEC.md)).

**Context:** [REQ-INTEROP.GITREAD-01](../REQ/INTEROP.GITREAD.md). reqman reads the history of a specification, and the base of its changes, with the program Git ([ADR-ARCH.INSTALL-01](ARCH.INSTALL.md)), which trusts the settings and the hooks of the repository that it works in. Git's own manual calls it unsafe to run Git in a directory `.git` that comes from an untrusted source.

**Alternatives:**

- A clone made with `git clone --no-local`, and read in the place of the repository, as Git's manual advises: it takes over neither settings nor hooks, but it copies the history at each opening, and lacks the files as they stand, which reqman edits.
- A Git directory of reqman's own, with settings of its own, beside the objects and the references of the repository: nothing of the repository's settings would count, whatever a later Git makes of them. But reqman would have to follow each form that a repository takes, such as linked working trees, objects shared with another repository, and tables of references. It is the next step if the settings prove too weak.
- The settings of the repository read first, and each that names a program turned off by its name: only what is there is turned off, but Git's list of such settings grows, and each one that reqman misses starts a program.
- A Git library in the place of the program: rejected in [ADR-ARCH.INSTALL-01](ARCH.INSTALL.md).
- The user asked whether they trust the repository, as before LaTeX draws ([ADR-VIEW.CONSENT-01](VIEW.CONSENT.md)): LaTeX has to run for a picture, but reqman needs none of the programs that a repository names. The question would leave the user with a risk, and give them nothing for it.

**Consequences:**

- A partial clone shows what it holds. Where Git lacks files of the base, the specification is for reading alone until the user has fetched them ([FDS-INTEROP.GITREAD-02](../FDS/INTEROP.GITREAD.md)).
- A file that a filter alters on its way into the repository, such as an encrypted one, always differs from its revisions for reqman.
- The settings of the user and of the system go on counting, but for those that reqman turns off.
- A later Git may heed another setting that names a program and, on Debian and Ubuntu, comes without a release of reqman. The commands for scripts seldom change, which is a reason to take them. Whoever makes a release of reqman looks through the release notes of Git for such a setting.
- The service is also to fetch and to push ([FDS-INTEROP.MAINLINE-02](../FDS/INTEROP.MAINLINE.md)), for which Git starts programs that the settings name, such as the one for SSH. None of that is written yet. Its design has to settle first whose word that takes, in a repository that reqman did not clone itself.

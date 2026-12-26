---
version: 1
status: draft
title: Repositories that name programs
relationships:
  verify:
  - REQ-INTEROP.GITREAD-01
  - FDS-INTEROP.GITREAD-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of `reqman-git` and of the editor's session, and surfaces, for the commands; with the Git of each system that reqman is packaged for.

**Setup:** a repository with a small specification and a branch, which holds hooks, and whose settings name a program wherever Git looks for one as it reads, or as it compares files with a revision. Each of these programs notes that it ran.

**Steps:**

1. Run `git status` and `git log` in the repository. Expect programs noted, which shows that the settings count. Open the specification in the editor, save an edit and undo it, and run each command of `reqman` that reads the repository. Expect no program noted ([REQ-INTEROP.GITREAD-01](../REQ/INTEROP.GITREAD.md)).
2. Read partial clones whose base lacks a file, a directory or its whole tree, and which name the program to fetch it with in each way that Git has: the one at the other end, the one for SSH, an address that holds a command, and a helper for a transport of its own. Expect no program noted, and the missing object named with the command that fetches it ([FDS-INTEROP.GITREAD-01](../FDS/INTEROP.GITREAD.md)).
3. Read a specification from a directory that is laid out as a repository itself, with a program in its settings, within an ordinary repository. Expect the ordinary one read, and no program noted.
4. Look for the repository of a directory in a working tree, in a linked one, also of a bare repository, in a submodule, and in one whose repository is kept elsewhere. Expect the top of each. Look for it where `.git` is an empty directory, and expect the repository around that one. Look for it where the settings place the files elsewhere, or say that there are none. Expect none found.
5. Rename, alter, add and delete files of a specification, let Git ignore one, and alter one in nothing but how its lines end. Compare them with the revision checked out. Expect the changes that Git finds between the two revisions once the files are committed, also for a specification at the root of its repository.
6. Open a partial clone that lacks files of the base in the editor. Expect the specification for reading alone, with the reason and the command that fetches them. Run the command. Expect edits offered, without a restart.

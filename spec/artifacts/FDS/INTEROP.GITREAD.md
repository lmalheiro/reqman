---
version: 2
status: draft
title: Reading a repository with Git
relationships:
  satisfy:
  - ADR-INTEROP.GITREAD-01
  - REQ-INTEROP.GITREAD-01
  trace:
  - FDS-ARCH.PROGRAMS-02
  - FDS-ARCH.NOREPO-02
  - FDS-VIEW.CHANGEBASE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman reads every repository with the program Git, so that none of the programs that the repository names starts ([ADR-INTEROP.GITREAD-01](../ADR/INTEROP.GITREAD.md)).

**Steps:**

1. To find the repository that holds a directory, go through that directory and those above it, from the nearest on, and take each that holds a `.git`. Ask Git there whether it is the top of a working tree. The first that is one is the repository's root. Git runs in no other directory on the way, which could be laid out as a repository itself.
2. Run Git in the root, with settings of reqman's own: no pager, no program that says which files changed, no hook, no check of signatures, and no repository but the one in the `.git`. Let it fetch nothing. The variable `GIT_NO_LAZY_FETCH` says so from Git 2.45 on. An earlier Git runs `git fetch` for an object that a partial clone lacks. A setting that this command refuses, `fetch.parallel` below zero, stops it before it looks at any remote.
3. Take only commands that Git has for scripts and that only read: `rev-parse`, `symbolic-ref`, `merge-base`, `rev-list`, `ls-tree`, `ls-files`, `check-ignore`, `cat-file` and `config`.
4. To read the files of a revision, list them with `ls-tree`, and have `cat-file` give their contents by the identifiers that the list names.
5. To list the files as they stand, take those that the index holds from `ls-files`, and go through the directories of the working tree for the others. Leave out those that Git ignores, as `check-ignore` says. Pass over a directory that holds a `.git`, as the files of another repository. Git goes through no directory itself, since it would look into each such repository on its way.
6. To compare the files as they stand with a revision, read both, and compare them whichever way their lines end. The files that Git ignores stay out. To compare two revisions, compare the identifiers in the lists of their files. Either way, a file that is gone and a new one are one that was renamed where they share half of the longer one, as for Git. Its own comparison, `diff-tree`, looks for the attributes of the files in the working tree, and goes through links there ([FDS-INTEROP.ELSEWHERE-01](INTEROP.ELSEWHERE.md)).

**Failures:** where Git lacks an object, reqman names it. In a partial clone, it adds the command that fetches all that is missing, `git fetch --refetch --no-filter`. It is for a user who made the clone themselves, since it does start what the settings name. Where the base is what cannot be read ([FDS-VIEW.CHANGEBASE-01](VIEW.CHANGEBASE.md)), an edit would take no version: the editor offers the specification for reading alone, and says why. Once Git has the object, it offers edits, without a restart.

**Invariants:** reading alters nothing in the repository, neither its settings nor its index. A repository whose settings place its files in another directory is not taken.

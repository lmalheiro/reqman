---
version: 1
status: draft
title: Names read before files are opened
relationships:
  satisfy:
  - REQ-INTEROP.BOUNDS-01
  - REQ-INTEROP.ELSEWHERE-01
  trace:
  - ADR-INTEROP.FORMAT-03
  - ADR-INTEROP.GITREAD-01
  - ADR-ARCH.STORAGE-03
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman takes each name that a project holds for words at first. It opens nothing under it until these words, and each link on their way, are known to lead to a place within the project's directory.

- reqman goes along a name itself, step by step. It asks of each step whether it is a link, which the system tells without following it, and goes on with what the link says. A link may lead to another place within the directory.
- An input that leads out stops the reading, as one that is missing does. A file of source code, or a PDF, behind a link that leads out counts as missing. LaTeX may not open one as it draws.
- The rules are the same on every system, though a name reaches another machine on Windows alone: a specification that opens on one system opens on the others.
- Git follows the names in the settings of a repository itself, before anybody can tell it not to. On Windows, reqman therefore reads these names out first, and does not run Git in a repository where one of them leads to another machine.
- What the user names, they may name anywhere: a project, or the file that a command is to write. But a link on the way to it may be somebody else's, in a project that holds it under a name which is likely to be given, such as that of the published document. A command writes through no link of the project's that leads out. On Windows, reqman follows none that leads to another machine.
- reqman saves a text through a new file, which it makes under a name that nobody foresees, and which takes the place of the earlier one.

**Context:** [REQ-INTEROP.BOUNDS-01](../REQ/INTEROP.BOUNDS.md) and [REQ-INTEROP.ELSEWHERE-01](../REQ/INTEROP.ELSEWHERE.md). A project gives reqman names in the inputs of its document, in links, which Git keeps like files, in the settings of its repository, and in the addresses of its texts, which a browser follows.

**Alternatives:**

- The real path of each file, as the system gives it, compared with the project's directory: one call, and right about files. But the system follows every link for its answer, and has contacted the other machine by then.
- No link followed at all: simpler, but some projects share a chapter or a package between two of their documents through a link, which harms nobody.
- The means of Windows: a rule of its firewall, or a policy by which it offers no other machine the user's name. They protect every program, and an administrator does well to set them. But reqman cannot count on them, and it is not reqman's to set them.
- Only those settings of Git looked at that are known to name a file: no other one stops a reading, but Git's list of such settings grows, and one that reqman misses is enough.
- The user asked whether they trust the project, as before LaTeX draws ([ADR-VIEW.CONSENT-01](VIEW.CONSENT.md)): reqman needs none of these names. The question would leave the user with a risk, and give them nothing for it.

**Consequences:**

- A specification takes in no file from outside its repository, neither by an input nor through a link. One that shares chapters with another repository holds them as a copy, or as a submodule.
- On Windows, a repository whose own settings name a server, such as one with a team's list of files to ignore, is not read. Its specification is for reading alone, and reqman names the setting. Among the user's settings, outside of the repository, the same name does no harm.
- A project that lies on another machine may name files there: its user opened it there.
- Some systems reach other machines through directories of their own, as autofs does on Linux with `/net`. A setting of a repository can name a file there, which reqman does not tell from any other. A file or a link of the project cannot, since that is outside of its directory.
- Git and Windows may come to know other forms of such names. Whoever makes a release of reqman looks for them, as for new settings of Git that name programs ([ADR-INTEROP.GITREAD-01](INTEROP.GITREAD.md)).

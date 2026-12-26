---
version: 1
status: draft
title: Installing and updating skills
relationships:
  satisfy:
  - ADR-AGENT.SKILLS-01
  - ADR-AGENT.SKILLRECORD-01
  trace:
  - SDS-AGENT.SKILLS-01
  - FDS-EDIT.SWITCH-02
  - FDS-INTEROP.ELSEWHERE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The reqman program, and the client of the workstation's user, install reqman's skills in the repository of a specification, and update them there ([ADR-AGENT.SKILLS-01](../ADR/AGENT.SKILLS.md), [ADR-AGENT.SKILLRECORD-01](../ADR/AGENT.SKILLRECORD.md)).

**Steps:**

1. To install, the user runs `reqman skills install`, and names an agent with `--agent` or a directory with `--dir`, any number of each. In the client, the menu of the project opens a dialog that lists the agents, marks those of which the repository holds files, and takes a directory, too.
2. reqman takes `.claude/skills` for Claude Code, `.agents/skills` for every other agent that it knows, and a named directory as it is, below the repository's own. Where the user names neither, it takes the directories of the agents whose files it finds, such as `CLAUDE.md` or `.codex`, and both where it finds none.
3. It writes each skill in each of these directories. Where one lies there already, it updates it, if the skill names a release of reqman's; otherwise it leaves the skill as it is ([FRE-AGENT.SKILLCLASH-01](../FRE/AGENT.SKILLCLASH.md)).
4. To update, `reqman skills update`, or the same dialog, goes through each directory of the repository that holds a skill which names a release of reqman's. For each file of the skill, it compares the installed text with the one of that release. If they are the same, the new text takes its place. If not, Git merges the two with the new one, line by line, and settles for the installed text where all three differ ([FRE-AGENT.SKILLEDITED-01](../FRE/AGENT.SKILLEDITED.md)).
5. A skill that is new in the release that runs goes to the directories that hold the others. One that the earlier release had, and the directory lacks, stays away, since the project has taken it out.
6. reqman lists the files that it has written, the skills that it has left, with the reason, and the lines in which the new release says something else than the project.
7. When `reqman check` reads a specification, and when the client opens one, reqman compares the releases that the installed skills name with its own. If one differs, the command prints both after its result, and the client shows them in the dialog and in the menu ([FRE-AGENT.SKILLAGE-01](../FRE/AGENT.SKILLAGE.md)).

**Failures:** reqman refuses to install where the specification lies in no repository, or where a directory leads out of it, through a link for instance ([FDS-INTEROP.ELSEWHERE-01](INTEROP.ELSEWHERE.md)). It leaves a skill that names a later release than its own, or one whose text it does not carry, and says so. If a file cannot be written, it names the file and stops; the same command goes on from there.

**Invariants:**

- reqman writes below the directories of step 2 alone, and commits nothing ([FRE-AGENT.SKILLFILES-01](../FRE/AGENT.SKILLFILES.md)).
- The same command, run again, changes nothing.
- The service writes no skill at the request of somebody who signed in ([FDS-TENANT.ENTRY-02](TENANT.ENTRY.md)): the skills tell an agent on the workstation what to do.

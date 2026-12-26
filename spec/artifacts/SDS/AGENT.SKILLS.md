---
version: 1
status: draft
title: Skills that reqman carries
relationships:
  satisfy:
  - ADR-AGENT.SKILLS-01
  - REQ-AGENT.SKILLAGENTS-01
  - REQ-AGENT.SKILLFORMAT-01
  trace:
  - SDS-AGENT.SURFACES-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman holds one text of each skill, for every coding agent ([ADR-AGENT.SKILLS-01](../ADR/AGENT.SKILLS.md)).

**Elements:**

- Four directories, one for each task of [FRE-AGENT.SKILLSET-01](../FRE/AGENT.SKILLSET.md). The name says what the skill is for, since some agents tell their model nothing else of it:

  - `reqman-read-requirements`
  - `reqman-write-requirements`
  - `reqman-edit-requirements`
  - `reqman-check-requirements`
- In each, `SKILL.md`: the fields `name`, `description`, `license`, `compatibility` and `metadata`, where the last holds the release of reqman ([ADR-AGENT.SKILLRECORD-01](../ADR/AGENT.SKILLRECORD.md)); then the instructions, 500 lines at most. There is no field `allowed-tools`: the user settles in their agent which commands it may run without asking.
- In `references`, below it, the texts that the instructions name: the format of an artifact in LaTeX, and reqman's default rules, each with a breach and its fix, as the command `reqman rules` gives them for a new specification.
- The commands on which the instructions build: `show`, `search`, `overview` and `impact`, which read; `rules`, for the rules of the project; `check`; and `fix`, which gives altered artifacts their next version, with the references to them ([SDS-AGENT.SURFACES-02](AGENT.SURFACES.md)).
- The skills of each release that changed them, under its version. A release that changed nothing in them has those of an earlier one, which go on naming that one: no update is due where no text is new.

**Invariants:**

- A skill names no file of another one, no path of a directory of skills, and no way to call a skill that belongs to one agent.
- Its examples cite artifacts of types that no specification of reqman's declares.
- The text of a release never changes once that release is out.

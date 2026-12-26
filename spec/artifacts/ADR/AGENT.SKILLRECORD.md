---
version: 1
status: draft
title: Release named in each skill
relationships:
  satisfy:
  - HLR-AGENT.SKILLUPDATE-01
  - FRE-AGENT.SKILLEDITED-01
  - FRE-AGENT.SKILLAGE-01
  - FRE-AGENT.SKILLCLASH-01
  trace:
  - ADR-AGENT.SKILLS-01
coverage:
  satisfy:
  - FDS
---

**Decision:** each installed skill names the release of reqman that it comes from, in the field of the format that is free for such notes. reqman carries the skills of its earlier releases beside its own, and tells what a project has changed by comparing an installed skill with the text that its release had.

- An update merges three texts line by line: the installed one, the one of the release that it names, and the new one. Lines that the project has changed stay ([FRE-AGENT.SKILLEDITED-01](../FRE/AGENT.SKILLEDITED.md)).
- A skill without such a note is not reqman's ([FRE-AGENT.SKILLCLASH-01](../FRE/AGENT.SKILLCLASH.md)).
- The note also tells the age of a skill, wherever reqman reads the specification ([FRE-AGENT.SKILLAGE-01](../FRE/AGENT.SKILLAGE.md)).

**Context:** [HLR-AGENT.SKILLUPDATE-01](../HLR/AGENT.SKILLUPDATE.md). A repository holds the skills as its project left them. Their first text may be lost there: its history may be cut short in a clone, or hold it under another commit than anybody remembers.

**Alternatives:**

- A file beside the skills that lists what reqman wrote, with a digest of each, as `npx skills` has it: it shows that a skill has changed, but not what has, and it is one more file to review, which a skill that is copied or moved leaves behind.
- A digest in the skill itself, as `gh skill` has it: no other file, but it does not show what has changed either.
- A comparison with the text of every release, without a note: nothing added to the skill, but a skill that the project has changed could not be told from one of its own.
- The first text kept in the repository: a merge without earlier releases in the program, but each skill would lie there twice, and agents might find both.

**Consequences:** each release of reqman carries the skills of all those before it, some tens of kilobytes each. A skill whose release reqman does not carry, such as a later one, is left as it is, with a word on why. An agent that rewrites the front matter of a skill can lose the note, and the skill then counts as the project's own.

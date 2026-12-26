---
title: Keeping Skills Up to Date
---

The installers differ in how they know what they installed, and in what they do with a skill that its project has changed since:

- `gh skill` writes the origin and a fingerprint of the skill into its fields, by which it finds that the origin has a newer one. When forced, its update overwrites local changes.
- `npx skills` keeps a file, `skills-lock.json`, with a fingerprint of each skill, by which it reports those changed since.
- Spec Kit, which installs instructions as OpenSpec does, keeps a list of the files that it wrote. Where one has changed since, its upgrade stops, unless it is forced.
- GitLab's `glab skills` carries its own skill inside the program, installs it in `.agents/skills`, and overwrites a copy that differs.

An update has to expect both a copy that nobody has touched and one that its project has changed. A study of 2462 skills copied into public repositories found that the projects had changed nearly half of them, mostly to fit them to their own surroundings. Two fifths of the others had missed an update of their source. The less a project has to change, the easier the update: what differs from one project to the next, its types and its rules, is better asked of reqman ([HLR-AGENT.GUIDANCE-01](../artifacts/HLR/AGENT.GUIDANCE.md)) than written into the skills.

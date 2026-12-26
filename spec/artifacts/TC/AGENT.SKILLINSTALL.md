---
version: 1
status: draft
title: Skills written, merged and left
relationships:
  verify:
  - FRE-AGENT.SKILLSET-01
  - FRE-AGENT.SKILLFILES-01
  - FRE-AGENT.SKILLRULES-01
  - FRE-AGENT.SKILLTARGET-01
  - FRE-AGENT.SKILLCLASH-01
  - FRE-AGENT.SKILLEDITED-01
  - FRE-AGENT.SKILLAGE-01
  - REQ-AGENT.SKILLFORMAT-01
  - SDS-AGENT.SKILLS-01
  - FDS-AGENT.SKILLINSTALL-01
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests, on Linux and on Windows; client, for the dialog.

**Setup:** a repository with a specification, and a copy of reqman's skills under an earlier version, in which some lines read otherwise, one skill is missing and one is there that has gone since.

**Steps:**

1. Install the skills for each agent that reqman knows, one at a time. Expect the four skills of [FRE-AGENT.SKILLSET-01](../FRE/AGENT.SKILLSET.md) in its directory ([FRE-AGENT.SKILLTARGET-01](../FRE/AGENT.SKILLTARGET.md)), and no other file of the repository or of the user's changed ([FRE-AGENT.SKILLFILES-01](../FRE/AGENT.SKILLFILES.md)). Install them again. Expect nothing written.
2. Check each skill against the specification of the format: its name, its fields, their lengths and its files ([REQ-AGENT.SKILLFORMAT-01](../REQ/AGENT.SKILLFORMAT.md)). Expect no path of a directory of skills in its text, and every command that it names among those of the reqman program ([SDS-AGENT.SKILLS-01](../SDS/AGENT.SKILLS.md)).
3. Expect in the skills that write, edit and check the command that returns the project's rules, and in their references the default rules, as that command returns them for a new specification ([FRE-AGENT.SKILLRULES-01](../FRE/AGENT.SKILLRULES.md)).
4. Put a skill of the same name, without a release, in the place of one. Install. Expect it unchanged and named, and the other three installed ([FRE-AGENT.SKILLCLASH-01](../FRE/AGENT.SKILLCLASH.md)).
5. Install the earlier version, and update. Expect the texts of the release that runs, the new skill there, and the one that has gone taken away. Take a skill out, and update again. Expect it to stay away ([FDS-AGENT.SKILLINSTALL-01](../FDS/AGENT.SKILLINSTALL.md)).
6. Install the earlier version, change a line that the new one leaves alone and a line that it changes, and update. Expect both kept, all the other lines new, and the second one named with the release's text ([FRE-AGENT.SKILLEDITED-01](../FRE/AGENT.SKILLEDITED.md)). Do the same with files whose lines end as on Windows. Expect these ends kept.
7. Check a specification with skills of an earlier and of a later version. Expect both versions named each time, and the result of the check unchanged. Update. Expect the later ones left ([FRE-AGENT.SKILLAGE-01](../FRE/AGENT.SKILLAGE.md)).
8. Make the directory of the skills a link that leads out of the repository, and then one that stays within it. Expect a refusal, and the skills installed. Install outside of any repository. Expect a refusal ([FDS-AGENT.SKILLINSTALL-01](../FDS/AGENT.SKILLINSTALL.md)).
9. In the client, open the dialog, install, and update. Expect the agents of the repository marked, and the same files as from the command. Share the editor, and send the request as somebody who signed in. Expect it refused ([FDS-AGENT.SKILLINSTALL-01](../FDS/AGENT.SKILLINSTALL.md)).
10. Scan the repository for citations. Expect none from the skills ([FRE-CODE.CITEFILES-04](../FRE/CODE.CITEFILES.md)).

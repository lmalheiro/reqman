---
version: 1
status: draft
title: The project file, reqman.toml
relationships:
  satisfy:
  - ADR-INTEROP.FORMAT-01
  - ADR-CHECK.RULES-01
  - ADR-MODEL.PARAMETERS-01
  trace:
  - SDS-INTEROP.LAYOUT-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The project file is a TOML file at the root of the specification's directory. It holds what applies to the whole specification ([ADR-INTEROP.FORMAT-01](../ADR/INTEROP.FORMAT.md)), in these tables.

**Elements:**

- `project`: the project's lasting identifier, drawn when the project is created and never changed; its name; the version of the format of its files; the release of reqman that it pins ([ADR-CHECK.CI-02](../ADR/CHECK.CI.md)); and the branch of its main line.
- `type`: one entry per artifact type, with its prefix, role, stereotype, description and terminal mark.
- `rules`: the release of reqman whose default rules the project took when it was created, and one entry per rule that the project sets, on or off, blocking or not, with its settings ([SDS-CHECK.REGISTRY-02](CHECK.REGISTRY.md)).
- `parameter`: one entry per parameter, with its name, its unit in UCUM and its description ([ADR-MODEL.PARAMETERS-01](../ADR/MODEL.PARAMETERS.md)).
- `dependency`: one entry per specification that the project depends on, under the name that its identifiers carry before a colon, with the other project's lasting identifier, its repository or its project in the service, and the release ([FDS-MODULE.RESOLVE-01](../FDS/MODULE.RESOLVE.md)).
- `source`: the paths that the citation scan leaves out, the form in which a test's name cites an artifact, and the template of a link to a file and line in the repository's web view, with the placeholders `path`, `line` and `revision` ([FDS-CODE.SCAN-02](../FDS/CODE.SCAN.md)).
- `agents`: the e-mail addresses, or their patterns, by which commits name agents as their co-authors ([FDS-INTEROP.MAINLINE-02](../FDS/INTEROP.MAINLINE.md)).
- `approvers`: the users of the code host who may approve an agent's change in the repository ([FDS-CHECK.CICHECK-02](../FDS/CHECK.CICHECK.md)).
- `release`: the pattern from which a release's label makes the name of its tag ([FDS-MODULE.RELEASE-01](../FDS/MODULE.RELEASE.md)).
- `formal`: for each formal language, the command that checks a model or a proof and its time limit, and the number of states up to which a state diagram is drawn ([FDS-FORMAL.RUN-01](../FDS/FORMAL.RUN.md)).
- `exchange`: for each tool of the list *T*, its adjustments to the mapping of ReqIF attributes ([FDS-INTEROP.REQIF-01](../FDS/INTEROP.REQIF.md)).

**Invariants:** the project file is a file of the specification, so a change to it is part of a change set, and applies once that change set is accepted ([FRE-CHECK.RULECHANGE-01](../FRE/CHECK.RULECHANGE.md)).

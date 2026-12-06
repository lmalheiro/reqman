## Audit: The bootstrap release, below its high-level requirements — 2026-12-04

> **Disposition: applied on 2026-12-04, under your standing instruction to apply fixes without
> waiting.** Every finding marked *Applied* is now in the specification:
> - 62 artifacts changed and moved to version 02. Every reference followed them, the README's
>   examples included.
> - Two functional requirements are new: FRE-MODEL.KEYFIXED-01 and FRE-CONFLICT.HUMAN-01.
> - The rules on release scope were added as prose, with no version change, in three places:
>   - the Introduction's Scope and Releases;
>   - the opening of the Structural and Functional Design chapter;
>   - the Releases paragraph of the Test Case Specifications chapter.
>
> Five decisions were assumed. Each is listed in the Introduction's Open Questions, where it can
> be reversed:
> 1. An identifier is written with the capital letters A to Z and digits, and each version in
>    one way (FRE-MODEL.GRAMMAR-02).
> 2. An artifact's type and SUBID are fixed once it is added; renaming means adding a new
>    artifact and deprecating the old (FRE-MODEL.KEYFIXED-01).
> 3. An import reports what it cannot express in narrative sections, not only in bodies
>    (HLR-INTEROP.LOSSES-02).
> 4. The citation scan leaves out the specification's own directory (FRE-CODE.CITEFILES-02).
> 5. In the bootstrap release, the code host protects the main line from rewriting and from
>    changes whose check has not passed. The record of a rejected change set is its pull
>    request there (FDS-INTEROP.MAINLINE-02).
>
> **Not applied, because they are yours to decide:**
> - Whether four more high-level requirements join the bootstrap list (finding D2). This is now
>   Open Question 7.
> - The performance figures *K*, *A*, *C*, *L*, *V*, *G* and *F* (Open Question 5).

**Scope.** The audit covers HLR-SCOPE.BOOTSTRAP-01, the 46 high-level requirements it lists, and
every artifact that refines, derives from, satisfies or verifies them, directly or through others:
- 303 artifacts: 47 HLR, 17 UC, 85 FRE, 22 REQ, 23 ADR, 19 SDS, 18 FDS and 72 TC.
- Artifacts outside that scope were read wherever one inside depends on them.
- The two new FREs join the scope, which now holds 305 artifacts.

Quotes and identifiers below come from the version audited, before the fixes.

**Rules.** The `req-checking` skill, Layers 0 to 4.

### Summary

- **303 artifacts audited: 0 critical, 26 major, 22 minor.**
  - 2 of the major findings are document-level and 24 concern artifacts.
  - All but 7 findings are applied. Those 7:
    - the 3 placeholders of Open Question 5;
    - the 4 findings that wait on Open Question 7: D2, UC-CHECK.RULES-01 (with the two HLRs
      that name writing rules), UC-AGENT.CODE-01, and the minor one on HLR-SCOPE.RAC-01.
- **Layer 0**, imported from `reqman-report.py`:
  - No unaccounted artifact, no undeclared prefix and no cycle.
  - The tracing report lists one orphan, HLR-SCOPE.SELFHOST-01. It lies outside the scope and
    has a terminal marker by design. reqman would not count it as an orphan
    (FRE-CHECK.ORPHAN-01).
  - The only unmet obligations are those to be satisfied by implementations (IMP): 178 in the
    document, 109 in the scope. They are expected while no code exists.
- **Layer 4:**
  - Every relationship runs in an allowed direction:
    - FRE and REQ derive from HLR, and REQ from ADR;
    - ADR satisfy FRE and HLR, and designs satisfy ADR and REQ;
    - TC verify;
    - UC refine HLR;
    - traces join designs.
  - The multi-parent derivations explain each parent (G7): FRE-CHECK.OPEN-01's four, and the
    new FRE-CONFLICT.HUMAN-01's two.
  - 92 links, counted after the fixes, lead from an artifact in the scope to one outside it.
    They are the evidence for finding D1.
- **The most frequent problem** is a bootstrap artifact that relies on a high-level requirement
  missing from the bootstrap list. It is behind D1, D2 and six of the use-case findings.
- **About 230 artifacts have no finding of their own** beyond D1.

### Document-level findings

#### D1 — The release scope is undefined below the high-level requirements
- [Major] S3/G8: HLR-SCOPE.BOOTSTRAP-01 lists 46 high-level requirements, and nothing says
  which artifacts below them the bootstrap release delivers.
  - The test chapter's Releases paragraph runs "the test cases of artifacts that the bootstrap
    release does not meet" later, a set that no rule defines.
  - The design chapter promised: "Where part of a design serves only the releases after the
    bootstrap release, the design says so". Most designs do not. These bootstrap designs carry
    parts for unlisted requirements:
    - ADR-CHECK.CI-01 (approval);
    - FDS-CHECK.CICHECK-01, steps 4, 5 and 7 (approval, formal checks, digest);
    - ADR-IMPACT.SUSPECT-01, bullets 3 to 5 (proposals, agents' reviews, upgrades);
    - FDS-IMPACT.GENERATE-01, steps 3 to 5 (copies, releases);
    - ADR-VIEW.PUBLISH-01 and FDS-VIEW.PUBLISH-01 (test results);
    - ADR-AGENT.CONTEXT-01 and FDS-AGENT.CONTEXT-01 (test results, parameters);
    - ADR-CODE.CITATIONS-01 (transition markers).
  - Many test cases mix the two releases:
    - TC-MODEL.OPENITEMS-01 (findings, threads, candidate conflicts);
    - TC-MODEL.STORE-01 (the store of later releases);
    - TC-MODEL.RELATIONS-01 and TC-EDIT.ARTIFACT-01 (a dependency on another project's
      release);
    - TC-CHECK.REPORT-01;
    - TC-IMPACT.MARKS-01, steps 3 to 5, and TC-IMPACT.GENERATE-01;
    - TC-VIEW.GRAPH-01, step 3, and TC-VIEW.FILTER-01, step 2;
    - TC-CODE.SCAN-01, step 3;
    - TC-ARCH.PLATFORMS-01, steps 3 to 5;
    - TC-AGENT.DRAFT-01, steps 3 to 6, and TC-AGENT.SURFACES-01, step 5;
    - the methods "with the desktop and the web client" and "with PostgreSQL and with SQLite".
  - Use cases and test cases name actors by a role of the TENANT domain, which the bootstrap
    release does not have:
    - "a maintainer" in UC-VIEW.PUBLISH-01, UC-CHECK.RULES-01, UC-INTEROP.IMPORT-01 and
      TC-MODEL.TYPES-01;
    - the test chapter's starting point: "Users with each role of FRE-TENANT.ROLES-01".
  - REQ-ARCH.REPLICA-01, CLOUDS-01, MIX-01 and STATELESS-01 enter the scope through
    ADR-ARCH.TIERS-01, although the bootstrap release runs one process on a workstation.

  Fix: *Applied.*
  - Scope and Releases gains a rule:
    - an artifact belongs to the bootstrap release when it refines, derives from, satisfies or
      verifies a requirement that the release meets;
    - what such an artifact holds only for later requirements comes with the release that meets
      them: a flow of a use case, a part of a design, a step of a test case;
    - in the bootstrap release, an actor named by a role is any human user.
  - The design chapter's promise is replaced by a pointer to that rule.
  - The test chapter's Releases paragraph now names the steps and the parts of a method that
    run from a later release.
  - Where a use case's main flow needed a later release, the main flow was made
    release-neutral. Those findings follow below.

#### D2 — Four unlisted high-level requirements are relied on by listed ones
- [Major] S4: the bootstrap release must meet these listed artifacts, which rely on unlisted
  ones.
  - **Writing rules.** They come with HLR-CHECK.QUALITY-01. Yet:
    - HLR-CHECK.RULES-01 adopts "the relationship rules and the writing rules";
    - HLR-AGENT.GUIDANCE-01 returns "the writing rules the project has adopted";
    - FRE-CHECK.SETTINGS-01, UC-CHECK.RULES-01 and SDS-CHECK.REGISTRY-01 set "the list of vague
      terms, the list of escape clauses" and the longest title.
  - **Review by artifact.** It is HLR-COLLAB.DIGEST-01. Yet:
    - HLR-SCOPE.RAC-01's rationale counts "review by artifact rather than by line" among the
      tools that meet the goal;
    - UC-AGENT.CODE-01, steps 6 and 7, has the pull request carry "reqman's account of the
      change, artifact by artifact";
    - FDS-CHECK.CICHECK-01, step 7, posts that digest.
  - **Approval of an agent's change.** It is HLR-AGENT.APPROVAL-01, and it is already designed
    into the bootstrap's continuous integration (ADR-CHECK.CI-01, FDS-CHECK.CICHECK-01, step 4).
    UC-AGENT.DRAFT-01, steps 4 to 6, and TC-AGENT.CODE-01 rely on it.
  - **Offers of references.** They are HLR-EDIT.REFERENCE-01, and they are already designed
    into the bootstrap's editor (ADR-EDIT.EDITOR-01, SDS-EDIT.CLIENTINDEX-01, and the offers of
    FDS-EDIT.VALIDATE-01).

  Fix: *Not applied: the list is yours.* It is asked as Open Question 7.
  - If you add the four, nothing else changes.
  - If you add none, the two HLRs that name writing rules need rewording, and so do steps 6
    and 7 of UC-AGENT.CODE-01.

### Major findings by artifact

#### UC-EDIT.ARTIFACT-01 — Write an artifact   [draft, useCase]
- [Major] S1/S4: two steps of the main flow need unlisted requirements:
  - step 5, where "reqman offers the matching artifacts of the project", needs
    HLR-EDIT.REFERENCE-01;
  - step 7, "The artifact limits a time. The author states that quantity as a parameter", needs
    HLR-MODEL.PARAMETER-01.

  HLR-TEST.ACCEPT-01 tests "each use case flow that a release of reqman can carry out", so the
  bootstrap release has no scenario for this main flow. It is the only use case that shows
  HLR-EDIT.STRUCTURED-01 and HLR-EDIT.VALIDATE-01. It is also the flow through which
  UC-SCOPE.BOOTSTRAP-01, step 3, writes the next release.

  Fix: *Applied as UC-EDIT.ARTIFACT-02.*
  - The main flow writes references and targets by their identifiers.
  - The offers, and the parameters with their declaration, became alternative flows.
  - TC-EDIT.ARTIFACT-02 follows the new flows.
  - The expectations of HLR-EDIT.REFERENCE-01 and HLR-MODEL.PARAMETER-01 are still met, by the
    alternative flows.

#### UC-IMPACT.REVIEW-01 — Review suspect dependents   [draft, useCase]
- [Major] S1/S4: this is the only use case of HLR-IMPACT.SUSPECT-01, but its main flow is an
  agent's, and two unlisted requirements carry it:
  - step 3, "the agent records a review";
  - step 4, "the agent attaches to it a change set", which needs HLR-IMPACT.PROPOSAL-01;
  - step 5, "the agent's reviews that wait for their approval", which needs
    HLR-AGENT.REVIEW-01.

  No flow of the use case runs in the bootstrap release, and neither does step 5 of
  UC-SCOPE.BOOTSTRAP-01.

  Fix: *Applied as UC-IMPACT.REVIEW-02.*
  - The main flow is a human user's review: reading the alteration, recording that the
    dependent holds, or revising it in a change set.
  - The agent's reviews and attached revisions became alternative flows.
  - TC-IMPACT.REVIEW-02 follows.

#### UC-CONFLICT.SETTLE-01 — Settle a conflict   [draft, useCase]
- [Major] S1/S4: this is the only use case of HLR-CONFLICT.RECORD-01, but its main flow starts
  with requirements the bootstrap release lacks:
  - "The checks find two artifacts that allow ranges of one parameter with no value in common"
    needs HLR-CONFLICT.CANDIDATE-01 and HLR-MODEL.PARAMETER-01;
  - the next step is "examines the candidate and confirms it".

  Only the alternative flow "A human user declares a conflict directly" could run in the
  bootstrap release, and it resolves nothing.

  Fix: *Applied as UC-CONFLICT.SETTLE-02.*
  - The main flow: a human user records a conflict and resolves it by a change set, and reqman
    closes it when that change set is accepted.
  - Candidates, an agent's report, dismissal and a decision are alternative flows.
  - TC-CONFLICT.SETTLE-02 follows.

#### UC-VIEW.PUBLISH-01 — Publish a specification   [draft, useCase]
- [Major] S1/S4: the main flow "selects a release of the specification". Releases come with
  HLR-MODULE.RELEASE-01, which is not listed. Yet UC-SCOPE.BOOTSTRAP-01, step 6, publishes
  through this flow, and HLR-VIEW.DOCUMENT-01 itself does not ask for a release.

  Fix: *Applied as UC-VIEW.PUBLISH-02.*
  - The main flow publishes the current state, and a release is the alternative flow.
  - TC-VIEW.PUBLISH-02 follows.

#### UC-CHECK.RULES-01 — Adopt a project's rules   [draft, useCase]
- [Major] S4: step 1 gives "the default relationship and writing rules", and step 2 "sets the
  lists of vague terms and escape clauses, and the longest title". Writing rules come with
  HLR-CHECK.QUALITY-01, which is not listed. The same holds for HLR-CHECK.RULES-01 and
  HLR-AGENT.GUIDANCE-01 (D2).

  Fix: *Not applied: it waits on Open Question 7.* Adding HLR-CHECK.QUALITY-01 settles this
  finding as it stands.

#### UC-AGENT.CODE-01 — Implement a change with an agent   [draft, useCase]
- [Major] S4: in step 6, "the pull request carries reqman's account of the change, artifact by
  artifact", and step 7 reviews "the account". TC-AGENT.CODE-01, step 3, expects it. That
  account is HLR-COLLAB.DIGEST-01, which is not listed (D2).

  Fix: *Not applied: it waits on Open Question 7.*

#### HLR-CONFLICT.RECORD-01 — Open conflicts until resolved   [draft, stakeholderRequirement]
- [Major] S1: a conflict stays open "until a human user records its resolution". In the
  bootstrap release:
  - a resolution is a file that any commit can add (FDS-MODEL.OPENITEMS-01, step 1);
  - the only check on an agent's commits, ADR-CHECK.CI-01's approval, covers altering an
    accepted or implemented artifact and setting a status to accepted. It does not cover
    records.

  So an agent could resolve a conflict.

  Fix: *Applied.*
  - New: FRE-CONFLICT.HUMAN-01, "IF an agent records the confirmation, the dismissal or the
    resolution of a conflict, THEN reqman shall refuse the record."
    - It derives from HLR-CONFLICT.RECORD-01 and HLR-CONFLICT.CANDIDATE-01.
    - It writes down the assumed answer "Only a human user confirms, dismisses or resolves a
      conflict".
  - ADR-CHECK.CI-02 and FDS-CHECK.CICHECK-02 fail a change that is co-authored by an agent
    and adds such a record.
  - FDS-MODEL.OPENITEMS-02 has the service refuse such a record.
  - TC-CHECK.CICHECK-02 verifies it.

#### FRE-MODEL.GRAMMAR-01 — Identifier grammar   [draft, functionalRequirement]
- [Major] L4/S1: the grammar leaves open what two parsers would decide differently:
  - "each name made of letters and digits" does not say which letters: small ones, accented
    ones?
  - the prefix of the artifact's type is unconstrained, so a prefix holding a dot or a hyphen
    would break the three parts;
  - "a version of two or more decimal digits" admits 001 beside 01.

  Fix: *Applied as FRE-MODEL.GRAMMAR-02.* This is an assumed decision.
  - The prefix and the names use the capital letters A to Z, and the names digits too.
  - A version is a positive number of two digits, or of more digits without a leading zero.
  - TC-MODEL.IDENT-02 adds a small letter, a digit in a prefix, 00 and 001.

#### FRE-MODEL.DANGLING-01 — Relationships to existing artifacts   [draft, functionalRequirement]
- [Major] S1/S4: "IF a change set adds a relationship whose target is neither..." covers only
  adding a relationship.
  - A change set that removes an artifact leaves the relationships that target it dangling,
    and so does a commit that deletes the artifact's file in the bootstrap release.
  - References in bodies dangle too.
  - The rules of HLR-CHECK.STRUCTURE-01 do not catch it: they cover roles, cycles, copies and
    orphans.
  - ADR-MODEL.CORE-01 already validated "relationships whose target does not exist", in the
    state a change set produces. That is broader than the requirement.

  Fix: *Applied as FRE-MODEL.DANGLING-02*, titled "References to existing artifacts": "IF a
  change set would leave a relationship, or a reference in a title, a body or a narrative
  section, whose target is neither an artifact of the project nor an interface artifact of a
  release on which the project depends, THEN reqman shall reject the change set."
  - ADR-MODEL.CORE-02 follows.
  - TC-MODEL.RELATIONS-02 adds the two removals.

#### FRE-EDIT.ATTRIBUTES-01 — Attributes chosen, not typed   [draft, functionalRequirement]
- [Major] L10/S1: reqman lets a user "set an artifact's type … and its SUBID … by writing
  them", without saying whether that holds for an existing artifact.
  - Either change alters the artifact's key (ADR-MODEL.CORE-01).
  - Nothing says what becomes of its history, its references and its citations.

  Fix: *Applied by a new requirement, FRE-MODEL.KEYFIXED-01.* This is an assumed decision.
  - Its text: "IF a change set changes the type or the SUBID of an artifact that the project
    already holds, THEN reqman shall reject the change set."
  - To rename an artifact, an author adds a new one and deprecates the old.
  - ADR-MODEL.CORE-02 satisfies it, and TC-MODEL.IDENT-02 verifies it.
  - FRE-EDIT.ATTRIBUTES-01 is unchanged.

#### FDS-EDIT.VALIDATE-01 — Checking an edit as it is made   [draft, functionalRequirement]
- [Major] S4/S6: two artifacts treat coverage as a model rule:
  - step 3 checks the obligations "that it meets or ceases to meet";
  - TC-EDIT.VALIDATE-01, step 2, expects a breach when the user removes "the relationship that
    met another artifact's obligation".

  HLR-EDIT.VALIDATE-01 limits the model rules to the grammar, declared types, existing
  targets, and the rules of HLR-CHECK.STRUCTURE-01. Coverage is a report
  (HLR-CHECK.COVERAGE-01), not a breach. If it counted as one, no new artifact could ever be
  "free of breaches of the model rules", which is the outcome of UC-EDIT.ARTIFACT-01.

  Fix: *Applied as FDS-EDIT.VALIDATE-02 and TC-EDIT.VALIDATE-02.*
  - Step 3 checks the kind and type of the obligations the candidate declares, its targets,
    the artifacts it leaves without a relationship, and its cycles.
  - The test removes the only relationship of its target, and expects that orphan.

#### SDS-MODEL.STORE-01 — Log and records in the store   [draft, structuralRequirement]
- [Major] S1: the invariant reads "the role with which the instances reach the database may
  insert rows … but neither update nor delete them; only a migration, under a role of its own,
  converts them". The same tables serve SQLite, which has neither roles nor grants. The
  invariant cannot hold there, and step 2 of TC-MODEL.STORE-01 cannot pass.

  Fix: *Applied as SDS-MODEL.STORE-02 and TC-MODEL.STORE-02.*
  - PostgreSQL enforces the invariant through grants, and SQLite through triggers that abort
    an update or a delete.
  - A migration runs under its own role in PostgreSQL, and with the triggers dropped in
    SQLite.

#### FRE-IMPACT.MARK-01 — What a suspect mark records   [draft, functionalRequirement]
- [Major] S6: "A review of the dependent clears every mark made before it" (made before the
  review) contradicts ADR-IMPACT.SUSPECT-01 and FDS-IMPACT.MARKS-01. There, a review clears
  "the mark of the alteration it answers and every earlier mark".
  - The two differ when an alteration is accepted while a review is under way.
  - In the bootstrap release, that happens whenever the review sits on another branch.

  Fix: *Applied as FRE-IMPACT.MARK-02.*
  - The note now follows the decision.
  - In TC-IMPACT.MARKS-02, step 2 accepts a third alteration before the review is recorded,
    and expects the mark of that alteration kept.

#### FRE-CODE.CITEFILES-01 — Files read for citations   [draft, functionalRequirement]
- [Major] S6: reqman reads "every text file of the governed system's repository except those
  that the project excludes", and so do ADR-CODE.CITATIONS-01 and FDS-CODE.SCAN-01, step 1.
  - In requirements as code, the specification lives in that repository.
  - Its files name artifacts, and its records name artifacts "by key and version"
    (ADR-MODEL.RECORDS-01), earlier versions on purpose.
  - Each such record would count as a citation of a superseded version, which
    UC-CHECK.CI-01 makes blocking.
  - No default excludes the specification's directory.

  Fix: *Applied as FRE-CODE.CITEFILES-02, ADR-CODE.CITATIONS-02, FDS-CODE.SCAN-02 and
  TC-CODE.SCAN-02.* This is an assumed decision: the scan leaves out the specification's own
  directory.

#### FRE-INTEROP.EXTVERSION-01 — Outside edits need versions   [draft, functionalRequirement]
- [Major] S1/S4: in the bootstrap release, every change comes from outside reqman.
  - The rule catches a change that "alters an artifact without giving the artifact its next
    version".
  - It misses a change that gives the version by hand and leaves references at the old
    identifier.
  - FRE-INTEROP.FIXUP-01 is a command that the author may not run.
  - HLR-IMPACT.REFERENCES-01 then goes unenforced.

  Fix: *Applied as FRE-INTEROP.EXTVERSION-02*, titled "Outside edits fully versioned". The
  rule also requires the update of each reference, in a title, a body or a narrative section,
  to an artifact that the change gives a new version. ADR-CHECK.CI-02, FDS-CHECK.CICHECK-02,
  TC-INTEROP.OUTSIDE-02 and the Introduction's assumed answer on default rules follow.

#### HLR-INTEROP.LOSSES-01 — Import losses reported   [draft, stakeholderRequirement]
- [Major] S4: "IF a body that reqman imports holds a construct that reqman's body format
  cannot express". FRE-INTEROP.LOSSLOCATE-01 and FRE-INTEROP.LOSSORIGINAL-01 also speak of
  bodies only.
  - No body of this specification holds a figure or a table. The TikZ figure (Context
    chapter), the tables (Introduction and appendices) and the overview diagram all sit in
    narrative prose, which HLR-INTEROP.IMPORT-01 imports.
  - UC-SCOPE.BOOTSTRAP-01 ("this document's TikZ figures") and TC-SCOPE.BOOTSTRAP-01, step 5,
    expect losses in prose to be reported.
  - ADR-INTEROP.IMPORT-01 reports them: "Figures drawn in TikZ are kept as original text, and
    reported".
  - No requirement asks for it.

  Fix: *Applied as HLR-INTEROP.LOSSES-02.* This is an assumed decision.
  - Narrative sections are covered as well as bodies.
  - These follow: FRE-INTEROP.LOSSLOCATE-02, FRE-INTEROP.LOSSORIGINAL-02,
    ADR-INTEROP.IMPORT-02, FDS-INTEROP.IMPORT-02, UC-INTEROP.IMPORT-02, TC-INTEROP.IMPORT-02
    and TC-INTEROP.LATEX-02.

#### FDS-MODEL.OPENITEMS-01 — Open items from records   [draft, functionalRequirement]
- [Major] S1: a review (FRE-IMPACT.REVIEWREC-01) or a resolution (FRE-CONFLICT.RESOLVE-01,
  FRE-CONFLICT.CLOSE-01) may name the change set that revises or fixes. In the bootstrap
  release:
  - a change set exists only once it is on the main line (FDS-INTEROP.MAINLINE-01);
  - a record reaches the main line "with the user's next change".

  Nothing said how a record names a change set that is not yet accepted.

  Fix: *Applied as FDS-MODEL.OPENITEMS-02.*
  - Such a record is written on that change set's branch, and names no change set.
  - The change set that brings the record to the main line is the one it names.

#### SDS-ARCH.PLATFORMS-01 — Builds for each platform   [draft, structuralRequirement]
- [Major] S6: the Debian 13 package depends on "the WebKitGTK web view, GTK and the libraries
  they need, and nothing else".
  - Publishing prints its PDF with a headless Chromium (ADR-VIEW.PUBLISH-01,
    FDS-VIEW.PUBLISH-01).
  - Publishing is part of the bootstrap release (HLR-VIEW.DOCUMENT-01, UC-SCOPE.BOOTSTRAP-01,
    step 6).

  Fix: *Applied as SDS-ARCH.PLATFORMS-02.*
  - The package also depends on the Chromium of the Debian 13 archive.
  - In TC-ARCH.PLATFORMS-02, step 2 publishes a document on that fresh system.

#### SDS-ARCH.WORKSTATION-01 — The service on a workstation   [draft, structuralRequirement]
- [Major] S6: "The desktop client, the reqman program's commands and the MCP server read that
  file to find the service and to authenticate to it."
  - The MCP server is the agents' surface (ADR-AGENT.PROTOCOL-01).
  - Authenticating with the user's secret makes each act of an agent the user's.
  - That contradicts ADR-TENANT.AUTH-01 ("agents get tokens of their own") and
    FRE-AGENT.IDENTITY-01.

  Fix: *Applied as SDS-ARCH.WORKSTATION-02.*
  - The MCP server reads the file only to find the service, and authenticates with its agent's
    token.
  - TC-ARCH.WORKSTATION-02, step 4, checks both.

#### FDS-INTEROP.MAINLINE-01 — Change sets from the main line   [draft, functionalRequirement]
- [Major] S1/S4, provenance: an agent's change set, submitted through the workstation's
  service, is recorded as the user's.
  - It is committed "with the user as author" (FDS-COLLAB.REVIEW-01).
  - Step 3 recognises agents only as co-authors that the project file lists.
  - So HLR-AGENT.PROVENANCE-01 fails on the very path that the bootstrap design offers agents.
  - Besides, the bootstrap's way of submitting was designed only in FDS-COLLAB.REVIEW-01,
    which serves HLR-COLLAB.REVIEW-01 and so lies outside the scope.

  Fix: *Applied as FDS-INTEROP.MAINLINE-02.*
  - Its new step 1 designs submission through the service.
  - The agent is a co-author, under the name and the version it declares.
  - FDS-COLLAB.REVIEW-02 points to that step.
  - TC-INTEROP.MAINLINE-02, step 3, verifies it.
- [Major] S1, acceptance and rejection:
  - The main line is the log "that is never rewritten" (ADR-MODEL.LOG-01), yet nothing
    protects it.
  - A forced push breaks step 2's walk "from the last commit it took".
  - A merge past a failed check puts on the main line a change set that reqman never
    accepted, against FRE-COLLAB.ATOMIC-01.
  - FRE-COLLAB.RECORD-01 asks for "the time of its acceptance or rejection". A rejected
    change set never reaches the main line, and nothing records it.
  - The only test of both requirements, TC-COLLAB.ACCEPT-01, runs on the service's store,
    which the bootstrap release does not have.

  Fix: *Applied.* This is an assumed decision.
  - Invariants:
    - the code host protects the main line from rewriting and from changes whose check has
      not passed;
    - after a rewrite, the service builds its index again and tells the user;
    - the record of a rejected change set is its pull request, with the failed run of the
      check.
  - TC-INTEROP.MAINLINE-02 now verifies FRE-COLLAB.ATOMIC-01 and FRE-COLLAB.RECORD-01 in the
    bootstrap release.

#### REQ-SCOPE.VOLUME-01, REQ-EDIT.DELAY-01, REQ-VIEW.FLUID-01   [draft, requirement]
- [Major] L5/S2, three findings: the bounds are placeholders. They are *K*, *A*, *C* and *L*
  for the check's time, *V* for the delay before a breach shows, and *G* and *F* for the
  fluid graph. Their test cases can only report times, and the prototype that
  ADR-ARCH.CLIENTS-01 waits on cannot pass or fail without *G* and *F*.

  Fix: *Not applied: the figures are yours (Open Question 5).*

### Minor findings by artifact

#### HLR-SCOPE.RAC-01 — Agent-scale requirements as code   [draft, stakeholderRequirement]
- [Minor] S4: the rationale counts "review by artifact rather than by line
  (HLR-COLLAB.DIGEST-01)" among the tools that meet the goal, which the bootstrap release must
  meet.

  Fix: *Not applied.* It is settled by Open Question 7.

#### UC-SCOPE.BOOTSTRAP-01 — Develop reqman with reqman   [draft, useCase]
- [Minor] L9: "the developers of reqman, human users, and the coding agents" reads as three
  actors.

  Fix: *Applied as UC-SCOPE.BOOTSTRAP-02:* "the developers of reqman, who are human users, and
  the coding agents that act for them". The alternative flow says "text format", as
  HLR-INTEROP.LOSSES-02 now does.

#### TC-SCOPE.BOOTSTRAP-01 — Taking this specification over   [draft, verify]
- [Minor] S1: step 3 expects dependents "marked suspect until it is reviewed", but no step
  reviews one.

  Fix: *Applied as TC-SCOPE.BOOTSTRAP-02:* "Review one of them, and expect its mark cleared and
  the others' kept."
- [Minor] S1: step 5 asks to "expect the next check to report nothing about it". The same
  holds for TC-INTEROP.IMPORT-01, step 4: "the figure no longer reported". No check reports a
  kept LaTeX block after the import, so these expectations pass whatever happens.

  Fix: *Applied:* "expect no block marked as LaTeX left in the section" (or "in the body or the
  section").

#### FRE-MODEL.MEETABLE-01 — Obligations that can be met   [draft, functionalRequirement]
- [Minor] L9: "reqman shall refuse the declaration". Its sibling requirements reject the change
  set, and in the bootstrap release declarations arrive in commits.

  Fix: *Applied as FRE-MODEL.MEETABLE-02:* "IF a change set declares a coverage obligation
  whose …, THEN reqman shall reject the change set."

#### FRE-MODEL.TYPEINUSE-01 — Types in use kept   [draft, functionalRequirement]
- [Minor] L10: "while the project holds an artifact of that type" does not say whether before
  or after the change set.

  Fix: *Applied as FRE-MODEL.TYPEINUSE-02:* "and the project would hold an artifact of that
  type once the change set is accepted".

#### FRE-MODEL.UNDONE-01 — Undone alterations keep the version   [draft, functionalRequirement]
- [Minor] E2: an IF/THEN for a normal case. An alteration that is undone is not a fault.

  Fix: *Applied as FRE-MODEL.UNDONE-02:* "WHEN reqman accepts a change set whose edits leave an
  artifact's title and body as they were …".

#### TC-MODEL.HISTORY-01 — Tracing an artifact's history   [draft, verify]
- [Minor] S1: the setup holds an artifact "altered by three accepted change sets", and step 1
  expects "its three versions". Creation and three alterations make four versions.

  Fix: *Applied as TC-MODEL.HISTORY-02:* "created by an accepted change set and altered by two
  more".

#### ADR-CHECK.CI-01 — CI compares base and head   [draft, designConstraint]
- [Minor] S6: the decision counts a breach as brought in "if no breach of the base has the
  same fingerprint". FDS-CHECK.CICHECK-01, step 6, also counts a fingerprint the base holds
  "fewer times", and TC-CHECK.CICHECK-01, step 3, tests it.

  Fix: *Applied as ADR-CHECK.CI-02:* "if the base holds fewer breaches with its fingerprint
  than the head does".

#### FDS-CHECK.PIPELINE-01 — Running the checks   [draft, functionalRequirement]
- [Minor] L4: "The checks of a large specification run as a job of the service" gives no
  bound for "large".

  Fix: *Applied as FDS-CHECK.PIPELINE-02:* "In the service, each request for checks runs as a
  job …, whose result the user receives when it ends."

#### SDS-CHECK.REGISTRY-01 — Registry of rules   [draft, structuralRequirement]
- [Minor] L10: the invariant names "the one that the project file records", but the project
  file records two releases: the pinned one, and the one whose default rules the project took.

  Fix: *Applied as SDS-CHECK.REGISTRY-02*, which names the second.

#### FRE-IMPACT.REMOVAL-01 — Removal and deprecation reach   [draft, functionalRequirement]
- [Minor] S4: the requirement holds only "WHEN reqman lists the impact". FDS-IMPACT.MARKS-01,
  step 1, also marks the dependents of removed or deprecated artifacts, which no requirement
  asked for.

  Fix: *Applied as FRE-IMPACT.REMOVAL-02:* "…, or marks the dependents of what an accepted
  change set alters, …". TC-IMPACT.MARKS-02 adds a deprecation.

#### ADR-IMPACT.SUSPECT-01 — Suspect marks derived, not stored   [draft, designConstraint]
- [Minor] S4: bullet 1 marks "each artifact that then depended on it directly".
  FDS-IMPACT.MARKS-01 also marks those "in conflict with it", and the Definitions exclude
  conflicts from dependents.

  Fix: *Applied as ADR-IMPACT.SUSPECT-02.* The bullet adds "or was in conflict with it, as the
  impact counts them (ADR-IMPACT.GRAPH-01)", and counts removals and deprecations.

#### TC-IMPACT.TRAVERSE-01 — Traversing to the dependents   [draft, verify]
- [Minor] L10: the setup announces "artifacts B, C and D", then uses A, E and X as well. Step
  1 excludes "A's other artifacts" without naming them.

  Fix: *Applied as TC-IMPACT.TRAVERSE-02.*
  - The setup reads "artifacts A to E and X", and gives X chains of three and four
    relationships.
  - Step 1 expects "neither D, nor X, nor the artifacts of X's chains".

#### ADR-CODE.CITATIONS-01 — Citations found by a text scan   [draft, designConstraint]
- [Minor] L9: "an IMP identifier", here and in FDS-CODE.SCAN-01, step 3. FRE-CODE.MARKERS-01
  speaks of the implementation type, which a project may give another prefix.

  Fix: *Applied as ADR-CODE.CITATIONS-02 and FDS-CODE.SCAN-02:* "an identifier whose type has
  the role of implementation, such as IMP".

#### FDS-CODE.SCAN-01 — Scanning for citations   [draft, functionalRequirement]
- [Minor] L4: "a line that holds only a comment" does not say which comments count. The scan
  "depends on no language", and TC-CODE.SCAN-01 needs markers in Rust, Python and YAML.

  Fix: *Applied as FDS-CODE.SCAN-02.* A comment follows a leader that comes first on its line:
  two slashes, a hash sign, two hyphens, a semicolon or a percent sign.

#### FRE-INTEROP.IMPORTSAME-01 — Import checked against LaTeX   [draft, functionalRequirement]
- [Minor] L10: "but for the differences that this chapter makes". An agent that reads the
  artifact alone has no chapter.

  Fix: *Applied as FRE-INTEROP.IMPORTSAME-02:* "but for the three differences below".

#### ADR-ARCH.STORAGE-01 — Repository first, then a store   [draft, designConstraint]
- [Minor] S6: the decision makes "a push of commits made on the main line itself" one change
  set. FDS-INTEROP.MAINLINE-01, step 2, makes each commit one, which is the rule that can be
  built: Git keeps no record of pushes.

  Fix: *Applied as ADR-ARCH.STORAGE-02:* "or a commit made on the main line itself".

#### FDS-INTEROP.MAINLINE-01 — Change sets from the main line   [draft, functionalRequirement]
- [Minor] S1: step 3 does not recognise an agent that commits under its own address as
  author.

  Fix: *Applied as FDS-INTEROP.MAINLINE-02.*
  - "Each author or co-author whose address the project file lists among the agents' …".
  - Such a change set acts on behalf of its other authors or, if it has none, of the author
    of its commit on the main line.

#### SDS-TEST.SUITES-01 — reqman's test suites   [draft, structuralRequirement]
- [Minor] S4: "The suite runs against PostgreSQL and against SQLite", and the client tests run
  "in each browser". Only Debian is qualified for the bootstrap release, which has neither a
  PostgreSQL store nor a web client. TC-TEST.SUITES-01, step 4, is the same.

  Fix: *Applied as SDS-TEST.SUITES-02 and TC-TEST.SUITES-02.* Each part now names the release
  from which it runs.

#### FDS-TENANT.SIGNIN-01 — Sign-in and agent tokens   [draft, functionalRequirement]
- [Minor] L10: to approve an agent's device code, the user "signs in". On a workstation there
  is no identity provider, and a browser cannot read the secret file.

  Fix: *Applied as FDS-TENANT.SIGNIN-02.*
  - On a workstation, the user approves in the desktop client, or with a command of the reqman
    program.
  - TC-TENANT.AGENTS-02 adds the step.

#### SDS-TENANT.SCHEMA-01 — Accounts, grants and tokens   [draft, structuralRequirement]
- [Minor] S1: the invariant relies on "a row-level security policy of PostgreSQL". SQLite,
  which a workstation uses, has none.

  Fix: *Applied as SDS-TENANT.SCHEMA-02:* SQLite serves a workstation's single account, and
  needs no such policy.

### Questions for you

1. **Open Question 7.** Should the bootstrap release also meet these four high-level
   requirements?
   - HLR-CHECK.QUALITY-01
   - HLR-COLLAB.DIGEST-01
   - HLR-AGENT.APPROVAL-01
   - HLR-EDIT.REFERENCE-01

   The last two are already designed for the bootstrap release.
2. **Open Question 5.** What are the performance figures? *G* and *F* matter first.
3. **The five assumed decisions** listed at the top. The one with the widest reach is the
   bootstrap release's reliance on the code host.

### If you can do only three things

1. **Answer Open Question 7.** It closes D2 and three other findings:
   - Adding HLR-CHECK.QUALITY-01 is the strongest case, since two listed requirements already
     name writing rules.
   - Adding the four changes nothing else.
   - Adding none means rewording HLR-CHECK.RULES-01, HLR-AGENT.GUIDANCE-01 and UC-AGENT.CODE-01.
2. **Give the figures of Open Question 5, at least *G* and *F*.** Until then, these cannot pass
   or fail:
   - the client prototype on which ADR-ARCH.CLIENTS-01 depends;
   - TC-VIEW.FLUID-01.

   TC-SCOPE.VOLUME-01 also waits, on *K*, *A*, *C* and *L*.
3. **Confirm the reliance on the code host** (FDS-INTEROP.MAINLINE-02). In the bootstrap
   release, branch protection with a required check is now what makes a change set
   "rejected", and "accepted as a whole". If the code host cannot be relied on for that, the
   bootstrap release needs a log of its own, which ADR-ARCH.STORAGE-01 rejected.

### New and changed requirements: self-check

- **Patterns and wording:**
  - Ubiquitous: FRE-MODEL.GRAMMAR-02, FRE-CODE.CITEFILES-02, FRE-INTEROP.EXTVERSION-02,
    FRE-INTEROP.LOSSLOCATE-02, FRE-INTEROP.LOSSORIGINAL-02 and FRE-INTEROP.IMPORTSAME-02.
  - IF/THEN for unwanted conditions: FRE-MODEL.KEYFIXED-01, FRE-MODEL.DANGLING-02,
    FRE-MODEL.MEETABLE-02, FRE-MODEL.TYPEINUSE-02, FRE-CONFLICT.HUMAN-01 and
    HLR-INTEROP.LOSSES-02.
  - WHEN for events: FRE-MODEL.UNDONE-02 and FRE-IMPACT.REMOVAL-02.
  - Each has a single "shall".
  - FRE-INTEROP.EXTVERSION-02 lists two kinds of breach of one rule, so it still states a single
    obligation.
- **Parents:** FRE-CONFLICT.HUMAN-01 derives from two high-level requirements, and its rationale
  explains each (G7). The other new requirement, FRE-MODEL.KEYFIXED-01, has one parent.
- **Titles:** all fit the diagram cards. The longest new one is "References to existing
  artifacts", at 32 characters.
- **Use cases:** each rewritten one still meets the expectations that its high-level
  requirements declare. A flow that moved out of a main flow became an alternative flow, not a
  deletion.
- **Build:**
  - no warning, no unknown macro and no overfull box;
  - 582 artifacts;
  - the only unmet obligations are those for implementations;
  - no reference points to a missing or superseded identifier.

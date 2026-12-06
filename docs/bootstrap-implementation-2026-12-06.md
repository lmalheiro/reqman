# Initial implementation, evaluated against the bootstrap release — 2026-12-06

This is a first implementation of reqman. Every requirement was treated as approved, and some
restrictions were loosened so that the bootstrap objective could be approached end to end.
Its purpose is to evaluate the path the specification takes, not to ship.

**In short.**
- **What it is.** A Rust workspace of 8 crates and about 9,000 lines, with 34 tests. It builds
  the `reqman` program, which already carries the requirements-as-code loop on a workstation
  and in continuous integration.
- **Use case UC-SCOPE.BOOTSTRAP-02, steps 1 and 2.** These work. `reqman import` takes this
  specification over from LaTeX into Markdown files, in `spec/`. reqman's checks of the result
  agree with the LaTeX toolchain's tracing report: 152 unmet obligations, no unaccounted
  artifact, no orphan.
- **Steps 4 to 6** work in their command-line form: implementation by agents, checks in
  continuous integration, impact and review, publishing.
- **Step 3** does not work yet. Writing artifacts in the desktop client needs the client, and
  this release has neither the service nor the clients.
- **The bootstrap list.** Of its 46 high-level requirements, 25 are met as far as the tests show,
  15 in part, and 6 not yet. Every artifact keeps its status `draft`.

## What runs today

All figures are for this specification (582 artifacts), with a release build, on this
workstation.

| Capability | Command | Requirements | Figure |
| --- | --- | --- | --- |
| Import from `reqman.sty`, with a comparison against the predecessor's export | `reqman import … --compare` | HLR-INTEROP.IMPORT-01, HLR-INTEROP.LOSSES-02 | 0.17 s; 582 artifacts, 124 sections; 4 constructs kept as LaTeX |
| The checks: coverage, the plan, unaccounted artifacts, orphans, open items, 25 default rules | `reqman check` | HLR-CHECK.COVERAGE-01, HLR-CHECK.UNACCOUNTED-01, HLR-CHECK.STRUCTURE-01, HLR-CHECK.RULES-01 | 0.06 s, the scan of the repository included |
| The check of a change: base against head, the breaches it brings in, SARIF, an exit status | `reqman check --base origin/main` | HLR-CHECK.CI-01, FRE-INTEROP.EXTVERSION-02, FRE-CONFLICT.HUMAN-01 | the CI workflow runs it on each pull request |
| Next versions and reference updates in a working copy | `reqman fix` | HLR-IMPACT.REFERENCES-01, FRE-INTEROP.FIXUP-01 | |
| Citations in code, in any language: markers, test names, mentions; stale, deprecated and unknown citations | `reqman citations` | HLR-CODE.TRACE-01, HLR-CODE.CITATIONS-01 | 42 markers in reqman's own code |
| Impact, with a shortest chain to each dependent and its citations | `reqman impact` | HLR-IMPACT.ANALYSIS-01, HLR-IMPACT.SOURCE-01 | |
| Suspect marks, derived from the main line; reviews; an agent's review waiting for approval | `reqman suspects`, `review`, `approve` | HLR-IMPACT.SUSPECT-01 | |
| History and word differences, read from the main line | `reqman history`, `diff` | HLR-MODEL.HISTORY-01 | |
| Context for agents: paged Markdown, expectations, up or down the chain | `reqman show` | HLR-AGENT.CONTEXT-01 | |
| An MCP server with 11 tools, on standard input and output | `reqman mcp` | HLR-AGENT.ACCESS-01 | |
| The authoring rules, each with an example of a breach and of its fix | `reqman rules` | HLR-AGENT.GUIDANCE-01 | |
| An account of a change, artifact by artifact | `reqman digest --base …` | HLR-COLLAB.DIGEST-01 (Open Question 7) | |
| One HTML document, with an SVG diagram per artifact and the traceability report; a PDF if a Chromium is installed | `reqman publish` | HLR-VIEW.DOCUMENT-01 | 0.13 s; 2.5 MB |

`reqman-core` builds for `wasm32-unknown-unknown`, as SDS-ARCH.CRATES-01 requires. It is the
foundation that ADR-ARCH.CLIENTS-01 assumes for the clients.

The tests cover the workflow end to end. They run against git repositories built for each test:
- a change altered without its version fails its check, and passes after `reqman fix`;
- a reference left at an earlier version fails;
- marks follow the main line, and reviews clear them;
- a stale citation in code fails;
- a renamed artifact, an edited record and an agent's conflict resolution each fail;
- a removed artifact that is still referenced fails;
- impact reaches the dependents and the code;
- an agent gets its context through MCP;
- this specification imports.

## The bootstrap list, requirement by requirement

"Met" means that the behaviour exists and that a test or a check shows it. Nothing is accepted.

| HLR | State | Notes |
| --- | --- | --- |
| HLR-SCOPE.RAC-01 | In part | The loop works on a workstation and in CI: the specification as files, checks of each change, citations, agents' access, the digest. The service and clients are missing. |
| HLR-MODEL.ARTIFACT-01 | Met | |
| HLR-MODEL.IDENTIFIER-01 | Met | The grammar of FRE-MODEL.GRAMMAR-02; FRE-MODEL.KEYFIXED-01 through git's rename detection |
| HLR-MODEL.TYPES-01 | Met | Types and their roles in `reqman.toml` |
| HLR-MODEL.RELATIONS-01 | Met | |
| HLR-MODEL.COVERAGE-01 | Met | |
| HLR-MODEL.VERSION-01 | Met | Versions are enforced in CI and written by `reqman fix` |
| HLR-MODEL.HISTORY-01 | Met | On the main line |
| HLR-MODEL.NARRATIVE-01 | Met | |
| HLR-EDIT.STRUCTURED-01 | Not yet | No client; the files are edited as text |
| HLR-EDIT.VALIDATE-01 | In part | Validation on `reqman check`, not while typing |
| HLR-EDIT.RICH-01 | In part | Tables are rendered; mathematics and Mermaid are kept, but not drawn |
| HLR-CHECK.COVERAGE-01 | Met | |
| HLR-CHECK.UNACCOUNTED-01 | Met | |
| HLR-CHECK.STRUCTURE-01 | Met | Roles, cycles, copies, orphans |
| HLR-CHECK.RULES-01 | In part | Rules are turned on and off and made blocking in `reqman.toml`; the roles allowed per relationship kind cannot be set yet |
| HLR-CHECK.CI-01 | Met | `check --base`, SARIF, `.github/workflows/reqman.yml` |
| HLR-IMPACT.ANALYSIS-01 | Met | |
| HLR-IMPACT.SOURCE-01 | Met | |
| HLR-IMPACT.SUSPECT-01 | Met | |
| HLR-IMPACT.REFERENCES-01 | Met | |
| HLR-CONFLICT.RECORD-01 | In part | Conflict relationships, and the human-only rule in CI; open conflicts are not yet derived from records |
| HLR-VIEW.GRAPH-01 | Not yet | No client; only the per-artifact SVG of the document |
| HLR-VIEW.SEARCH-01 | In part | Command and MCP tool |
| HLR-VIEW.FOCUS-01 | In part | `show --depth --direction` |
| HLR-VIEW.DOMAIN-01 | In part | `overview`, as text |
| HLR-VIEW.DOCUMENT-01 | In part | HTML; the PDF needs a Chromium (none here); MathJax and Mermaid are not run |
| HLR-CODE.TRACE-01 | Met | |
| HLR-CODE.CITATIONS-01 | Met | |
| HLR-TEST.API-01 | Not yet | No API to test |
| HLR-TEST.GUI-01 | Not yet | No client to test |
| HLR-TEST.ACCEPT-01 | In part | The end-to-end tests follow the use-case flows through the program; they are Rust tests, not Cucumber scenarios |
| HLR-AGENT.ACCESS-01 | In part | Command-line program and MCP server; no HTTP API |
| HLR-AGENT.CONTEXT-01 | Met | |
| HLR-AGENT.PROVENANCE-01 | In part | Co-authors are read from commits; there are no credentials, because there is no service |
| HLR-AGENT.GUIDANCE-01 | Met | Writing rules included (Open Question 7) |
| HLR-COLLAB.CHANGESET-01 | In part | A change set is a commit of the main line, as the bootstrap design says; the service's own change sets are missing |
| HLR-INTEROP.VCS-01 | Met | |
| HLR-INTEROP.EXTERNAL-01 | Met | |
| HLR-INTEROP.IMPORT-01 | Met | Its checks agree with the predecessor's |
| HLR-INTEROP.LOSSES-02 | Met | The context diagram, the overview diagram and two generated tables are kept as LaTeX, and reported |
| HLR-ARCH.TIERS-01 | Not yet | No service |
| HLR-ARCH.DESKTOP-01 | Not yet | |
| HLR-ARCH.DEBIAN-01 | In part | Builds and runs on Debian 13; there is no package yet |
| HLR-ARCH.ONECODE-01 | In part | The core builds for WebAssembly; there is no front end yet |
| HLR-ARCH.RUST-01 | Met | |

## Restrictions loosened

Each item below departs from the design. The second half of each item says what it takes to
return to the design.

1. **No service, store or HTTP API.** The commands and the MCP server call a shared library,
   `reqman-ops`, which calls the core. In the design, both reach the operations through the
   service's API, from which they are generated (ADR-AGENT.PROTOCOL-01,
   SDS-AGENT.SURFACES-01).
   - Returning to the design: the operations are already gathered in one crate, so the API can
     wrap them.
2. **No client.** The Tauri shell needs `libwebkit2gtk-4.1-dev`, which this workstation lacks,
   and the Leptos front end needs its build tools. The prototype that ADR-ARCH.CLIENTS-01 calls
   for is the largest piece of work left.
3. **The `git` program instead of a library.** `reqman-git` runs git and parses its output.
   - Returning to the design: replace `reqman-git` behind the same interface.
4. **No published schemas.** Front matter is validated by typed parsing that refuses unknown
   keys, instead of the JSON Schemas of SDS-INTEROP.LAYOUT-01.
5. **Publishing renders HTML only.** It runs neither MathJax nor Mermaid, and prints the PDF
   only when a Chromium is installed. The document is self-contained, with SVG diagrams of its
   own.
6. **Records cover reviews, approvals and conflict decisions only.** Findings and threads are
   left for later.
7. **Two requirements of Open Question 7 are treated as approved.** The writing rules
   (HLR-CHECK.QUALITY-01) and the digest (HLR-COLLAB.DIGEST-01) are implemented, because two
   listed requirements rely on them. Approval through the code host (HLR-AGENT.APPROVAL-01) is
   not implemented: it needs the host's API and a token.
8. **LaTeX stays the master copy.** `spec/` is generated from the LaTeX sources, and CLAUDE.md
   gives the command that regenerates it.

## What implementing taught about the specification

None of these points has been applied to the specification. Each is a candidate for the next
revision.

1. **Mentions in code are noisy.** reqman's own tests and rule examples hold identifiers that
   name no artifact. The project had to exclude `crates/*/tests/data/`, and the examples had to
   use undeclared prefixes.
   - Suggestion: count only comments, markers and test names in code files, and any occurrence
     in documentation (ADR-CODE.CITATIONS-02).
2. **A review must name the alteration it answers, and nothing says how.** This release names it
   by the altered artifact at the version the alteration produced, or at its last version when
   the artifact was removed. A deprecation that changes no version has no name of its own.
   - Concerns FRE-IMPACT.REVIEWREC-01 and ADR-MODEL.RECORDS-01.
3. **Suspect marks replay the main line on every run.** In the bootstrap release there is no
   store to hold the index. The cost grows with the history, and the CI check pays it twice
   (base and head).
   - Suggestion: a cache keyed by commit, as FDS-CHECK.CICHECK-02 already keeps for the base's
     state.
4. **Generated views import as losses.** The predecessor generates the stereotypes table, the
   overview diagram and the tracing report, and reqman can generate all three. Yet the format
   has no way to place a generated view in a section.
   - Suggestion: a fenced block that names a view, which the documents and the clients render.
5. **The layout does not say how a section's file is named.** The import uses the slug of the
   title, prefixed by its parents'.
   - Concerns SDS-INTEROP.LAYOUT-01.
6. **FRE-MODEL.KEYFIXED-01 is weak in the bootstrap release.** Only git's rename detection sees
   a rename. A rename with heavy edits looks like a removal and an addition; FRE-MODEL.DANGLING-02
   still catches the references it leaves.
7. **`reqman fix` rewrites the whole file of an artifact it versions.** FRE-INTEROP.STABLE-01
   asks that only the changed lines change, which needs an editor that preserves YAML lines.
8. **No requirement says which rules block by default**, beyond the three of the assumed
   answers. This release chose as follows:
   - blocking: the format, model, history, structure, record and conflict rules, and stale or
     deprecated citations;
   - not blocking: coverage, orphans, writing rules and unknown citations.

   This deserves a table in SDS-CHECK.REGISTRY-02, or an Open Question.
9. **The writing rules find no breach in this specification.** The audits' style holds, and the
   EARS check, which reads only keywords and their order, is shallow.
10. **A newer reqman refuses a project that pins an older release** (FDS-CHECK.CICHECK-02, step
    1). Without HLR-SCOPE.MIGRATE-01, the bootstrap release has no way to move a project
    forward.

## Coverage of the specification by the code

The code carries 42 implementation markers, which both the LaTeX toolchain and reqman read.
- They meet 26 of the 178 obligations to be satisfied by an implementation. 152 remain unmet,
  and both tools agree on that figure.
- Designs met in full or in part:
  - SDS-MODEL.CORE-01, SDS-ARCH.CRATES-01, SDS-INTEROP.LAYOUT-01, SDS-INTEROP.PROJECTFILE-01;
  - SDS-CHECK.REGISTRY-02, SDS-CHECK.DIAGNOSTIC-01, SDS-AGENT.SURFACES-01, SDS-VIEW.DOCUMENT-01;
  - FDS-CHECK.PIPELINE-02, FDS-CHECK.CICHECK-02, FDS-CODE.SCAN-02;
  - FDS-IMPACT.TRAVERSE-01, FDS-IMPACT.MARKS-01, FDS-IMPACT.GENERATE-01;
  - FDS-MODEL.OPENITEMS-02, FDS-AGENT.CONTEXT-01, FDS-INTEROP.IMPORT-02, FDS-INTEROP.MAINLINE-02,
    FDS-VIEW.PUBLISH-01;
  - ADR-CODE.CITATIONS-02, ADR-AGENT.PROTOCOL-01.
- Test cases implemented: TC-MODEL.IDENT-02, TC-MODEL.RELATIONS-02, TC-CHECK.CICHECK-02,
  TC-INTEROP.OUTSIDE-02, TC-IMPACT.MARKS-02, TC-IMPACT.TRAVERSE-02 and TC-INTEROP.LATEX-02.
- A marker's note starts with `partial:` where the code covers part of its target. The
  predecessor's tracing report counts the target as met all the same, so read the notes.

## Next steps, in a suggested order

1. **Decide which copy is the master.** Either `spec/` becomes it, completing the takeover of
   UC-SCOPE.BOOTSTRAP-02 and retiring the LaTeX sources, or both stay and `spec/` is
   regenerated after each change.
2. **Build the client prototype of ADR-ARCH.CLIENTS-01.** It needs the figures *G* and *F* of
   Open Question 5 to pass or fail.
3. **Build the service on the workstation** (SDS-ARCH.WORKSTATION-02): an HTTP API over the
   operations of `reqman-ops`, with SQLite for the index of marks and citations.
4. **Fill the remaining gaps:**
   - open conflicts and findings as records;
   - configurable role settings;
   - approval through the code host;
   - packaging for Debian 13.

## How to try it

```bash
cargo build --release && cargo test
./target/release/reqman check
./target/release/reqman show HLR-SCOPE.BOOTSTRAP-01 --depth 1 --direction down
./target/release/reqman impact HLR-MODEL.IDENTIFIER-01 --depth 2
./target/release/reqman publish --out target/specification.html
```

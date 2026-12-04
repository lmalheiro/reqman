# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this repository is

`reqman` is a requirements-management toolchain built on LaTeX. Requirements are written as
`requirement` environments in `.tex` files. The model is inspired by SysML requirement diagrams.
The repository has three parts:

- `docs/tools/`: the toolchain. `reqman.sty` is the LaTeX package. `reqman-report.py` is the
  post-processor. `reqman-html.py` renders an HTML reading copy.
  `sysml-requirement-diagram-reference.md` is a summary of the SysML standard.
- `docs/requirements-manager-tool.tex`: this project's own specification (of reqman itself), built
  with the toolchain. The main file holds the preamble, the `\reqmantype` declarations and the chapter
  list. Each written chapter is a separate `requirements-manager-tool-<part>.tex` file: `intro`,
  `context`, `hlr` (the high-level requirements, one `\section` per domain), `refinement` (the
  High-Level Refinement: the use cases, then the functional requirements, one `\section` per
  domain), `detailed` (the Detailed Refinement: the foundational architecture decisions, then the
  other ADRs by domain, then the base requirements, REQ), `design` (the Structural and
  Functional Design: the SDS and FDS that satisfy the ADRs and REQs, by area) and `testcases`
  (the Test Case Specifications: the TCs that verify the UCs, FREs, REQs, SDS and FDS, one
  `\section` per domain), then the appendices. `brief` maps each item of the stakeholder brief,
  and each answer to an open question, to the HLRs answering it. `rac` (requirements as code:
  the practice reqman's goal, HLR-SCOPE.RAC-01, builds on), `reqif`, `oslc`, `clients`, `tla`
  (TLA+ and tla-diagram) and `aeneas` (Charon and Aeneas) are background studies for the goal
  and for the ADRs: they inform and decide nothing. `PROMPT.md` is the stakeholder brief the
  spec answers; the Introduction's Open Questions hold what the stakeholder has not settled yet.
- `skills/`: three Claude skills (`req-writing`, `req-checking`, `reqman-context`). They are meant to
  be installed into a consuming project's `.claude/skills/`. Their text therefore uses paths like
  `./.claude/skills/reqman-context/...`, and its examples come from `durable-cache`. In this repository
  the scripts are under `skills/`.

The toolchain was extracted from the `durable-cache` project. It is now project-neutral: nothing in
`docs/tools/`, `docs/latexmkrc` or `skills/` names a particular project. The exceptions are the SPDX
copyright headers of the Python scripts, and examples in the skills' worked examples.

## Commands

Dependencies are `latexmk` and `pdflatex` (TeX Live, plus `pgf-umlsd` from texlive-pictures),
Graphviz `dot`, and `python3` with `jinja2`. There are no tests, no linter, and no package manifest.

```bash
# Build the PDF. Run from docs/. latexmk reruns pdflatex and the post-processor until the output is stable.
cd docs && latexmk -pdf requirements-manager-tool

# Clean. -c keeps the PDF and <jobname>-requirements.json; -C also deletes those two.
cd docs && latexmk -c requirements-manager-tool

# Run the post-processor alone. It needs the CSVs from an earlier pdflatex pass.
# The second argument must match $build_dir in latexmkrc.
cd docs && python3 tools/reqman-report.py requirements-manager-tool build

# Build the HTML reading copy (run after a build). --jobname is needed only when docs/ holds several specs.
python3 docs/tools/reqman-html.py -o /path/out.html

# Query requirements from the JSON export. Run from the repository root.
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool <ID> [--depth N] [--direction up|down]
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool --search TERM
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool --overview
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool --ripple <ID>
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool --changed <git-rev>  # needs a git repo
```

To check a change to the toolchain, rebuild the PDF. Then read the `reqman-report:` lines in the
output (warnings, unknown macros, and counts) and query the JSON export. latexmk does not track
`reqman-report.py` itself. After editing that script, run
`rm docs/build/<job>-report.done && latexmk -g -pdf <job>` from `docs/`; otherwise the old output
stays. To check layout, render pages with `pdftoppm -f N -l N -png`.

## Build pipeline (spans reqman.sty, latexmkrc and reqman-report.py)

1. **pdflatex pass.** The `reqman.sty` macros write CSVs into `docs/build/`: `artifacts`, `links`,
   `coverage`, `partial-diagrams`, `types` and `reqtypes-vocab`. The `requirement` environment takes
   its body with `+b` and writes it verbatim (`\detokenize`) to `build/<job>-reqbody-<ID>.tex`.
2. **Post-processor.** `docs/latexmkrc` overrides `$pdflatex` with a shell wrapper. After each pass,
   the wrapper runs `reqman-report.py <job> build`, but only when the main `.tex` file, a CSV, or
   `<job>-externals.csv` is newer than `build/<job>-report.done`. The post-processor writes these
   files into `build/`:
   - the tracing report
   - `reqtables-*` and `coverage-*` fragments
   - DOT files, which go through `dot -Tplain` to become TikZ diagrams

   It writes three JSON files to `docs/`, beside the PDF instead of in `build/`:
   `<job>-requirements.json`, `<job>-types.json` and `<job>-pending-coverage.json`.
3. **Next pdflatex pass.** This pass `\input`s the fragments. Because of `-recorder`, the `.fls` file
   lists them, so latexmk notices when they change and reruns (`$max_repeat = 5`).
4. **Consumers of the JSON.** `reqman-context.py` (for agents) and `reqman-html.py` read
   `<job>-requirements.json`. Its schema is the contract between the scripts. If you change the
   schema in `generate_requirements_json()`, update both readers. `reqman-html.py` loads
   `reqman-report.py` through importlib to reuse `strip_latex`, so the HTML and the JSON share one
   LaTeX-to-Markdown dialect.

These rules are easy to break:

- The build directory name (`build`) is set in three places, and they must match:
  `$build_dir` in `latexmkrc`, `\reqmanoutdir{build}` in the `.tex` file, and the second argument
  to `reqman-report.py`.
- `latexmkrc` adds `docs/tools/` to `TEXINPUTS`, so `\usepackage{reqman}` resolves from there.
- Fragments that `reqman-report.py` generates are `\input` where `@` is not a letter. They must call
  `\reqbreakid`, never `\reqman@breakid`.
- The Jinja2 templates in `reqman-report.py` use custom delimiters so that LaTeX braces don't clash:
  `(( ))` for variables, `(% %)` for blocks and `(# #)` for comments. They also use
  `StrictUndefined`.
- `strip_latex`/`_process_macros` convert only a known set of macros. Unknown macros are unwrapped
  and logged. Requirement bodies must not contain `\verb` or verbatim content.
- `reqman-html.py` renders only chapters whose content comes from an `\input` that follows their
  `\chapter{...}` line (a `\label` between the two is fine). Text written directly under a
  `\chapter` is skipped. It drops figures and keeps only `tabular`, `tabularx` and `xltabular`
  tables. For cross-references in prose, write `\hyperref[label]{words}`, not `Table~\ref{label}`:
  the HTML copy and the JSON export would print a raw `\ref` label.
- The post-processor scans for implementation (IMP) markers. It walks `.rs` files under the
  repository root (two levels above `docs/tools/`) and matches whole-line comments of the form
  `// IMP-<SLUG>-NN: <relation> <TARGET-ID> [note]`. It adds those links to the rows from the
  hand-written `docs/<job>-externals.csv`. Link URLs come from `REQMAN_SOURCE_URL`, a template with
  `{path}` and `{line}`, or `file` for local links. When it is unset, `source_template()` derives the
  template from the `origin` remote (GitHub or GitLab only) at `REQMAN_SOURCE_REF`, which defaults to
  the current branch. Otherwise it falls back to `file`.
- To cite source code inside a specification, use `\srcref{path}{line}{display}` (in `reqman.sty`).
  Its URL prefix is set once with `\reqmansourcebase{...}`.
- Do not hand-edit anything in `docs/build/`, or the `.aux`, `.log`, `.fls` and `.pdf` files.
  The build regenerates all of them. Git ignores them, and also the PDF, the HTML copy and the JSON
  exports, so you must build before you can query a fresh checkout.

## Requirement model (enforced or checked by the tooling)

- Syntax: `\begin{requirement}{ID}[status][stereotype]{Title} ... \end{requirement}`. Inside the
  body, `\reqid` and `\reqdesc` expand to the ID and the title. Always give the stereotype: without
  one, the artifact is recorded as a plain `requirement`, not as its type's stereotype.
- IDs take the form `TYPE-SUBID-VERSION` and must contain exactly two hyphens; `reqman.sty` stops
  with an error otherwise. SUBID may contain dots. The domain is the part of SUBID before the first
  dot.
- When a requirement's text changes, including its title, VERSION goes up by one per pull request,
  and every reference follows the new ID. A change of status alone does not count.
- Each type prefix must be declared in the main `.tex` file with
  `\reqmantype{PREFIX}{stereotype}{Description}[terminal]`. This spec declares HLR, UC, REQ, FRE,
  ADR, SDS, FDS, TC (terminal) and IMP (terminal). The tracing report flags undeclared prefixes.
- Relationships are written inside the source artifact and point at the target:
  `\deriveReqt`, `\refine`, `\satisfy`, `\verify`, `\trace`, `\copies` and `\conflictsWith`.
- Every non-terminal artifact must declare coverage obligations with `\reqcover{rel}{PREFIX}` or
  `\reqexpect{rel}{FULL-ID}{note}`, or opt out with `\reqterminal[reason]`. Otherwise it is listed
  as "unaccounted". The `rel` argument must exactly match one of the relationship names above.
  Otherwise no link can ever meet the obligation.
- Titles render in fixed-width diagram cards with no wrapping. Keep them under about 36 characters.

Before you write or review a requirement, load the `req-writing` or `req-checking` skill. They hold
the EARS and INCOSE rules, the direction rules for relationships, and the reporting format. To read
a requirement, query it with `reqman-context.py` instead of grepping the `.tex` files.

# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this repository is

`reqman` is a requirements-management tool. Its predecessor is a toolchain built on LaTeX:
requirements are written as `requirement` environments in `.tex` files. The model is inspired by
SysML requirement diagrams. reqman keeps that format. The LaTeX sources of a specification are its
only master: reqman reads them as data, without running TeX, and edits them in place
(ADR-INTEROP.FORMAT-03, ADR-EDIT.INPLACE-01). The repository has six parts:

- `docs/tools/`: the toolchain. `reqman.sty` is the LaTeX package. `reqman-report.py` is the
  post-processor. `reqman-html.py` renders an HTML reading copy. `reqman-uml.sty` draws source code
  in UML.
  `sysml-requirement-diagram-reference.md` is a summary of the SysML standard.
- `docs/requirements-manager-tool.tex`: this project's own specification (of reqman itself), built
  with the toolchain. The main file holds the preamble, the `\reqmantype` declarations and the chapter
  list. Each written chapter is a separate `requirements-manager-tool-<part>.tex` file: `intro`,
  `context`, `hlr` (the high-level requirements, one `\section` per domain), `refinement` (the
  High-Level Refinement: the use cases, then the functional requirements, one `\section` per
  domain), `detailed` (the Detailed Refinement: the foundational architecture decisions, then the
  other ADRs by domain, then the base requirements, REQ), `design` (the Structural and
  Functional Design: the SDS and FDS that satisfy the ADRs and REQs, by area), `built` (As Built:
  the workspace as it stands, in UML; it holds no artifacts) and `testcases` (the Test Case
  Specifications: the TCs that verify the UCs, FREs, REQs, SDS and FDS, one `\section` per
  domain), then the appendices. `brief` maps each item of the stakeholder brief,
  and each answer to an open question, to the HLRs answering it. `rac` (requirements as code:
  the practice reqman's goal, HLR-SCOPE.RAC-01, builds on), `reqif`, `oslc`, `clients`, `tla`
  (TLA+ and tla-diagram), `aeneas` (Charon and Aeneas) and `skills` (skills for coding agents) are
  background studies for the goal and for the ADRs: they inform and decide nothing. The
  Introduction's Open Questions hold what the stakeholder has not settled yet.
- `crates/`: the initial implementation of reqman itself, a Rust workspace (see "The Rust
  implementation" below). `docs/bootstrap-implementation-2026-12-06.md` evaluates it against the
  bootstrap release. It includes `reqman-editor`, which edits the LaTeX sources of the
  specification beside a graph of its artifacts (see "The editor" below), and `reqman-desktop`,
  which shows that editor in a window of its own. `packaging/` and `.github/workflows/release.yml`
  make the packages for Debian, Ubuntu and Windows, with the licences of what
  they hold (see "The packages" below).
- `docs/template/` and `docs/help/`: the specification that reqman starts in an empty directory,
  with its sample, and the pages of the help that the editor shows. `reqman-editor` takes both in
  when it is built. `docs/skills/`: the skills for coding agents that `reqman skills` installs in a
  project, by the release that brought them, which `reqman-ops` takes in.
- `spec/`: a copy of this specification in Markdown, which `reqman import` writes, and the project
  file, `reqman.toml`, which holds for the LaTeX sources too. The commands and the MCP server read the
  sources themselves, and the copy only where `--spec spec` names it, or where they start in it.
  Regenerate it after a change to the sources (command below), and never edit it. With `--force` the
  import also takes away the files of artifacts and sections that the sources no longer hold, such as a
  renamed artifact's old file.
- `skills/`: three Claude skills (`req-writing`, `req-checking`, `reqman-context`) for the toolchain
  alone, which read its JSON export. They are meant to be copied into a consuming project's
  `.claude/skills/`. Their text therefore uses paths like
  `./.claude/skills/reqman-context/...`, and its examples come from `durable-cache`. In this repository
  the scripts are under `skills/`.

The toolchain was extracted from the `durable-cache` project. It is now project-neutral: nothing in
`docs/tools/`, `docs/latexmkrc` or `skills/` names a particular project. The exceptions are the SPDX
copyright headers of the Python scripts, and examples in the skills' worked examples.

## Commands

Dependencies are `latexmk` and `pdflatex` (TeX Live, plus `pgf-umlsd` from texlive-pictures),
Graphviz `dot`, and `python3` with `jinja2`; for the Rust implementation, the toolchain that
`rust-toolchain.toml` pins, and `git`; for `reqman-desktop` on Linux, `libwebkit2gtk-4.1-dev`;
`npm` only to bundle CodeMirror again. The LaTeX toolchain has
no tests; the Rust workspace has `cargo test`.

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

# The Rust implementation. Run from the repository root.
cargo build --release && cargo test
cargo test -p reqman-cli --test workflow suspects   # one test, by a part of its name
cargo test -p reqman-code --test as_built   # the chapter "As Built" against the code
cargo build -p reqman-core --target wasm32-unknown-unknown   # the core must stay WebAssembly-clean

# The desktop client, which default-members leaves out: it needs WebKitGTK's development files.
cargo run -p reqman-desktop -- docs/requirements-manager-tool.tex   # or no path: its window asks
cargo check -p reqman-desktop --target x86_64-pc-windows-gnu      # its code for Windows, from Linux
packaging/debian/build.sh            # target/debian/reqman_VERSION_ARCH.deb; CARGO_TARGET_DIR is honoured
python3 packaging/licenses.py target/licences    # what every package says of the libraries compiled in

# Regenerate spec/ from the LaTeX sources, and compare its checks with the LaTeX export.
# Rebuild the PDF first, so that the export sees the code's current markers.
./target/release/reqman import docs/requirements-manager-tool.tex --out spec --force \
  --project-id 01KBQ7REQMAN0SPEC000000000 --exclude skills/ --exclude 'crates/*/tests/data/' \
  --agent noreply@anthropic.com --link 'https://github.com/lmalheiro/reqman/blob/{revision}/{path}#L{line}' \
  --compare docs/requirements-manager-tool-requirements.json

# reqman's own commands, on the LaTeX sources (found from the current directory, or --spec PATH).
./target/release/reqman check                    # or --base origin/main, as CI does
./target/release/reqman fix --dry-run            # the versions and references that an edit by hand lacks
./target/release/reqman show FRE-MODEL.GRAMMAR-02 --depth 1
./target/release/reqman impact HLR-MODEL.IDENTIFIER-01 --depth 2
./target/release/reqman publish --out target/specification.html
./target/release/reqman skills                   # install, update: try them in another repository than this one

# The default rules in the skills, written anew after a change to a rule. The second run compares.
REQMAN_WRITE_RULES=1 cargo test -p reqman-cli --test skills rules && cargo test -p reqman-cli --test skills

# The editor, in the browser. It writes docs/*.tex: try a change to it on a copy of the repository.
cargo run --release -p reqman-editor               # or [PATH] [--port N] [--no-browser]
cargo run --release -p reqman-editor -- new DIR    # starts a specification in DIR/docs, then opens it
cargo run --release -p reqman-editor -- users --help    # who may sign in to a shared one (--share)
# The editor as on a system that does not hold LaTeX, such as Windows: it asks before it draws.
systemd-run --user --pty --same-dir -p 'SystemCallFilter=~landlock_create_ruleset' \
  -p SystemCallErrorNumber=ENOSYS "$PWD/target/debug/reqman-editor" PATH --no-browser
cargo test -p reqman-editor -p reqman-import -p reqman-ui -p reqman-layout
cargo test -p reqman-editor --lib -- help:: start::   # the help, the template and the inserted diagrams
cargo clippy -p reqman-ui --target wasm32-unknown-unknown   # src/page/ compiles for this target only
cargo fmt -p reqman-api -p reqman-desktop -p reqman-editor -p reqman-layout -p reqman-ui   # only these crates
cd crates/reqman-ui && leptosfmt src               # then the view! macros (cargo install leptosfmt)
cd crates/reqman-ui/codemirror && npm ci --ignore-scripts && npm run build   # after editing index.js
```

To check a change to the toolchain, rebuild the PDF. Then read the `reqman-report:` lines in the
output (warnings, unknown macros, and counts) and query the JSON export. latexmk does not track
`reqman-report.py` itself. After editing that script, run
`rm docs/build/<job>-report.done && latexmk -g -pdf <job>` from `docs/`; otherwise the old output
stays. To check layout, render pages with `pdftoppm -f N -l N -png`.

## The Rust implementation

The workspace follows SDS-ARCH.CRATES-02 where it can. Its `default-members` leave out
`reqman-desktop`, so a plain `cargo build` or `cargo test` needs no WebKitGTK; `--workspace`, as
CI runs it, takes it in. `reqman-core` holds the model and every
rule, and reads no files, opens no connections and reads no clock: callers pass file contents,
times and record identifiers in. It must keep building for `wasm32-unknown-unknown`. The other
crates are `reqman-import` (LaTeX to Markdown), `reqman-git` (runs the `git` program),
`reqman-code` (the citation scan), `reqman-publish` (HTML, and PDF through a Chromium if one is
installed), `reqman-ops` (the operations that both the commands and the MCP server call, and
`sources.rs`, through which the editor too finds, reads and writes a specification in LaTeX),
`reqman-mcp` and `reqman-cli` (the `reqman` binary). There is no service or store yet, and the editor
is the first client. `reqman-desktop` (FDS-ARCH.WINDOW-02) runs the editor's `Server` in its own
process and shows the page in a wry web view in a tao window: Tauri's crates, without the rest of
Tauri.

These rules are easy to break:

- Code that implements a design or a test case carries an implementation marker, a comment alone
  on its line: `// IMP-<SLUG>-NN: satisfy <TARGET-ID> [note]`. Both `reqman-report.py` and reqman's
  own scan read them, and they meet the `satisfy IMP` obligations. Write `partial:` in the note
  when the code covers part of the target, and keep IMP identifiers unique.
- reqman's citation scan reads every text file outside `docs/`, `skills/`, `spec/`,
  `crates/*/tests/data/` and any `.claude` or `.agents` directory. An identifier of a declared prefix
  (HLR, UC, REQ, FRE, ADR, SDS, FDS, TC) that names no artifact is reported. Test fixtures therefore
  use prefixes this specification does not declare (ABC, NEED, DES...), and test data with real-looking
  identifiers goes under `tests/data/`.
- When a cited artifact takes a new version, update the markers that cite it: a stale citation
  blocks `reqman check`.
- The chapter As Built (`docs/requirements-manager-tool-built.tex`) draws the workspace, and
  `crates/reqman-code/tests/as_built.rs` compares it with the code. A change of a member, a module,
  a dependency between crates or a function that a diagram names fails that test until the diagram
  follows. The test cannot see that a new type deserves a diagram, that a sequence takes its steps in
  another order, or that a sentence is no longer true: look at those yourself. The table at the start
  of the chapter gives the notation, and `docs/tools/reqman-uml.sty` the macros. Where a class has
  grown, look at its picture too: LaTeX refuses an arrow that passes beside its class, but not boxes
  that overlap.
- Start every other program through `reqman_git::programs::command` (or `find`), never
  `Command::new("name")`: an installation's own copies (`programs::CARRIED`, beside the
  executable) come first, and the program finds the others the same way (FDS-ARCH.PROGRAMS-02).
  On Windows, it also gives the program no window: `reqman-desktop` has no console to share, and the
  system would open one over it for each program. Nothing that runs `reqman-editor` shows that.
  The exceptions are the system's openers (`xdg-open`, `rundll32`).
- Read a repository only through `Repo` of `reqman-git`, or with a command that `reqman_git::reading`
  made (FDS-INTEROP.GITREAD-02): the settings and the hooks of a repository may be a stranger's, and
  they name programs that Git starts. Take one of Git's commands for scripts that only read, such as
  `rev-parse`, `ls-tree`, `cat-file --batch` or `rev-list`; never `log`, `show`, `status` or `diff`,
  nor any that compares the files with the index, which passes them through filters: `changes_here`
  compares them itself. Nor any that compares contents, such as `diff-tree -M`, which looks for the
  files' attributes in the working copy, through a link that stands there for a directory: `changes`
  compares two revisions itself, too. Nor any that goes through the directories, such as
  `ls-files --others`, which looks into each repository on its way: `Repo::working_files` goes through
  them, and asks Git what is tracked and what is ignored. `start.rs` alone runs Git with everything
  that the settings say, in a repository that it has just made. A new call goes into `read_all` of
  `crates/reqman-git/tests/foreign.rs`. `tests/prepared/` beside it makes a repository that names
  programs, for the tests of the commands and of the editor too. When the packages get a new version
  of Git, look in its release notes for new settings that name a program.
- A name that a project holds, such as an `\input`, a link or a path in a listing, may lead anywhere,
  and on Windows to another machine, as `//host/share/x` does: to look whether that exists is enough
  for the system to go there with the user's name (FDS-INTEROP.ELSEWHERE-01). It becomes a path through
  `reqman_git::within` alone, which reads it as words and follows its links within the project; before
  that, not even `exists()` or `metadata()`. One that the user gives goes through `reqman_git::real`,
  and one where a command writes through `reqman_git::destination`: a project may hold a link under the
  name that they are likely to give, such as `specification.html`. On Windows, `Survey` in `names.rs`
  looks through all that a repository names before Git runs there. It reads each file as Git does, byte
  by byte and without trimming, and refuses what Git could take for another name than reqman does: a
  guess that differs from Git's leaves the way open. It passes over no directory of `.git`: a branch
  may be a reference to `hooks/x`. To see where a program goes, trace it, and follow the links on each
  path that it asks for: the name of another machine shows in none that goes there through a link. When
  the packages get a new version of Git, look for a new way to name a file (a word before a path, a
  file like `commondir`). And write no new file under a name that can be foreseen, where a project may
  hold a link: `replace` in `reqman-ops/src/sources.rs` draws one at random.
- Canonicalize a path with `dunce::canonicalize`, never with std's, which `clippy.toml` forbids. On
  Windows, std's puts `\\?\` before the path: the user then reads it so, `starts_with` never finds
  in it the root that Git gives (`D:/...`), and a program that finds its files from its own path, as
  pdfTeX does, may not find them. A path as Git writes it (`docs/main.tex`, as `Session::main` is)
  keeps its `/` through `join`, and the user reads `D:\spec\docs/main.tex`: take the main file's
  path from `Session::main_path`.
- Which roles a relationship kind may connect is `RelKind::targets` in `model.rs`, and a project sets
  others in `reqman.toml`, under `[rules.roles.KIND]`. Ask `RulesConfig::allows`, which knows both.
  README.md and the two requirement skills repeat the default table.
- In `reqman.toml` every key is optional, and a `[[type]]` may hold a prefix and a role alone. The
  commands and the editor read it with the same `Config` (`reqman-ops/src/sources.rs`), which takes
  the nearest one above the main file, or else the shallowest of the repository. `reqman import
  --force` writes `spec/reqman.toml` again, so it keeps no rule set there by hand.
- A new rule goes into `RULES` (`reqman-core/src/rules.rs`) through `since("RELEASE", rule(...))`, with
  an example of a breach and of its fix in LaTeX. It stays off for a project whose `[rules] defaults`
  names an earlier release, until that names this one (SDS-CHECK.REGISTRY-02).
- The skills for agents are `docs/skills/RELEASE/*.md`, in the table `CARRIED` of
  `reqman-ops/src/skills.rs` (SDS-AGENT.SKILLS-01). An update tells by them what a project has changed,
  so the texts of a release that is out never change again. To change a skill after a release, copy the
  directory to one named after the version in `Cargo.toml`, name that release in each front matter, add
  it to `CARRIED`, and put the digest of the one before into `OUT` of `crates/reqman-ops/tests/skills.rs`,
  which fails until it is there. A release that changes nothing in them adds nothing. A skill serves every
  agent and every project: tests refuse the name of an agent or of a directory of skills, an identifier
  of a type that reqman's specification or the template declares, and a command that the program does not
  have. `rules.md` is what `reqman rules` prints for a new specification, so the texts in `RULES` name
  no artifact of ours either.
- The checks know a specification as Markdown and name each artifact by its file there.
  `Reading::settle` gives each diagnostic its file and line in the LaTeX sources, so a new operation
  passes its diagnostics through it before anybody reads them. `reqman fix` writes into the sources
  as the editor does: only the identifiers change. `crates/reqman-cli/tests/latex.rs` tries the
  commands on LaTeX, and `workflow.rs` on a copy in Markdown, both with the repository that
  `tests/fixture` makes.

### The editor

`reqman-editor` is a program with a local HTTP server (`server.rs`) over one open specification
(`session.rs`). Its page, `reqman-ui`, is Leptos compiled to WebAssembly. They exchange the types of
`reqman-api` as JSON. An edit goes this way: the page sends a draft; the session rewrites the LaTeX
source in memory (`reqman-import/src/source.rs`, or `narrative.rs` for a section's own text), imports
the result, runs the checks of
`reqman-core` on it and answers with the breaches, the next version and the references that follow;
saving writes the same texts to the files. `reqman-layout` computes the positions of the graph,
which the page draws on a canvas (`page/draw.rs`).

A drawing in a body is LaTeX, and LaTeX draws it (`reqman-editor/src/drawing.rs`): the main file's
preamble is dumped once into a format, each drawing is one `pdflatex` run from it on a page as large
as the drawing, `pdftocairo` makes the SVG, and SyncTeX gives the source line of each text in it. The
page (`reqman-ui/src/page/drawing.rs`) asks for a drawing by its source, keeps the answers, and shows
the picture in the text and large in the place of the graph.

The editor builds the PDF too (`reqman-editor/src/builds.rs`, FDS-VIEW.BUILD-01), without `latexmk`:
`session/order.rs` reads what a build takes of the specification, a thread runs `pdflatex` on a copy of
the sources until nothing changes for it to read, and after each pass `builds.py` runs reqman's own
`reqman-report.py`, with the markers of reqman's own scan. Drawings and builds share `bench.rs`, which
starts LaTeX and settles what it may read, and `log.rs`, which reads what LaTeX says of its work.

The user of the machine can share the editor (`--share`, FDS-TENANT.ENTRY-02): `access.rs` keeps the
users, their roles and the sessions, `http.rs` limits what a request may take, and a proxy of the
user's brings the TLS. The server listens on the loopback interface in any case.

- A specification in no Git repository is for reading alone (FDS-ARCH.NOREPO-02), and so is one whose
  base Git cannot read, as in a partial clone (`Session::lacking`): an edit would take no version.
  `Session::read_only` says why and what to do about it, every edit passes `writable` (in `ready`,
  after `refresh`, which finds a repository made since, as with `git init`), and `Index::writes`
  offers no edit while `Spec::read_only` is set. A new kind of edit must pass `ready` or `writable`
  too. Never advise `git init` where a `.git` lies already: it keeps the settings that are in there.
- A new specification comes from `docs/template/`, which `start.rs` takes in (FDS-EDIT.NEWSPEC-04,
  FDS-EDIT.SAMPLE-01) and the clients offer where `session::holds_none` finds no main file. `NAME`
  and `TITLE` are all that `start()` replaces in it. The rest is a specification as any other: the
  tests of `start.rs` open it, allow it no problem but the code that it lacks, draw its diagrams,
  build it, and delete its sample artifact by artifact. Its `latexmkrc` is Perl alone, so that it
  runs on Windows, and must do what `docs/latexmkrc` does. An identifier of the sample that stands
  outside `docs/`, such as in a test, is a citation of an unknown artifact: write it in parts there.
  `start()` writes nothing where one of its files exists, or a `.git` that is no repository, and
  commits only in a repository that it made, naming its files one by one, in reqman's name where Git
  knows nobody. Its main file loads
  only packages that both installers carry: give a new one a line in the `kpsewhich` lists of
  `release.yml`, whose steps also start a specification and build it with the installed programs.
  Its type descriptions keep the words before the colon that `infer_role` reads. A main file that
  declares no `\reqmantype` is refused, whether named or looked for (`declares_types`).
- One thread does all the waiting of the server (`http::serve`), so nothing there may block. The
  listener goes into it by value: on Windows a copy of it (`try_clone`) blocked, and the installed
  editor answered nobody. Linux shows nothing of such a fault, so the job for Windows of
  `release.yml` runs the tests there.
- Every request passes `Server::admit` (`server.rs`), which settles from its head alone who sends it
  and whether they may. A new request of the page goes into `Call::parse`, with its permission in
  `Call::takes`. The page offers an edit only where `Index::writes` allows it, and every other second
  it asks for the revision and the role (`api::Now`).
- What an author sends may be hostile. A field of a draft that becomes LaTeX is checked in `parts_of`
  (`session.rs`): a type, a status, a stereotype or a kind must be one that the specification knows.
  `markdown_to_html` shows HTML as text, but for the bare `<sup>` and `<sub>` that `\textsuperscript`
  and `\textsubscript` become, and follows links to web pages and mail addresses alone.
- A formula (`$…$`, `$$…$$` in the Markdown) is set by `reqman-core/src/math.rs`, which reads LaTeX's
  mathematics as TeX does (`10^38` is a power of 3, then an 8) and writes MathML Core
  (FDS-VIEW.FORMULA-01). What it does not know stays as written, and `Unknown` says why. No text of a
  formula reaches an attribute: give each new construct a case in `nothing_of_a_formula_becomes_markup`,
  and let every recursion go through `Reader::nested`, which stops at `DEEPEST`. `convert.rs` writes
  `\(…\)`, `\[…\]` and the display environments as dollars, and `math::text` gives the plain text.
- A shared page is not told where the files lie (`Spec::root` is empty): use `source_place` for a
  link to a source, and `Index::main_path` for the main file's path. The root comes as the user's
  machine writes it (`D:\...` on Windows), and the files as Git writes them: never join the two
  with a bare `/` where someone reads or opens the path. `Store::shelf_of` does, and must go on
  doing so: its key names where the browser keeps the drafts and the pins.
- `crates/reqman-editor/build.rs` builds the page: it runs cargo again for `reqman-ui`, into
  `target/ui`, and writes the bindings. `wasm-bindgen` and `wasm-bindgen-cli-support` must therefore be
  pinned to one version in `Cargo.toml`. With `REQMAN_UI_DIST=<dir>` the server reads the page's files
  from a directory instead.
- In `reqman-ui`, whatever needs no browser (the index, addresses, filters, scenes, new drafts) stays
  outside `src/page/`, so that its tests run natively. `src/page/` exists for `wasm32` only: a plain
  `cargo check` does not compile it.
- What the head of a card on the graph shows (identifier, status, one sign of the coverage), and on
  which line, is `Head::of` in `scene.rs`, which counts the room that `Artist::artifact`
  (`page/draw.rs`) takes for each part, and `card` there sizes the cards by the same widths: change
  them together. No card grows beyond `WIDE`: all the cards of a view share the widest one's width,
  so a single long one widens them all and the graph opens at a lower zoom.
- An edit changes only the lines it concerns, an unchanged draft writes nothing, and undoing gives the
  bytes back. `crates/reqman-import/tests/sources.rs` holds `source.rs` to this over the whole
  specification.
- In the session, every line of a text ends with `\n` alone (`source::unified`), and `sources::put`
  writes a file back with the ends that it has on the disk: Git for Windows checks files out with
  `\r\n`. A file that mixes the two keeps each. Never compare a text of the session with a file's
  bytes.
- The text that a section has of its own is edited too (FDS-EDIT.NARRATIVE-01), through the same
  `check` and `save` requests: `Draft::within` names the section, and the passage by its position, or
  the title. `arrange::sections` finds the passages (`narrative::Own`), and `session/narrative.rs`
  checks and saves them. No edit of a section may change the sections or the artifacts. A section's
  name follows its title, so whatever holds a name on the page, such as a pin, a draft or the address,
  must follow `Saved::renamed` in `Store::follow_titles`.
- The editor takes the types from the main file, and the role of each from `reqman.toml`, or else from
  the words before the colon of its description, or else from its stereotype (`infer_role` in
  `reqman-import/src/lib.rs`).
- An artifact's place is the end of a section's text, or before or after another artifact
  (`api::Place`). `reqman-import/src/arrange.rs` finds it in the files: `sections` reads the
  document from input to input, so a chapter whose sections are in a file of their own ends in that
  file, before the first of them. Only a chapter without such a file gets an artifact right under
  its `\chapter` in the main file, where the HTML copy passes over it. Never fall back to a section
  that nobody chose: without a place, an edit is refused at `Field::Place`.
- A move (`Session::arrange`) is an edit of its own, written at once: the artifact's lines and the
  comment right above them keep their bytes, and it keeps its version. In the outline (`outline.rs`) only
  a mouse drags, by pointer events; the Move dialog has the same for the keyboard and for fingers.
- The editor opens other projects' specifications too. What an edit adds follows their way of writing
  (`Layout` in `source.rs`), and nothing that their sources hold already may keep an edit from being
  saved (`stumbles` in `session.rs`): `source::lint` claims an error only for what it knows.
- Whether an edit makes a new version is the core's rule (`edits::versions`), counted from the
  merge base with the main branch. An update of a reference is no alteration, and neither is a rename.
- A renamed artifact keeps its earlier keys in the comment `% formerly KEY, ...` right under its
  header (`source::read_record`; `formerly:` in the Markdown), and `edits::earlier` pairs it with the
  base through them. `edits::altered` compares texts through `Renames`, so that the references that
  follow a rename alter nothing. A former key stays its artifact's (`model.former-taken`): look up a
  key that a user gives with `State::holder` or `State::current`, which know the former ones.
- The predecessor's file of external links, `<job>-externals.csv` beside the main file, is a part of
  the specification (FDS-INTEROP.EXTERNALS-01): the import keeps its text and rows in
  `State::externals`, the checks take each row's ends as references and count a row toward the
  obligations as a relationship of its kind from its source would, and the reader shows the rows
  beside their artifacts. An edit rewrites it with `format::follow_externals`, which changes the
  identifiers alone: a row from an artifact follows its new version, and one into it takes a new key
  but keeps the version that it names, as a citation in code does.
- Positions in texts are UTF-16 units in `reqman-api`, and bytes everywhere else.
- The source of a drawing is its name between the page and the server, so it must come out the same
  from the files and from a draft: `convert::drawings` and the Markdown both take it from
  `kept_source`, which drops comments, the indentation around it and the spaces at line ends, and
  keeps each line in its place. Errors, clicks and the cursor count lines in it.
- A `\ref` reads as a name, not as a number: the opening words of the caption, or the title, of what
  its label stands at (`reqman-import/src/label.rs`). The Markdown of the editor keeps the labels
  themselves (`Options::keep_labels`), so that a new caption alters no artifact that refers to it;
  `reqman-editor/src/text.rs` puts the names into the HTML and the plain text.
- A check's message names every artifact that has a part in the problem, by its full identifier: the
  page makes links of them (`Index::named`). Its `words` identify it, in fingerprints and from one
  draft to the next, so reword messages freely and leave `words` alone. An identifier in them stands
  apart by spaces: `check::brought_in`, which tells what a change or a draft brings in, finds the
  breaches of the base again under the versions and the keys that it gives. `Field::Relationship(i)` is
  the artifact's i-th relationship in the order of the source, and `Spot` says where a problem lies
  that shows apart from there.
- The n-th `pre.drawing` in a text's HTML is the n-th entry of `Checked::sketches`. What the
  toolchain's own macros show comes from the whole document. For `\reqoverviewdiagram`,
  `\reqdomaindiagram[width]{DOMAIN}{caption}` (FDS-VIEW.DOCDOMAIN-01) and `\localreqdiagram`,
  starred or not (FDS-EDIT.INSERT-01), the editor runs `reqman-report.py` on what the session holds
  (`overview.rs`, `overview.py`): its own copy, taken when it is built, because a program that comes
  with a specification must not run when someone reads that. The drawing's prologue sets
  `\reqmanfloatsfalse`, so that the parts of a diagram stand without the figure that the page cannot
  hold, and defines anew the macro that makes that figure in a `reqman.sty` of 0.2.0 or earlier,
  which a specification may hold. `text.rs` writes the table of `\includereqstereotypes`. The others
  (`\includetracingreport`, `\localreqdiagrams` and the like) stay code (`convert::drawable`).
- The diagrams that the text editor inserts are in `reqman-ui/src/snippets.rs`, and the longer ones in
  files beside it (FDS-EDIT.INSERT-01). A test of `start.rs` draws each with the packages of the
  template. An entry of the menu is offered only where the main file loads the package that it takes
  (`Spec::packages`).
- The help (FDS-EDIT.HELP-01) is `docs/help/*.md`, in the order of `PAGES` in `help.rs`. A block marked
  `latex` is an example, beside which the page shows what the document makes of it; a block marked
  `tex` is none. All the examples stand in one specification, made in memory: the template's sample,
  with a chapter for each. So no two may declare the same identifier, and each must pass the checks.
  `clients.md` lists the keys as `keys::GROUPS` does and names every entry of the menus, and
  `diagrams.md` every insertion: a test in `keys.rs` compares them, so a new key goes into both.
- A drawing is cut at the edges of its box. What only places it (`\makebox`, `\hspace`, the `center`
  of an `adjustbox`) is therefore taken off (`one_box` in `drawing.rs`): a wide one would stick out.
- Nothing of LaTeX's work stays in the project but a whole PDF: it runs in a temporary directory, without
  shell escape, and writes nowhere else (`openout_any`, REQ-INTEROP.SANDBOX-01). What it reads, the system
  alone settles: `openin_any` has no effect since TeX Live 2026, which the Windows installer carries, and
  pdfTeX's `\pdfobj file` never heeded it. On Linux, Landlock holds LaTeX to what `Bench::reach`
  lists (`confine.rs`), and a shared editor draws only where this works. A rule for a link opens what
  it leads to, so `visible` follows those alone that stay in the project. On Windows nothing holds it
  yet, so there the user answers for a specification first, as the help and the README tell
  (FDS-VIEW.CONSENT-01). It finds the project's files before the editor's own, whose names therefore
  start with `./`. A specification that holds no `reqman.sty` or `reqman-uml.sty` draws with the copies
  that `bench.rs` takes in with `include_str!` from `docs/tools/`, after the project's own packages
  on `TEXINPUTS`. A machine without LaTeX keeps everything else of the editor (`Drawing::Unable`), and
  one without Python, `jinja2` or `dot` every drawing but the overview. The tests that run these
  programs check nothing where one is missing, as on CI.
- Where the system does not hold LaTeX, `Bench::run` starts it only for a `Project` that is `trusted`,
  and answers `Cut::Asks` for any other. That is the only gate, so whatever else is to read a
  specification's LaTeX as a program must go through `run`. `Session::drawn_in` and `Session::order`
  trust nothing. `Server::trusted` asks the `Consent` (`consent.rs`) for each drawing and each build,
  from the list `trusted.toml`, which `data.rs` keeps beside `users.toml` in the user's data. A shared
  server has no `Consent`, and refuses `POST /api/allow` to everyone. `start()` puts what it wrote on
  the list. A test must never write that list of whoever runs it: give `Server::with` a `Consent::at` a
  file of the test's own, and take `Drawings::unheld()` to see on Linux what the user of Windows does.
- A build takes nothing from the project but its sources. LaTeX runs in the directory of the main file,
  from which the document names its files, but reads first from its own (`first` of a `Task`): the
  copies of the sources lie there, and an empty file for each that LaTeX writes for its next pass
  (`BACK`), or else it would find the one of an earlier build in the project. So a new kind of list
  needs its ending in `BACK`. What the post-processor writes goes to `FRAGMENTS`, a directory that no
  project has, to which `entry()` turns `\reqmanoutdir`. LaTeX halts at its first error, but for those
  that a later pass may be without (`may_pass`). The PDF tells no directory of the machine: LaTeX gets
  the packages by relative paths (`bench::from`), and a marker without a code host has no link.
- The page goes back and forth along the browser's own history (`places.rs`, FDS-VIEW.RETURN-01). Every
  change of the address goes through `Store::go` or `Store::replace`, which number the entry for the
  `Trail`, and the browser's `popstate` reaches `Store::follow_address`: a `pushState` anywhere else
  puts the page's arrows out of step with the browser's. The pins are kept as the drafts are, under the
  specification and the user (`Store::shelf_of`).
- A narrow window shows one part of the page at a time (`Part` in `store.rs`). Every action that opens
  something says which comes to the front, with `Store::bring`. The width is in `NARROW` there and in the
  media query of `assets/style.css`: change both.
- A type's colour follows the order of the `\reqmantype` declarations (`--t0` to `--t8` in
  `assets/style.css`, checked for colour-blind readers in that order). Text never takes it, and a mark
  always has a shape and a word beside its colour (FRE-VIEW.NOCOLOUR-01).
- The PDF in the menu of the project, whose state stands at the foot of the list, is the one beside the
  main file (`pdf.rs`, FDS-VIEW.DOWNLOAD-03), from a build of the editor's or the user's own. The editor
  never runs `latexmk`: that would run the project's own programs (REQ-VIEW.BUILDOWN-01). Whether the
  PDF is whole and as new as the files comes from its last line and from the files' times, goes out with
  every `Now` and `Spec`, as the stage of a build does, and raises no revision. The page fetches it with
  `net::file`: a link carries no header, and a key in an address would stay in the browser's history.
- The menu of the project (`Project` in `navigator.rs`, its entries from `Index::project`) opens, starts
  and closes specifications in the desktop client alone (FDS-EDIT.SWITCH-02). The page asks the window
  through the web view's `window.ipc` with an `api::Ask`, never the server: no request of the server may
  open a file that it names. The client takes a message only from the page on display, and one at a time
  (`Stage::takes` in `reqman-desktop`), and `Spec::desktop`, the list that `recent.rs` keeps, goes to the
  machine's own user alone (`Session::in_window`), never to somebody signed in.
- The skills for coding agents have a dialog there too (`Entry::Skills`, `page/skills.rs`, its words in
  `reqman-ui/src/skills.rs`, FDS-AGENT.SKILLINSTALL-01). What an installation or an update does belongs to
  `Skills` in `reqman-ops`, for the command as for the page: `reqman-editor/src/skills.rs` only puts it into
  the types of `reqman-api`. A skill tells an agent on this machine what to do, so the server answers
  `GET` and `POST skills` to the machine's own user alone. `Spec::skills`, the other releases for the menu,
  is `None` for whoever signed in, and outside of a repository. The session reads the skills with the other
  sources, and watches each `SKILL.md` that may lie where agents look (`Skills::files`), so the menu follows
  what the command does.
- While no specification is open, the window of the desktop client shows a page of its own
  (`welcome.html` in `reqman-desktop`, FDS-EDIT.WELCOME-01): a new one, one that exists, or one of those
  opened lately. No server runs then: `welcome.rs` answers the web view under the scheme `reqman`, for
  which wry has an address of `http` on Windows, so take it from `welcome::ORIGIN`. Each of its buttons
  holds the `api::Ask` that it posts, and its words are those of the menu. What it lists comes from
  specifications, so nothing of it may become markup, and no script runs but `welcome.js`. A dialog of
  the client goes over its window (`dialogs`, `over`): beside one, the user could ask for a second. What
  the window has shown stays in `Stage::seen`, since the web view's history leads back there: an address
  that is gone opens neither in the window nor in a browser.
- `assets/codemirror.js` is generated from `codemirror/`. Do not edit it.

### The packages

`packaging/debian/build.sh` builds the `.deb` on the system that it is for: Debian's archive brings
Git, TeX Live, Poppler, Python with Jinja2 and Graphviz as dependencies, and latexmk, which builds a
document's PDF and which reqman itself never runs, as a recommendation; `dpkg-shlibdeps`
gives the libraries. `packaging/windows/fetch.ps1` lays out what the Windows installer carries,
in the directories of `programs::CARRIED`, each download checked against a SHA-256 in the script:
a new version of one needs its new digest. TeX Live changes daily, so it is checked by its
signature instead: GnuPG's own gpg for Windows (pinned, unpacked with 7-Zip, carried by no
installer) checks `install-tl.zip` against the fingerprint of TeX Live's key in the script, and the
TeX Live installer, which finds that gpg first on its `PATH`, checks its package database; the
script stops unless the installer reports it "(verified)". Git for Windows's gpg will not do: it
is an MSYS2 program, which takes the installer's `D:\...` paths for relative ones. The script names
itself to the CTAN mirrors only as `PowerShell/<version>`: some refuse a browser's name, and a
project's name has no place there. Where the mirror that `mirror.ctan.org` chose fails on the
network, `Get-TexLiveInstaller` asks it for another, four times at most; a failed check stops the
script at once. `reqman.nsi` builds the installer, for the user alone;
its uninstaller removes only what it installed. `release.yml` runs all of them, by hand or for a
tag `v*`, and installs the packages: the `.deb` in bare Debian and Ubuntu containers, the
installer on GitHub's Windows Server 2025, where it runs each carried program with only Windows on
the `PATH`. On each, `packaging/pictures.py` asks the installed editor for every picture of a new
specification and of the help, as the page does: try a change to the drawings with it, on a running
editor's address. With `--asks` it expects each picture of the specification to wait for the user's
word, and gives it: the job for Windows does so on a clone. With `--pdf FILE` it has the editor build the
PDF, too. In the containers, that must have the same text as latexmk's; the one from Windows is among the
run's artifacts, for a look at it here. The job for Windows also runs reqman's tests as soon
as it is built, and those that draw or read repositories again with the installed programs. In the
bare containers, the tests of `reqman-git` read repositories with the Git of that system, which may
be older than any other that they meet. Last, `packaging/windows/window.py`
opens the installed client's window on another clone, and works in its page through WebView2's
debugging port: it draws, installs the skills, and builds the PDF from the menu. Then it starts the
client without a path, and goes from its welcome page to that clone and back. Pictures of the screen
are among the run's artifacts. It alone sees the window, and it finds the pages' elements by their
classes and words (`p.note button.link`, `dialog button.main`, `button.picture img`,
`dialog ul.places button`, `dialog .told`, `.notice`, `li button`, and the entries of `.menu.project` by
their first words). GitHub has no Windows 11. Building the `.deb` here, give it a `CARGO_TARGET_DIR` of
its own: it builds `reqman-editor` in release. Windows builds from files that Git ends with `\r\n`
there, so a text that a program takes in with `include_str!` may hold them.

Every package carries the licence of all that it holds (SDS-ARCH.LICENCES-01).
`packaging/licenses.py` writes those of the libraries compiled in, from
`cargo metadata` and what each crate brings, and fails for a crate that brings
none: put its text, from its repository, into a file of `packaging/licenses/`,
with the header lines of the others there. `packaging/windows/licenses/` has
those of the programs that the installer carries. Its `README.txt` names each
with its version, the pinned address (`From:`) and its source, and `fetch.ps1`
stops before the first download where an address is missing there. Of Poppler
and Graphviz, whose archives bring no licences, it lays out only the files that
`poppler.txt` and `graphviz.txt` name in their lines `Files:` (three spaces
after the colon: a licence may hold such lines with one). So a new version of
either means a new text: the libraries that `pdftocairo.exe`, or `dot.exe` with
its plugins, names in its import tables, each with its licence and source, from
the conda-forge packages for Poppler and from the vcpkg `copyright` files for
Graphviz. Where a file is missing, `packaging/windows/installed.py` names it: it
goes through those tables in the installation, since GitHub's Windows has
libraries that a fresh Windows 11 lacks, such as Microsoft's runtime of C and
C++. reqman's own programs hold that one themselves (`.cargo/config.toml`). The
run's artifact `sources-windows-11` has the sources of what is under version 2
of the GPL, Git and Poppler: they go onto the page of a release, beside the
installer.

From Linux, the tests can run as Windows programs: `cargo test --no-run --target
x86_64-pc-windows-gnu` builds them, and Wine runs them, with the directories of `programs::CARRIED`
from an unpacked installer (`7z x`) on `WINEPATH`. That shows faults in paths, programs and line ends
without a run of the workflow, but Wine's sockets are Linux's. So a test names a file for TeX with
`/`, starts no `cp` or `touch`, and compares no whole answer of the server, which tells the time. Git's
own scripts, such as `git submodule`, hang there, and so does the shell that Git starts for a filter or
a hook where several tests run at once: run each of those that take `tests/prepared/` alone. Wine
makes no links, so what the tests say of them on Windows shows in the workflow alone. With
`WINEDEBUG=-all,+file`, it writes down each file that a program asks for, and those of the Git that it
starts: no name of another machine may be among them.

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
   `<job>-requirements.json`, `<job>-types.json` and `<job>-pending-coverage.json`. After a pass that
   LaTeX did not finish, it writes the fragments only, and the JSON files stay as they were.
3. **Next pdflatex pass.** This pass `\input`s the fragments. Because of `-recorder`, the `.fls` file
   lists them, so latexmk notices when they change and reruns (`$max_repeat = 5`). It does not list
   the ones that a pass looked for and did not find: `\reqman@missing` names those in the log
   (`No file ...`), from which latexmk knows them. A new kind of fragment needs that line too.
4. **Consumers of the JSON.** `reqman-context.py` (for agents) and `reqman-html.py` read
   `<job>-requirements.json`. Its schema is the contract between the scripts. If you change the
   schema in `generate_requirements_json()`, update both readers. `reqman-html.py` loads
   `reqman-report.py` through importlib to reuse `strip_latex`, so the HTML and the JSON share one
   LaTeX-to-Markdown dialect.

These rules are easy to break:

- The build directory name (`build`) is set in three places, and they must match:
  `$build_dir` in `latexmkrc`, `\reqmanoutdir{build}` in the `.tex` file, and the second argument
  to `reqman-report.py`. Otherwise the build fails: the wrapper removes `<job>-artifacts.csv` before
  each pass, and the post-processor stops where it is missing.
- A LaTeX error fails the build, even one after which LaTeX still writes the PDF, such as an unknown
  macro. The wrapper lists the errors and passes the exit status of `pdflatex` on only from a pass that
  changed none of the files LaTeX reads back (`.aux`, `.toc` and so on). A status passed on earlier
  would stop latexmk, although the next pass may be without the error.
- In `reqman.sty`, define a macro that `\ifx` compares with `\@empty` by `\newcommand*`. Without the
  star it is `\long`, and the two are never equal.
- `latexmkrc` adds `docs/tools/` to `TEXINPUTS`, so `\usepackage{reqman}` resolves from there.
- Fragments that `reqman-report.py` generates are `\input` where `@` is not a letter. They must call
  `\reqbreakid`, never `\reqman@breakid`.
- Titles, notes and reasons reach the CSVs as the source writes them (`\reqman@quote`), so they are
  LaTeX already: `reqman-report.py` typesets them through `fmt_title`, which escapes nothing twice.
- `reqman-report.py` and `reqman-context.py` give each text file that they open, and the output of
  each program that they run, `encoding="utf-8"`. Without it, Python on Windows takes the code page
  of the system, and the one in reqman's installer passes over `PYTHONUTF8`.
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
- The post-processor scans for implementation (IMP) markers as reqman's citation scan does
  (`extract_imp_links`): every text file that git lists in the repository that holds the script, in
  `docs/tools/` or beside the document, but the document's directory, the specification's (that of the shallowest
  `reqman.toml`), any `.claude` or `.agents` directory and what that file's `[source] exclude` names. It matches
  comments alone on their line behind `//`, `#`, `--`, `;` or `%`, of the form
  `IMP-<SLUG>-NN: <relation> <TARGET-ID> [note]`, whose prefix is an implementation type. It adds
  those links to the rows from the hand-written `docs/<job>-externals.csv`. Link URLs come from `REQMAN_SOURCE_URL`, a template with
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

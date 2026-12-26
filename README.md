# reqman

reqman is a requirements-management toolchain built on LaTeX, and the
specification of the tool that is to succeed it.

- **The toolchain.** Requirements are written as `requirement` environments
  in `.tex` files, with a model inspired by SysML requirement diagrams:
  typed artifacts, relationships between them, and coverage obligations
  that say which relationships each artifact still needs. A post-processor
  checks the traceability, draws relationship diagrams into the PDF, and
  exports the requirements as JSON, from which an HTML reading copy is
  rendered and which AI agents query.
- **The specification.**
  [`docs/requirements-manager-tool.tex`](docs/requirements-manager-tool.tex)
  specifies Requirement Manager, *reqman* for short: a tool to write,
  connect, analyse and publish the requirements of software systems, used
  by human developers and AI agents alike. It is written with the
  toolchain, and it is a first draft: every artifact in it has the status
  `draft`.
- **The implementation.** [`crates/`](crates/) holds an initial
  implementation of reqman in Rust: the `reqman` program, which checks this
  specification as continuous integration would, traces it to code, analyses
  the impact of a change, serves agents through an MCP server, and publishes
  it as HTML. It reads the LaTeX sources themselves, as you have them or as
  any commit does, without running LaTeX.
  [`docs/bootstrap-implementation-2026-12-06.md`](docs/bootstrap-implementation-2026-12-06.md)
  evaluates it against the bootstrap release. The specification's chapter
  *As Built* draws the program in UML, and a test compares the drawings
  with the code.
- **The editor.** `reqman-editor`, also in `crates/`, edits the LaTeX
  sources of the specification in forms, beside a graph of its artifacts:
  see [Editing the specification](#editing-the-specification).
  `reqman-desktop` shows the same editor in a window of its own, and the
  packages in [`packaging/`](packaging/) install it with everything that it
  runs: see [The desktop client](#the-desktop-client).

## Repository layout

| Path | Contents |
|---|---|
| `docs/tools/reqman.sty` | The LaTeX package: the `requirement` environment, artifact types, relationships and coverage obligations. |
| `docs/tools/reqman-report.py` | The post-processor: the tracing report, coverage tables, relationship diagrams (through Graphviz) and the JSON exports. |
| `docs/tools/reqman-html.py` | Renders an HTML reading copy of a built specification. |
| `docs/tools/reqman-uml.sty` | A LaTeX package for UML diagrams of source code: classes, packages, states, deployment and sequences. |
| `docs/tools/sysml-requirement-diagram-reference.md` | A summary of the SysML requirement diagrams on which the model draws. |
| `docs/latexmkrc` | Build rules, which run the post-processor after each `pdflatex` pass until the output is stable. |
| `docs/requirements-manager-tool*.tex` | The specification of reqman: the main file and one file per chapter. |
| `docs/template/` | The specification that reqman starts in an empty folder, with its sample. |
| `docs/help/` | The pages of the help that the editor shows. |
| `docs/skills/` | The skills for coding agents that `reqman skills` installs, by the release that brought them. |
| `docs/hlr-audit-2026-12-01.md` | An audit of the first draft's high-level requirements, since applied. |
| `docs/bootstrap-audit-2026-12-04.md` | An audit of the bootstrap release's artifacts below its high-level requirements, since applied. |
| `docs/bootstrap-implementation-2026-12-06.md` | An evaluation of the initial implementation against the bootstrap release. |
| `crates/` | The Rust workspace of reqman: `reqman-core` (the model and its rules, without input or output), `reqman-import`, `reqman-git`, `reqman-code`, `reqman-publish`, `reqman-ops`, `reqman-mcp` and `reqman-cli` (the `reqman` program). The editor is `reqman-editor` (the program and its local server), `reqman-ui` (its page, in WebAssembly), `reqman-layout` (the layout of the graph) and `reqman-api` (what the page and the server exchange). `reqman-desktop` is the desktop client, the editor in a window of its own. |
| `packaging/` | The packages: `debian/build.sh` for Debian and Ubuntu, `windows/` for the installer of Windows, and `linux/reqman.desktop`, the menu entry. `licenses.py` writes the licences of the libraries compiled in, and `pictures.py` asks an installed editor for each of its pictures, and for the PDF. |
| `spec/` | A copy of this specification in Markdown, which `reqman import` writes, and the settings of the project, `reqman.toml`. |
| `.github/workflows/reqman.yml` | Continuous integration: the tests, the core built for WebAssembly, and `reqman check`. |
| `.github/workflows/release.yml` | The packages for Debian 13, Ubuntu 24.04 and Windows 11, built by hand or for a tag. |
| `skills/` | Three agent skills for the LaTeX toolchain alone: `req-writing`, `req-checking` and `reqman-context`. |
| `CLAUDE.md` | Guidance for coding agents: the build pipeline and the rules that the tooling enforces. |

## Prerequisites

- TeX Live, with `latexmk`, `pdflatex` and `pgf-umlsd` (in `texlive-pictures`)
- Graphviz (`dot`)
- Python 3, with `jinja2`
- For the desktop client on Linux, WebKitGTK's development files
  (`libwebkit2gtk-4.1-dev`)

## Editing the specification

`reqman-editor` opens the specification in your browser: a graph of its
artifacts, and the artifact that you read or edit beside it. From the
repository root:

```bash
cargo run --release -p reqman-editor
```

It needs `git` and the Rust toolchain that `rust-toolchain.toml` pins, and not
Node. LaTeX is needed only to show diagrams and to build the PDF. The first
build of the editor takes a few minutes.

![The graph of the domain TENANT, with one of its requirements open beside it](docs/screenshots/graph.png)

*The graph of one domain, with one of its requirements open beside it.*

![The form of a requirement, with a sentence being added, its preview, and at the foot the next version and the references that follow](docs/screenshots/editing.png)

*Editing: the preview shows the text as the PDF will, and the foot of the form
says what saving would do.*

![A sequence diagram of the chapter As Built, drawn by LaTeX and shown large in the place of the graph](docs/screenshots/drawing.png)

*A diagram that LaTeX draws, as in the PDF, shown large in the place of the
graph.*

![The list of changes since the main line, the new requirements on the graph, and the sheet that says what is compared with what](docs/screenshots/changes.png)

*The changes since the main line, on the list and on the graph, and what they
are counted from.*

- **The graph** shows the domains, the artifacts of one domain, those around
  one artifact, or all of them. Click an artifact to open it, and
  double-click it to centre the graph on it. Types, relationship kinds and
  marks (new, altered, uncovered and so on) can be filtered: Shift+click a
  type to see it alone. A search steps through its matches on the graph. In
  a narrow window, the list, the graph and the open artifact take turns, and
  the bar at the foot switches between them. On a touch screen, two fingers
  zoom.
- **Going back and pinning.** The arrows at the top go back and forth
  through the artifacts and sections that you opened, along the browser's
  own history but past the turns of the graph. The pin in the head of an
  artifact or a section, or the key P, puts it in the bar at the top; a click
  on a pin opens it again, and its cross takes it away. The browser keeps
  your pins of each specification.
- **The form** holds the title, the status, the text with a preview, the
  relationships and the coverage obligations. The model rules run at each
  change: a breach shows at the field that holds it, and the foot of the
  form says what saving would do, such as the next version and the
  references that follow it. A relationship's other end is chosen from a
  list or clicked on the graph, and a relationship can also be drawn from
  one card to another.
- **Places.** “Document”, in the list on the left, shows the chapters and
  sections, each opening to its artifacts. The “+” beside a title starts an
  artifact in that chapter or section. Drag an artifact to move it: between two
  others, or onto a title to put it at the end of that section. The key M does
  the same without dragging, for the artifact that is open. The form of a new
  artifact names the section and the place in it, and asks for them where
  nothing suggests one. A moved artifact keeps its version, and Undo puts it
  back.
- **Sections.** “Edit” beside a passage of a chapter or a section changes its
  text, with the same preview and the same checks, and “Edit title” its title.
  A passage is what stands between two artifacts, or before the first.
  Chapters and sections themselves are added, moved and removed in the `.tex`
  files, and the editor notices when they change.
- **Renaming.** The type and the SUBID are fields of the form too. A new name
  keeps the version, and every reference follows it. The artifact keeps its
  earlier key in a comment right under its header, such as
  `% formerly FRE-MODEL.KEYFIXED`, so that its history, its marks and old links
  still find it. A rename is no change: it gives no new version, and nothing
  that relies on the artifact becomes suspect. Renaming by hand, write that
  line yourself, and `reqman fix` has the references follow: without the line,
  `reqman check --base` refuses the change.
- **Diagrams** show in the text as LaTeX draws them in the PDF, sequence
  diagrams and other TikZ pictures among them. Click one to see it large.
  While you edit, the diagram at the cursor stays beside its code and follows
  what you type. An error shows on its line, and a click on a message in the
  picture leads to the line that writes it. A reference to a figure or a
  table shows the opening words of its caption, since only the PDF numbers
  them, and a click on it leads there.
- **Inserting a diagram.** The menu “Diagram”, in the bar of the text, writes the
  LaTeX of a local diagram, of the diagram of a domain, or of a small class,
  package or sequence diagram to change into yours. Each has a key: Alt Shift
  with L, D, C, P or S.
- **Formulas** are set as mathematics, as in the PDF: write
  `$1.7 \times 10^{38}$` for 1.7 × 10³⁸. A power takes one character or a
  group in braces, so `$10^38$` is 10³8, as LaTeX sets it, and the editor
  notes it with `10^{38}` to write instead. A formula with a macro of the
  project's own shows as it is written, and its tip says why. Outside a
  formula, `^` breaks the document and `\^` puts a circumflex on the next
  letter: the editor says so, and gives the formula to write instead.
- **Problems** are listed by the rule that they breach. Each message names
  every artifact that has a part in it. Click one to read it at its artifact,
  with links to the others; “Edit” there opens the form at the field or the
  passage to mend. A relationship that breaches a rule is also marked in the
  artifact's list and on the graph.
- **Changes** are counted from the main line, where your branch left it: the
  button beside the file's name at the top names both, such as “main since
  origin/main”, and opens a sheet that says which commits each side holds.
  “Changes”, in the list on the left, lists what is new, altered or edited.
- **Saving** writes the `.tex` files in `docs/`, and changes only the lines
  that the edit concerns. It can be undone. The editor commits nothing:
  `git diff` shows what it wrote. It never changes source code: code that
  cites the version before is named in the form.
- **The PDF** is built and downloaded from the menu “Project”, at the start of
  the bar at the top. LaTeX makes it from the saved files while you go on, and
  the foot of the list on the left says how far it has come, or which artifact
  holds the error that stopped it; later, it says when the PDF was built, and
  whether the files are newer. The PDF lies beside the main file, where your own
  `latexmk` or the LaTeX extension of your code editor leaves it, too: the page
  notices a new one by itself.
- **Skills for coding agents.** The same menu puts them into the repository, and
  says when they come from another release of reqman: see
  [Skills for coding agents](#skills-for-coding-agents).
- **The help** is in the menu “Help”, and F1 opens it: how to use the editor,
  the types and the relationships, and the LaTeX of artifacts, texts and
  diagrams, with examples beside what they give. What you were editing stays as
  it was.

The editor does not regenerate `spec/`, the copy in Markdown.

To draw diagrams and to build the PDF, the editor runs `pdflatex`, with the
packages that the document loads. A diagram also takes `pdftocairo` (in
`poppler-utils`). The PDF, the overview of the domains, the diagram of a domain
and a local diagram take Graphviz and `python3` with `jinja2`. Where one of them
is missing, the editor says so, and shows a diagram's code; everything else
works.

The editor runs no program that comes with a specification to build its PDF:
neither its `latexmkrc`, nor its copy of `reqman-report.py`, in whose place it
runs its own. A document that takes more than pdfLaTeX, such as BibTeX or an
index, therefore needs the project's own build, `latexmk` in the directory of
the main file.

LaTeX runs the macros of the document while it draws and builds. It runs so
that they cannot start other programs, nor write outside a temporary directory.
On Linux, the system also keeps them from reading anything but the project and
the TeX installation. Where the system does not, as on Windows, they could
read any file of yours. The editor therefore asks you there before LaTeX runs on
a specification that you did not start with reqman: agree only if you trust the
people who wrote it. It asks once for each, and lists those that you agreed to
in `trusted.toml`, in `%LOCALAPPDATA%\reqman` on Windows and in
`~/.local/share/reqman` on a Linux without Landlock. Take one out of that list,
and it asks again.

The server behind the page answers only this machine, and only a page that
holds the key in the address that the program prints, unless you
[share the editor](#sharing-the-editor).

A specification outside a Git repository opens for reading alone: a notice
above the list names the folder to run `git init` in, and the editor offers
edits as soon as a repository holds the specification, without a restart.

A Git repository can name programs in its settings and its hooks, and Git runs
them as it works there. In a folder that somebody else gave you, such as an
unpacked archive, they are that person's. reqman runs none of them: it turns
those settings off, uses only commands of Git that read, and lets Git fetch
nothing. So where a partial clone lacks files that the comparison with the main
branch takes, the specification opens for reading alone, and the notice names
the command that fetches them. Git itself does run those programs, at
`git status` already. Before you use Git in such a folder, copy it with
`git clone --no-local FOLDER COPY`: the copy leaves out the settings, the hooks,
and whatever is not committed.

Such a folder can also hold names that lead elsewhere: an `\input`, or a link,
to a file of yours outside of the project, or, on Windows, to a file on another
machine, to which Windows would then give your name as it looks there. The
settings of its repository can hold them too. reqman follows none of them,
neither to read nor to write. The files of a specification are those in its
repository, or in its folder where it has none: an `\input` that leads out of
there stops the reading, and the editor says at which line. On Windows, reqman
does not read a repository whose settings name another machine either. The
specification then opens for reading alone, and the notice names the setting.

### The desktop client

`reqman-desktop` is the same editor in a window of its own, and no browser
runs for it. Started without a path, its window offers a choice: a new
specification, one that exists, or one of those that it opened lately. Name a
specification's main file or a folder of its project, and it opens that one at
once:

```bash
cargo run --release -p reqman-desktop -- docs/requirements-manager-tool.tex
```

On Linux, it builds with the development files of WebKitGTK
(`sudo apt install libwebkit2gtk-4.1-dev` on Debian and Ubuntu), so that a
plain `cargo build` leaves it out. A link to the web opens in your browser,
and the PDF goes to your Downloads folder and opens there. What you have not
saved stays in the window's own storage, from one start to the next.

Its menu “Project” turns the window to another specification: one that you
open or start, or one of the last ten that it opened, without asking about
unsaved edits, which come back with their specification. Close leads back to
the choice that the client starts with. In a browser, the menu has only what
concerns the open specification: its PDF, and the skills for coding agents.

The packages install it with everything that it runs, and nothing else to
install:

- **Debian 13, and Ubuntu from 24.04**: `packaging/debian/build.sh` builds
  `target/debian/reqman_VERSION_ARCH.deb`, with `reqman-desktop`, `reqman`,
  `reqman-editor` and a menu entry. Git, TeX Live, Poppler, Python with
  Jinja2 and Graphviz come from the system's archive as its dependencies:
  `sudo apt install ./reqman_0.4.0_amd64.deb`. `latexmk`, for the builds that
  you run yourself, comes with it as a recommendation.
- **Windows 11**: an installer for the user alone, which carries Git, TeX
  Live, Poppler, Python and Graphviz beside reqman's programs. The editor draws
  diagrams and builds the PDF with them; `latexmk`, for a project's own build,
  takes a TeX Live of yours. The workflow installs it on Windows Server 2025,
  and opens its window there; it has no Windows 11 to try it on. Windows does
  not hold LaTeX to the files of a specification, so reqman asks there before
  LaTeX runs on one that you did not start.

The workflow [`release.yml`](.github/workflows/release.yml) builds the three
when it is run by hand, or for a tag that starts with `v`, and installs each
on a system with nothing else installed. There it starts a specification, has
the editor draw every diagram of it and of the help and build its PDF, and
installs the skills for coding agents. On Debian and Ubuntu, the PDF must have
the same text as the one that `latexmk` makes. On Windows, the editor must ask
before it draws a clone of that specification or builds its PDF, and the client's
window must show one, draw in it, install the skills, build the PDF and close.
Every download that goes into the installer is checked first: against a SHA-256
written in [`fetch.ps1`](packaging/windows/fetch.ps1), or, for TeX Live, against
TeX Live's signature.

Each package holds the licences of what it carries: on Debian and Ubuntu, in
`/usr/share/doc/reqman`, and on Windows in `licenses`, in reqman's folder. No
package is built without the licence of a library that goes into it. The run
also leaves the source code of Git and Poppler, which are under the GPL, to put
beside the installer on the page of a release.

The checks of the model's rules need nothing more. The checks that need
judgement, such as whether a requirement keeps to EARS in its sense as well as
in its form, come from a coding agent that you run yourself: Claude Code,
Codex, or a tool of their kind with an open-weight model such as DeepSeek,
Kimi or Qwen. Any of them reaches the specification through `reqman mcp` or
the commands, and [skills](#skills-for-coding-agents) tell it how to go about it.

### Opening another project's specification

The editor opens any specification written with `reqman.sty`. Name a folder of
its project, or its main `.tex` file:

```bash
cargo run --release -p reqman-editor -- /path/to/project
```

Once built, `target/release/reqman-editor` does the same from any folder.
Without a path, it opens the specification of the project around the current
folder. If a project holds several specifications, it opens one and prints the
main files of the others. To have two open at once, start it twice.

- **Versions** are counted from the project's main branch in Git. In a folder
  without Git, the editor shows the specification for reading alone.
- **Rules** are reqman's defaults, unless the project sets others, as below.
  What a project breaches already does not keep you from saving.
- **Layout**: what an edit adds follows the way that project's sources are
  written, such as their indentation and the order of their relationships and
  obligations.

### Starting a specification

The desktop client offers a new specification as it starts, and in its menu
“Project”: choose a folder for it. Where you name a folder that holds none, the
client asks whether to start one there, and the editor names its command:

```bash
cargo run --release -p reqman-editor -- new /path/to/project
```

reqman writes the specification under the folder's `docs`: a main file named
after the folder, which declares the nine types of this specification, a file
for each of its seven chapters, copies of the toolchain, and what Git leaves
out. LaTeX and Python build it with those files alone (`latexmk -pdf NAME` in
`docs`).

The chapters hold a small sample, about a program that keeps notes: an artifact
of each type but code, with its relationships and its obligations; a local
diagram and the diagram of a domain; a class and a sequence diagram in the
designs; and a chapter *As Built*. The first chapter explains the refinement
model and the conventions of EARS, and is worth keeping. The rest shows what
goes where, and makes room for yours: the help says how to remove it.

Where the folder lies in no Git repository, reqman makes
one, whose first commit holds those files: in your name if Git knows it, or
else in reqman's. In a repository of yours, it writes the files and commits
nothing. It overwrites no file: where one of them exists, it starts nothing. Nor
does it in a folder with a `.git` that Git reads no repository from.

### Sharing the editor

You can open the editor to other people, or to yourself on a phone. They sign
in, and each can do what their role allows. Name them first, then start the
editor with the address at which they will reach it:

```bash
target/release/reqman-editor users add maria author   # prints a password, once
target/release/reqman-editor users add john reader
target/release/reqman-editor --share https://reqman.example.org
```

- **Roles**: a `reader` reads the specification and downloads its PDF, and an
  `author` also edits it. `users role NAME ROLE` gives somebody another one.
- **Passwords** are drawn by the program, which keeps only a digest. Hand each
  one over in private. `users password NAME` draws a new one, and
  `users remove NAME` takes somebody off. Either ends their sessions at once.
- **Sessions** also end when people sign out, after 12 hours without use
  (`--idle-hours` sets another number), and after 30 days.
- **The list** is kept for each specification, outside the repository, in
  `~/.local/share/reqman/users.toml` on Linux. `users` alone shows it.

The program itself goes on listening to this machine only, on port 7313 or the
one that `--port` names. What answers at the address is for you to set up: a
reverse proxy or a tunnel, which brings the TLS and hands the requests on to
that port. It must hand on the `Host` header as it came. Caddy does so by
itself, nginx with `proxy_set_header Host $host;`, and Apache with
`ProxyPreserveHost On`. To try it without a proxy, share the editor at
`http://localhost:7313`.

Before you open it to the internet, consider what it leaves to you:

- **Authors write into your files.** What they save is in your working copy at
  once, uncommitted, and the program's output says who saved what. Read
  `git diff` before you commit it, under your name, and before you run
  `latexmk`: there, unlike in the editor's builds, nothing holds LaTeX to the
  project's files. So make authors only of people whom you would let commit to
  the repository.
- **Authors can read the files around the document**, through the LaTeX of a
  diagram: those beside the main `.tex` file or below it, and those beside the
  project's LaTeX packages. Hidden files are left out, such as `.env`, and so is
  what a link there leads to outside of the project. Keep no other secret there.
- **The PDF goes out as it was built.** One that the editor built names no
  directory of this machine. In one that `latexmk` built, the links to source
  code hold the paths of the files here, unless the project has a repository on
  GitHub or GitLab.
- **Authors build the PDF**, one build at a time, and LaTeX keeps a processor
  busy for as long as that takes. A reader can only download it.
- **LaTeX needs Linux**, with a kernel of version 5.13 or later. Elsewhere
  the system cannot hold it to its files: a shared editor then shows the
  diagrams' code instead, and builds no PDF.
- **Whoever ends the TLS can read what passes**, such as the operator of a
  tunnel.
- **The program's libraries age.** `cargo audit` names those with a known
  vulnerability (`cargo install cargo-audit` installs it). After an update,
  build the editor and start it again.
- **A flood of requests** can still keep people waiting, as with any small
  server.

If it is for your own devices only, a private network between them, such as a
VPN, serves as well, and opens nothing to the internet.

### Setting a project's rules

A project that differs from reqman's defaults says where in a file named
`reqman.toml`, at the root of its repository or in the folder of its main
`.tex` file. Everything in it is optional. For example:

```toml
# What a relationship may connect: for each role of its source, the roles
# that its target may have. Roles without a line keep reqman's default.
[rules.roles.satisfy]
design = ["requirement"]        # designs refine their decisions instead

[rules.roles.refine]
test-case = []                  # no test case refines anything

# A rule switched off, or made blocking or not.
[rules.override."code.stale-citation"]
blocking = false

# The release of reqman whose default rules the project takes. A rule that came
# with a later one is off until you name that one here.
[rules]
defaults = "0.4.0"

# The role of a type, where its \reqmantype does not tell it.
[[type]]
prefix = "DSE"
role = "decision"

# Paths that the search for citations in the code leaves out, besides the
# specification's directory and every directory named .agents or .claude.
[source]
exclude = ["vendor/", "README.md"]
```

The roles are `requirement`, `use-case`, `decision`, `design`,
`implementation` and `test-case`. By default:

| Relationship | From | To |
|---|---|---|
| `deriveReqt` | a requirement | a requirement or a decision |
| `refine` | a decision | a requirement or a decision |
| | a design | a requirement, a decision or a design |
| | any other artifact | a requirement |
| `satisfy` | a decision | a requirement |
| | a design | a requirement or a decision |
| | an implementation | a requirement, a decision, a design or a test case |
| `verify` | a test case | any artifact |
| `trace`, `copies`, `conflictsWith` | any artifact | any artifact |

The editor reads the file when it starts, and again when it changes, and the
commands of `reqman` read it each time. `reqman rules` lists the rules by their
names, with the relationships that the project allows.

## Building and running reqman

The workspace needs the Rust toolchain that `rust-toolchain.toml` pins, and
`git`. From the repository root:

```bash
cargo build --release && cargo test
./target/release/reqman check                      # the checks of the specification
./target/release/reqman check --base origin/main   # only what a change brings in, as CI does
./target/release/reqman show FRE-MODEL.GRAMMAR-02  # an artifact and its neighbourhood, for agents
./target/release/reqman impact HLR-MODEL.IDENTIFIER-01 --depth 2
./target/release/reqman suspects                   # artifacts to review after a change
./target/release/reqman fix                        # next versions and references, in the .tex files
./target/release/reqman publish --out target/specification.html
./target/release/reqman mcp                        # the MCP server, for an agent's host
```

`reqman --help` lists every command. Each takes the specification whose main
`.tex` file, the one that declares the types, lies nearest to the root of the
repository, or the one that you name: `--spec docs/requirements-manager-tool.tex`,
or `--spec docs`. What they find wrong, they name by its file and its line.

`fix` is for edits made outside the editor. It gives each artifact that you
altered since the main line its next version, once, and has every reference
follow, in the `.tex` files alone: what cites the earlier version in the code is
listed by `check`, for you to look at.

After somebody altered an artifact, those that rely on it are suspect until
someone has looked at them: `suspects` lists them, and `review` records that
look in a file, under `records/` beside `reqman.toml` or beside the main `.tex`
file. From the first of these on, `check` lists the suspect artifacts too.

`spec/` is generated: the LaTeX sources in `docs/` are the only master copy of
the specification. CLAUDE.md gives the command that regenerates it.

### Skills for coding agents

`reqman skills install` puts four skills into the repository of your project.
With them, a coding agent knows how to work on its specification without being
told each time:

| Skill | What the agent does with it |
|---|---|
| `reqman-read-requirements` | Finds an artifact, with what it rests on, what rests on it, and the code that cites it. |
| `reqman-write-requirements` | Writes new artifacts by the project's own rules, and has reqman check them. |
| `reqman-edit-requirements` | Changes an artifact, and carries the change through: the version, the references, and what no longer holds. |
| `reqman-check-requirements` | Checks artifacts, for what `reqman check` finds and for what takes judgement. |

```bash
reqman skills install                      # for the agents of which the repository holds files, or else for all
reqman skills install --agent codex        # for the ones that you name, such as claude-code, codex or qwen-code
reqman skills install --dir .tools/skills  # for an agent that reqman does not know
reqman skills                              # which skills lie in the repository, and from which release
reqman skills update                       # brings them to the release of reqman that you run
```

The editor does the same: “Skills for coding agents…”, in its menu “Project”,
shows the directories of the repository where agents look for skills, and what
lies there.

They are texts in the open format [Agent Skills](https://agentskills.io), and go
where the agents look for them: to `.claude/skills` for Claude Code, and to
`.agents/skills` for Codex, GitHub Copilot, Cursor, Gemini CLI, OpenCode, Deep
Code, Kimi Code CLI and Qwen Code. reqman commits nothing. Review the files and
commit them, and everyone who clones the repository has the same ones. An agent
that is running may have to be started again before it finds them.

An update keeps every line that you have changed, and names those where the new
release has something else. A skill that did not come from reqman stays as it is,
and so does one from a later release than yours. `reqman check` tells you, after
its result, when the skills come from another release than the one that runs, and
so does the menu “Project”.

The skills have the agent ask `reqman` for the rules of the project and for the
checks. For a machine without reqman, they hold its default rules, and have the
agent say that nothing has checked its text.

## Building the specification

```bash
cd docs
latexmk -pdf requirements-manager-tool   # build the PDF and the JSON exports
latexmk -c requirements-manager-tool     # clean, keeping the PDF and the JSON export
latexmk -C requirements-manager-tool     # clean everything
```

The build writes its intermediate files to `docs/build/`, and the PDF and
the JSON exports beside the sources. None of them is committed, so build
before reading or querying the specification.

To render an HTML reading copy after a build, run from the repository root:

```bash
python3 docs/tools/reqman-html.py -o docs/requirements-manager-tool.html
```

## Writing requirements

Each artifact type is declared once, in the main `.tex` file, and each
artifact is a `requirement` environment:

```latex
\reqmantype{FRE}{functionalRequirement}{Functional Requirement: ...}

\begin{requirement}{FRE-MODEL.GRAMMAR-02}[draft][functionalRequirement]{Identifier grammar}
reqman shall accept as an artifact's identifier only three parts joined by
hyphens: ...

\deriveReqt{HLR-MODEL.IDENTIFIER-01}
\reqcover{satisfy}{ADR}
\reqcover{verify}{TC}
\end{requirement}
```

- An identifier has the form `TYPE-SUBID-VERSION`, with exactly two
  hyphens. The SUBID may hold dots; its first part names the artifact's
  domain.
- A relationship is written in its source artifact and points at its
  target: `\deriveReqt`, `\refine`, `\satisfy`, `\verify`, `\trace`,
  `\copies` or `\conflictsWith`.
- A coverage obligation names a relationship that the artifact needs:
  `\reqcover{verify}{TC}` asks for a test case that verifies it, and
  `\reqexpect{rel}{ID}{note}` for one named artifact. An artifact that
  needs none declares `\reqterminal[reason]`, and a type can be declared
  terminal.
- A formula is LaTeX's mathematics: `$1.7 \times 10^{38}$` or `\(…\)` within
  a line, and `\[…\]`, `equation`, `align` and their kin on lines of their
  own. The editor and `reqman publish` set them as MathML. For a superscript
  that is no formula, as in 1st, write `1\textsuperscript{st}`.
- The tracing report lists the unmet obligations, the artifacts that
  declare no obligation, and the orphans.

The `req-writing` skill holds the full writing rules: the EARS sentence
patterns, the INCOSE quality rules, and the direction of each relationship.

## Querying requirements

After a build, `reqman-context.py` reads the JSON export, so that agents
and people can query requirements without parsing the LaTeX. Run it from
the repository root:

```bash
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool FRE-MODEL.GRAMMAR-02 --depth 1
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool --search citation
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool --overview
```

## Using the toolchain in another project

The toolchain names no particular project. Copy `docs/tools/` and
`docs/latexmkrc` into your project's `docs/` directory, start your main
`.tex` file as [`requirements-manager-tool.tex`](docs/requirements-manager-tool.tex)
does (load the package, set the output directory, declare the artifact
types and include the tracing report), and build it with
`latexmk -pdf <jobname>` from `docs/`.

Coding agents get their skills [from the program `reqman`](#skills-for-coding-agents).
In a project that uses the toolchain without it, copy the three directories
under `skills/` into its `.claude/skills/` instead: these read the JSON export of
the last build. Their worked examples come from the project from which the
toolchain was extracted. The search for citations leaves every `.claude` and
`.agents` directory out, so it does not report their identifiers.

## License

The specification, `docs/requirements-manager-tool*.tex`, is licensed
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), as its
title page states. Everything else, the toolchain and the skills included,
is licensed under the Apache License 2.0: see [LICENSE](LICENSE).

The packages also hold libraries of others, and the installer for Windows holds
programs: Git, TeX Live, Poppler, Python and Graphviz. Each is under a licence
of its own, which the package has.
[`packaging/windows/licenses/README.txt`](packaging/windows/licenses/README.txt)
tells where each program came from, and where its source code is.

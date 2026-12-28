# reqman

reqman is a desktop program for the requirements of a software system. It shows
your specification as a graph of requirements, decisions, designs and test
cases, lets you write each of them in a form, and checks them as you type. It
runs on Debian, Ubuntu and Windows.

![reqman's window: the chapters on the left, the graph of one domain in the middle, and one of its requirements open on the right](docs/screenshots/graph.png)

- **The files are yours.** A specification is a set of LaTeX files in a Git
  repository. reqman edits them in place, changes only the lines that an edit
  concerns, and leaves the commits to you.
- **One package brings everything.** Drawing the diagrams and building the PDF
  need nothing else to install, and neither does the rest. No web browser runs
  for it, and no account or service is needed.
- **Every requirement is accounted for.** Each one says what it needs, such as a
  design that satisfies it or a test case that verifies it, and reqman shows
  what is still missing.
- **Coding agents can work on it too**, with skills that reqman puts into your
  repository.

**Contents:** [Install](#install) · [First steps](#first-steps) ·
[Working in the window](#working-in-the-window) ·
[Files from other people](#files-from-other-people) ·
[Known limits](#known-limits) ·
[Writing requirements in LaTeX](#writing-requirements-in-latex) ·
[Setting a project's rules](#setting-a-projects-rules) ·
[Coding agents](#coding-agents) · [The commands](#the-commands) ·
[In a browser](#in-a-browser) · [Development](#development) ·
[License](#license)

## Install

Download the file for your system from the
[latest release](https://github.com/lmalheiro/reqman/releases/latest). `VERSION`
stands for its number.

| System | File | How |
|---|---|---|
| Debian 13 | `reqman_VERSION_debian-13_amd64.deb` | `sudo apt install ./reqman_VERSION_debian-13_amd64.deb` |
| Ubuntu 24.04 or later | `reqman_VERSION_ubuntu-24.04_amd64.deb` | `sudo apt install ./reqman_VERSION_ubuntu-24.04_amd64.deb` |
| Windows 11, x86-64 | `reqman-VERSION-windows-x86_64.exe` | Run it. It installs for your user alone, asks for no administrator rights, and takes about 1 GB. |

On Debian and Ubuntu, Git, TeX Live, Poppler, Python and Graphviz come with it
from the system's own archive. On Windows, the installer carries them. The same
steps upgrade an earlier version. `SHA256SUMS`, on the same page, holds the
digest of each file.

## First steps

Start reqman from the menu of applications.

![The page that reqman starts with: a new specification, one that exists, and those opened lately](docs/screenshots/start.png)

- **New specification…** asks for a folder and writes a specification into its
  `docs`: a main file named after the folder, a file for each chapter, and what
  LaTeX needs to build them. Each chapter holds a sample, about a program that
  keeps notes, which shows what belongs there. The first chapter explains the
  refinement model and the EARS sentence patterns, and is worth keeping. The
  help says how to remove the rest.
- **Open specification…** asks for the main `.tex` file of one that exists. Any
  that is written with `reqman.sty` will do, whatever its types are called.
- **Opened lately** lists the last ten.

A new specification needs a Git repository. Where the folder lies in none, reqman
makes one, whose first commit holds the new files. In a repository of yours, it
writes the files and commits nothing. It overwrites no file.

![The menu Project, over a new specification with its sample](docs/screenshots/project.png)

*The menu “Project”, over a new specification. The sample's design is open, with
the class diagram that LaTeX drew for it.*

The menu **Project** has the same choices later, and turns the window to another
specification. What you have not saved stays, and comes back with its
specification. **Close** leads back to the first page. The menu also builds the
PDF, and installs the [skills for coding agents](#coding-agents).

The menu **Help**, or F1, explains the editor, the types and the relationships,
and the LaTeX of texts and diagrams, with examples beside what they give.

From a terminal, `reqman-desktop PATH` opens a specification at once. `PATH` is
its main file, or a folder of its project.

## Working in the window

The document is on the left, by its chapters and sections, with the changes and
the problems behind tabs of their own. The graph is in the middle. What you read
or edit is on the right.

### The graph

It shows the domains, the artifacts of one domain, those around one artifact, or
all of them. An *artifact* is a requirement, a use case, a decision, a design or
a test case.

- Click an artifact to open it, and double-click it to centre the graph on it.
- Filter by type, by kind of relationship, or by mark, such as new, altered or
  uncovered. Shift+click a type to see it alone.
- Search with Ctrl+K, and step through the matches on the graph.
- The arrows at the top go back and forth through what you opened. The key P
  pins an artifact or a section to the bar at the top.

### Writing and editing

![The form of a requirement, with a sentence being added, its preview, and at the foot the next version and the references that follow](docs/screenshots/editing.png)

*The preview shows the text as the PDF will, and the foot of the form says what
saving would do.*

- **The form** holds the title, the status, the text, the relationships and the
  coverage obligations. The rules are checked at each change, and a breach shows
  at its field.
- **Versions and references follow by themselves.** An altered artifact takes its
  next version, and every reference in the specification follows it. reqman never
  changes your source code: the form names the code that cites the version
  before.
- **Relationships** are chosen from a list, clicked on the graph, or drawn from
  one card to another.
- **A new artifact** starts from the “+” beside a chapter or a section, or with
  the key N. Drag an artifact in the list to move it, or press M.
- **Renaming** is a change of the type or the name in the form. The version
  stays, every reference follows, and the artifact keeps its earlier name in a
  comment, such as `% formerly FRE-MODEL.KEYFIXED`, so that old links and its
  history still find it. If you rename by hand, write that line yourself.
- **The text of a section**, between its artifacts, has an “Edit” beside it, and
  the section an “Edit title”. Add, move and remove whole chapters and sections
  in the `.tex` files: reqman notices when they change.
- **Formulas** are LaTeX's, such as `$1.7 \times 10^{38}$` for 1.7 × 10³⁸.
  reqman says so where a formula would not come out as it reads.
- **Saving** writes the `.tex` files, and can be undone. `git diff` shows what it
  wrote.

### Diagrams

![A sequence diagram drawn by LaTeX, in the text of a section and shown large in the place of the graph](docs/screenshots/drawing.png)

*A diagram as the PDF has it, in the text and enlarged in the place of the
graph.*

LaTeX draws each diagram, so the window shows what the PDF will. While you edit
one, its picture stays beside the code and follows what you type. An error shows
on its line, and a click on a message in the picture leads to the line that
writes it. The menu “Diagram” of the text inserts the relationships around an
artifact, the diagram of a domain, or a small class, package or sequence diagram
to change into yours.

### Changes and problems

![The changes since the main line, on the list and on the graph, and the sheet that says what is compared with what](docs/screenshots/changes.png)

*What a branch has brought in since it left the main line, on the list and on
the graph.*

- **Changes** lists what is new, altered or edited since your branch left the
  main line. The button beside the file's name says which commits are compared.
- **Problems** lists the breaches by their rule, with links to every artifact
  that has a part in one. “Edit” opens the form at the field to mend.

### The PDF

**Build the PDF**, in the menu “Project”, makes the document from the files as
you saved them, while you go on working. The foot of the list on the left says
how far it has come, which artifact holds the error if one stops it, and later
whether the files are newer than the PDF. **Download the PDF** puts it into your
Downloads folder and opens it.

reqman builds with pdfLaTeX and its own report of the traceability. It runs no
program that comes with the specification. A document that also takes BibTeX or
an index needs the project's own build, `latexmk` in the folder of the main
file.

## Files from other people

A specification can hold more than text. This is how reqman handles one that
somebody else gave you.

- **LaTeX runs the macros of the document** as it draws and builds. They can
  start no other program, and write nothing outside a temporary directory. On
  Linux, the system also keeps them from reading anything but the project and the
  TeX installation. **On Windows, they could read any file of yours.** reqman
  therefore asks you there before LaTeX runs on a specification that you did not
  start with it: agree only if you trust the people who wrote it. Until you do,
  the diagrams show as their code, no PDF is built, and everything else works.
  It asks once for each, and lists those that you agreed to in
  `%LOCALAPPDATA%\reqman\trusted.toml`. Take one out of the list, and it asks
  again. A Linux without Landlock, before kernel 5.13, is treated as Windows is,
  with the list in `~/.local/share/reqman`.
- **A Git repository can name programs** in its settings and its hooks. reqman
  runs none of them. Git itself does, at `git status` already. Before you use Git
  in such a folder, copy it with `git clone --no-local FOLDER COPY`: the copy
  leaves out the settings, the hooks, and whatever is not committed.
- **Names can lead elsewhere**, such as an `\input` or a link to a file outside of
  the project, or on Windows to another machine, which would then learn your
  name. reqman follows none of them. An `\input` that leads out of the project
  stops the reading, and reqman names its line.

A specification opens for reading alone where an edit could not take its next
version: outside a Git repository, in a partial clone that lacks files of the
main branch, or, on Windows, where the settings of the repository name another
machine. A notice says why, and what to do about it.

## Known limits

- The PDF takes no bibliography and no index of its own, as said above.
- Windows 11 itself is not among the test systems. Each release is installed and
  tried on Debian 13, Ubuntu 24.04 and Windows Server 2025.
- On Windows, an accent in the path of the installation can keep LaTeX from
  working. If diagrams and the PDF fail for you, install into another folder.
- The Windows installer is not signed, so Windows may warn before running it.
- There is no build for macOS.
- The skills for coding agents have had no trial with the agents themselves yet.

## Writing requirements in LaTeX

The window writes this for you. It is good to know when you read a diff, or edit
the files by hand.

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
  own. The window and `reqman publish` set them as MathML. For a superscript
  that is no formula, as in 1st, write `1\textsuperscript{st}`.
- The tracing report lists the unmet obligations, the artifacts that
  declare no obligation, and the orphans.

The `req-writing` skill holds the full writing rules: the EARS sentence
patterns, the INCOSE quality rules, and the direction of each relationship.

## Setting a project's rules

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

reqman reads the file as it opens the specification, and again when it changes,
and the commands of `reqman` read it each time. `reqman rules` lists the rules by their
names, with the relationships that the project allows.

## Coding agents

The checks of the model's rules are reqman's own. Those that need judgement,
such as whether a requirement can be tested, come from a coding agent that you
run yourself, such as Claude Code or Codex. “Skills for coding agents…”, in the
menu “Project”, puts four skills into the repository of your project. With them,
an agent knows how to work on its specification without being told each time:

| Skill | What the agent does with it |
|---|---|
| `reqman-read-requirements` | Finds an artifact, with what it rests on, what rests on it, and the code that cites it. |
| `reqman-write-requirements` | Writes new artifacts by the project's own rules, and has reqman check them. |
| `reqman-edit-requirements` | Changes an artifact, and carries the change through: the version, the references, and what no longer holds. |
| `reqman-check-requirements` | Checks artifacts, for what `reqman check` finds and for what takes judgement. |

The dialog shows where in the repository agents look for skills, and what lies
there. In a terminal, `reqman skills` does the same:

```bash
reqman skills install                      # for the agents of which the repository holds files, or else for all
reqman skills install --agent codex        # for the ones that you name, such as claude-code, codex or qwen-code
reqman skills install --dir .tools/skills  # for an agent that reqman does not know
reqman skills                              # which skills lie in the repository, and from which release
reqman skills update                       # brings them to the release of reqman that you run
```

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

An agent can also reach the specification through `reqman mcp`, an MCP server.

## The commands

The packages also install `reqman`, for the terminal and for continuous
integration:

```bash
reqman check                      # the checks of the specification
reqman check --base origin/main   # only what a change brings in, as CI does
reqman show FRE-MODEL.GRAMMAR-02  # an artifact and its neighbourhood
reqman impact HLR-MODEL.IDENTIFIER-01 --depth 2
reqman suspects                   # artifacts to review after a change
reqman fix                        # next versions and references, in the .tex files
reqman publish --out specification.html
reqman mcp                        # the MCP server, for an agent's host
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

## In a browser

`reqman-editor` shows the same editor in your browser. `reqman-editor PATH` opens
a specification, and `reqman-editor new FOLDER` starts one. Its server answers
this machine alone, and only a page that holds the key in the address that the
program prints. The menu “Project” there has only what concerns the open
specification: its PDF and the skills. In a narrow window, the list, the graph
and the open artifact take turns.

### Sharing the editor

You can open the editor to other people, or to yourself on a phone. They sign
in, and each can do what their role allows. Name them first, then start the
editor with the address at which they will reach it:

```bash
reqman-editor users add maria author   # prints a password, once
reqman-editor users add john reader
reqman-editor --share https://reqman.example.org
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
  vulnerability (`cargo install cargo-audit` installs it). Install each new
  release of reqman, and start the editor again.
- **A flood of requests** can still keep people waiting, as with any small
  server.

If it is for your own devices only, a private network between them, such as a
VPN, serves as well, and opens nothing to the internet.

## Development

This repository holds the program, its own specification, and the LaTeX
toolchain that both rest on. The specification,
[`docs/requirements-manager-tool.tex`](docs/requirements-manager-tool.tex), is
written with reqman, and is the one in the pictures above. It is a draft, and it
asks for more than the program does yet: its chapter *As Built* draws the program
in UML, and a test compares those drawings with the code. [CLAUDE.md](CLAUDE.md)
holds the rules that the code keeps to, for people as much as for agents.

### Building reqman

It takes `git` and the Rust toolchain that `rust-toolchain.toml` pins, and for
the desktop client on Linux the development files of WebKitGTK
(`sudo apt install libwebkit2gtk-4.1-dev` on Debian and Ubuntu). From the
repository root:

```bash
cargo run --release -p reqman-desktop    # the desktop client; or with -- PATH
cargo build --release                    # the other programs, without WebKitGTK
cargo test
```

The first build takes a few minutes. The programs run what the packages would
bring from your system: `pdflatex` with `pgf-umlsd` (TeX Live, and
`texlive-pictures`), `pdftocairo` (`poppler-utils`), `dot` (Graphviz), and
`python3` with `jinja2`. Where one is missing, the editor says so and shows a
diagram's code.

### The packages

`packaging/debian/build.sh` builds the package for the Debian or Ubuntu that it
runs on, as `target/debian/reqman_VERSION_ARCH.deb`. `packaging/windows/` holds
the installer for Windows.

The workflow [`release.yml`](.github/workflows/release.yml) builds the
packages for Debian, Ubuntu and Windows when it is run by hand, or for a tag
that starts with `v`, and installs each on a system with nothing else installed. There it starts a specification, has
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

### Repository layout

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
| `docs/screenshots/` | The pictures of this page. |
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

### The specification and its toolchain

The LaTeX sources in `docs/` are the only master copy of the specification.
`spec/` is a copy in Markdown, which CLAUDE.md gives the command for. To build the
PDF as the project does:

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

After a build, `reqman-context.py` reads the JSON export, so that agents
and people can query requirements without parsing the LaTeX. Run it from
the repository root:

```bash
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool FRE-MODEL.GRAMMAR-02 --depth 1
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool --search citation
python3 skills/reqman-context/scripts/reqman-context.py requirements-manager-tool --overview
```

The toolchain names no particular project, and works without reqman. Copy
`docs/tools/` and `docs/latexmkrc` into your project's `docs/` directory, start
your main `.tex` file as [`requirements-manager-tool.tex`](docs/requirements-manager-tool.tex)
does (load the package, set the output directory, declare the artifact
types and include the tracing report), and build it with
`latexmk -pdf <jobname>` from `docs/`.

Coding agents get their skills [from reqman](#coding-agents). In a project that
uses the toolchain without it, copy the three directories under `skills/` into
its `.claude/skills/` instead: these read the JSON export of the last build. Their worked examples come from the project from which the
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

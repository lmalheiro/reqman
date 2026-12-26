# Using the clients

A client is the desktop program, `reqman-desktop`, or a web browser that shows
what `reqman-editor` serves. Both show the same page. Where they differ, this
page says so.

## Specifications

The desktop client starts with a page that offers a new specification, one that
exists, and those that you opened lately. Started with a path, or from a `.tex`
file in your file manager, it opens that one at once.

The menu “Project” stands at the start of the bar at the top. In the desktop
client it holds:

- **New specification…** asks for a folder, and writes a specification with a
  sample there.
- **Open specification…** asks for a main `.tex` file.
- **Opened lately** lists the last ten. A click turns the window to one.
- **Close** leads back to the page that the client starts with.
- **Build the PDF** has LaTeX make the document from the files as they are saved.
  While it does so, the entry reads “Stop building the PDF”, and says how far it
  has come.
- **Download the PDF** saves the document that was last built. The desktop client
  puts it into your folder of downloads, and opens it.
- **Skills for coding agents…** puts texts into the repository from which your
  coding agent learns to work on the specification, and updates them:
  [Working with coding agents](agents.md) says how.

A web browser offers the last three alone, since the program that serves the page
has one specification open. Start `reqman-editor` for another, or
`reqman-editor new FOLDER` to begin one.

reqman never asks about unsaved edits on the way. They stay in the client, and
come back with their specification.

## Reading

- A click opens an artifact or a section, in the graph, in a list, or in a text
  that names it. A click on a figure or a table that a text names leads there.
- **Back** and **Forward**, the arrows at the top, go through the artifacts and
  the sections that you opened. `Alt ←` and `Alt →` go through every view.
- **Pins.** The pin in the head of an artifact or a section, or `P`, puts it into
  the bar at the top. A click on a pin opens it again, and its cross takes it
  away.
- `[` and `]` open the artifact before and after, in the order of the document.
- A click on a diagram enlarges it, in place of the graph. Drag it, and zoom with
  the wheel or two fingers. `Esc` brings the graph back.
- A diagram that says “Not drawn yet” waits for your answer, as it can on Windows.
  “Draw the diagrams…” opens the question, and [Getting started](getting-started.md)
  says what it is about.
- The button with the sun or the moon turns the page light or dark.

## Searching

`Ctrl K` or `/` goes to the search. It looks through identifiers, titles and
texts, and the graph marks what it finds. `Enter` goes to the next match and
`Shift Enter` to the one before. `Esc` ends the search.

## The graph

Four views stand over it: **Domains**, one domain, **Around** one artifact, and
**Everything**.

- A click on a domain shows its artifacts, and a click on the line between two
  domains lists the relationships that make it.
- A double click on an artifact, or `F`, centres the graph on it. **Up**, **Both**
  and **Down** choose the direction, and the steps say how far it goes.
- The types under the graph's views show or hide their artifacts. `Shift` and a
  click leaves one type alone.
- **Filter** leaves the artifacts with one mark or one status, and hides kinds of
  relationships. “Show all” takes every filter away.
- The button with the table shows the same as a list.
- A right click on an artifact, in the graph or in a list, opens its menu:
  “Edit”, “Centre the graph on it”, “Relate it to…”, “Move it in the document…”,
  “Copy its identifier”, and “Add an artifact” of each type that usually points
  at it. On the graph, it also shows neighbours that the view leaves out, or
  hides them again.

A card shows the identifier, the status, and one sign of its coverage: whether
every obligation is met, or one is not.

## Editing an artifact

“Edit” in its head, or `E`, opens the form. An artifact of a specification that
is for reading alone has none.

- **Title**, **Status** and **Stereotype** are fields. A title that holds LaTeX is
  edited as LaTeX.
- **Text** holds the body. Its bar makes the selection bold or emphasized, starts
  a list, refers to an artifact (`@` does too), and inserts a
  [diagram](diagrams.md). “As it reads” shows the result.
- **Relationships**: choose the kind, then the other end from the list, or on the
  graph. From the graph, drag the knob at the left side of a card to another card.
- **Coverage** holds what must still point at the artifact.
- **Type** and the name rename it. Its version stays, and every reference follows.

The form checks the text while you type. A breach shows at its field, and the
foot of the form says what saving would do: the next version, and the references
that follow it.

## A new artifact

“New artifact” in the bar at the top, or `N`, opens an empty form. The `+` beside
a chapter or a section in the document's outline, and “New artifact here” in an
open section, start one in that place. “Write it”, beside an obligation that
nothing meets, starts the one that would. The form asks for the section where
nothing suggests one.

## Moving, copying, deleting

- **Move**: drag the artifact in the document's outline, onto a section or between
  two artifacts. `M` does the same with two fields. A moved artifact keeps its
  version.
- **Copy the identifier**: the button in the head, or the menu of the artifact.
- **Delete**: the bin in the head. reqman deletes only what no other artifact
  refers to. Give the others the status `deprecated`.

## Editing a section

Open the section in the document's outline. “Edit title” changes its title, and
“Edit” beside a passage its text: a passage is what stands between two artifacts,
or before the first. `E` opens the first one. A section without a text offers
“Write it”.

Chapters and sections are added, moved and removed in the `.tex` files. A text in
which something else stands, such as an artifact within a list, is edited there
too. The page follows the files as soon as they change.

## Saving and undoing

- “Save” or `Ctrl S` writes the edit into the `.tex` files. Only the lines that it
  concerns change.
- **Undo** and **Redo**, the bent arrows at the top, take saved edits back, one
  after the other, and bring them again. Within the text, `Ctrl Z` undoes what you
  typed.
- What you have not saved stays in this client, also when it closes, and is listed
  under “Not saved” on the left. “Discard” gives it up.
- Where the file changed meanwhile, saving asks which text to keep: “Take the
  file's”, or “Save mine over it”.

The page reads the files again whenever they change. The round arrow at the top
does so at once.

## Changes and problems

- **Changes**, on the left, lists what is new, altered, edited or affected since
  the main line. The button beside the file's name at the top says what is
  compared with what.
- **Problems**, on the left, lists what breaches a rule, by rule. A click opens
  the artifact at the message, and “Edit” there the form at the place to mend.

[The model](model.md) says what the marks and the rules mean.

## The PDF

“Build the PDF” is in the menu “Project” of every client. LaTeX reads the files on
the disk, so the entry says how many of your edits are not saved. It reads them
two or three times, and more often the first time, which takes minutes where the
document is long. You go on reading and editing meanwhile. What you save then is
for the next build.

The foot of the list on the left says how far a build has come. Once it has ended,
it says when the PDF was built, and whether the files are newer. The PDF stands
beside the main file, and a new one takes its place only when it is whole: where
you stop the build, or where it fails, the one before stays as it was.

LaTeX stops at an error. The foot of the list then says which, with the artifact
or the section that holds it, and a click opens that. Mend it, save it, and build
again.

On Windows, no program can replace a PDF that another one keeps open, as Acrobat
Reader does. The build then waits, and asks you to close it there.

## A shared editor

The person who runs `reqman-editor --share ADDRESS` lets others in, each under a
name and a password that reqman draws. Open the address in a web browser, and sign
in. A reader reads, searches, and downloads the PDF. An author edits too, and
builds the PDF. The menu under your name says which you are, and holds “Sign out”.

A shared editor runs LaTeX on Linux alone. Elsewhere it shows the source of the
diagrams, and builds no PDF.

## This help

The menu “Help” lists these pages and the keys, and names the release that you
run. `F1` opens the help, and `Esc` or its cross closes it. What you were editing
stays as it was.

## Keys and mouse

| Key | What it does |
|---|---|
| `Ctrl K` `/` | Search; Enter goes to the next match. |
| `← → ↑ ↓` | Move along the graph, once it is clicked. |
| `F` | Centre the graph on the artifact that is open. |
| `P` | Pin what is open to the bar at the top, or unpin it. |
| `E` | Edit what is open. |
| `Ctrl S` | Save. |
| `N` | New artifact, in the section that is open if one is. |
| `M` | Move the artifact that is open to another place in the document. |
| `[` `]` | The artifact before or after, in the document. |
| `+` `−` `0` | Zoom the graph or a drawing, or fit it to the window. |
| `Esc` | Close what is open. |
| `Alt ←` `Alt →` | Back and forward through the views, as in any page; the arrows at the top go from artifact to section. |
| `F1` | Open the help. |
| `?` | List the keys. |

In the text of an edit:

| Key or gesture | What it does |
|---|---|
| `@` | Refer to an artifact. |
| `Alt Shift L` | Insert a local diagram. |
| `Alt Shift D` | Insert the diagram of the domain. |
| `Alt Shift C` | Insert a class diagram. |
| `Alt Shift P` | Insert a package diagram. |
| `Alt Shift S` | Insert a sequence diagram. |

On the graph:

| Key or gesture | What it does |
|---|---|
| `Click` | Open an artifact, a domain, or the link between two domains. |
| `Double click` | Centre the graph on an artifact. |
| `Right click` | What can be done with an artifact. |
| `Drag the knob` | Draw a relationship, from the left side of a card to another card. |
| `Drag` `Wheel` | Move the graph, and zoom it. |

In the document's outline:

| Key or gesture | What it does |
|---|---|
| `Drag` | Move an artifact to another section, or between two others. |
| `+` | New artifact in a section or a chapter. |

On a drawing:

| Key or gesture | What it does |
|---|---|
| `Click` | Open it large. |
| `Click` | While you edit, go to the line that draws what you click. |
| `Drag` `Wheel` | Move it, and zoom it. |

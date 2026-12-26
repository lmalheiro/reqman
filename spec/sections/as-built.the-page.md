---
title: The Page
---

**Modules.** What needs no browser stands apart in [the modules of the page](as-built.the-page.md), so that its tests run as those of any other crate: looking things up, choosing what a graph shows, finding what lies at a point. `snippets` holds the LaTeX of the diagrams that the text editor inserts ([FDS-EDIT.INSERT-01](../artifacts/FDS/EDIT.INSERT.md)), `keys` the keys and the gestures, as the list of them and the help name them, `builds` the words for a build of the PDF, and `skills` those for the skills for coding agents. The modules under `page` draw, listen to the user, and talk to the program.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \umlpackage[minimum width=164mm, minimum height=32mm]{page}{0, 0}{reqman-ui::page}{compiled for the browser alone; the modules use each other freely, and nearly all of them \texttt{store}\\[1.5mm]\begin{tabular}{@{}l@{\quad}l@{}}\texttt{page}, \texttt{navigator}, \texttt{outline}, \texttt{pins}, \texttt{dialogs}, \texttt{skills}, \texttt{icons} & the window, its bar at the top and its left pane, and what shows over it\\\texttt{graph}, \texttt{draw}, \texttt{overlay}, \texttt{choices}, \texttt{help} & the graph: its canvas, its drawing, and what lies over it or takes its place\\\texttt{reader}, \texttt{editor}, \texttt{passage}, \texttt{body}, \texttt{picker} & the right pane, to read and to edit\\\texttt{store}, \texttt{net}, \texttt{drawing} & what the page knows, its requests, and its drawings\end{tabular}}
    \umlpackage[minimum width=24mm, minimum height=118mm]{api}{0, -5.6}{reqman-api}{}
    \umlpackage[minimum width=24mm, minimum height=28mm]{layout}{14.6, -5.6}{reqman-layout}{}
    \umlpackage[minimum width=42mm, minimum height=10mm]{drawing}{6.9, -5.6}{drawing}{what is asked for next}
    \umlpackage[minimum width=42mm, minimum height=10mm]{scene}{6.9, -7.4}{scene}{where everything lies}
    \umlpackage[minimum width=29mm, minimum height=10mm]{builds}{3.5, -7.4}{builds}{how a build goes}
    \umlpackage[minimum width=29mm, minimum height=10mm]{starts}{3.5, -9.2}{starts}{new artifacts}
    \umlpackage[minimum width=46mm, minimum height=10mm]{view}{8.4, -9.2}{view}{what a graph shows}
    \umlpackage[minimum width=66mm, minimum height=10mm]{index}{3.5, -11}{index}{the specification, to look things up}
    \umlpackage[minimum width=18mm, minimum height=10mm]{route}{11.2, -11}{route}{the address}
    \umlpackage[minimum width=73mm, minimum height=10mm]{marks}{3.5, -12.8}{marks}{what stands out about an artifact}
    \umlpackage[minimum width=24mm, minimum height=10mm]{places}{11.2, -12.8}{places}{the way back, pins}
    \umlpackage[minimum width=42mm, minimum height=10mm]{keys}{3.5, -14.6}{keys}{the keys, for their list}
    \umlpackage[minimum width=50mm, minimum height=10mm]{snippets}{8.6, -14.6}{snippets}{the diagrams to insert}
    \umlpackage[minimum width=42mm, minimum height=10mm]{skills}{3.5, -16.4}{skills}{the skills, in words}
    \umlaround{plain}{reqman-ui, the modules that need no browser}{(drawing)(scene)(builds)(starts)(view)(index)(route)(marks)(places)(keys)(snippets)(skills)}
    \umluses{drawing}{down=20mm}{scene}{}
    \umluses{scene}{down=8mm}{index}{}
    \umluses{scene}{down=25mm}{view}{}
    \umluses{view}{down=8mm}{index}{}
    \umluses{view}{down=21mm}{marks}{}
    \umluses{view}{down=37mm}{route}{}
    \umluses{starts}{down=14mm}{index}{}
    \umluses{index}{down=30mm}{marks}{}
    \umluses{places}{up=9mm}{route}{}
    \umluses{drawing}{right=5mm}{layout}{}
    \umluses{scene}{right=5mm}{layout}{}
    \umluses{drawing}{left=5mm}{api}{}
    \umluses{builds}{left=5mm}{api}{}
    \umluses{starts}{left=5mm}{api}{}
    \umluses{index}{left=5mm}{api}{}
    \umluses{marks}{left=5mm}{api}{}
    \umluses{skills}{left=5mm}{api}{}
    \umluses{page}{down=12mm}{api}{}
    \umluses{page}{down=158mm}{layout}{}
    \umluses{[xshift=80mm]page.south west}{--}{[xshift=80mm]page.south west |- plain.north}{}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Packages: the modules of the page.}
  \label{fig:built-page-modules}
\end{figure}
```

*Figure: Packages: the modules of the page.*

**What the page knows.** [The `Store`](as-built.the-page.md) holds it all, in signals: whatever shows one of them is drawn again when it changes. Each change of the specification, and each step to another place in it, is a method of the store. What only concerns the look of the page, such as the artifact under the pointer, or the one that the pointer carries over the outline, its parts set there themselves. Where the user is, a `Route`, stands in the page's address, so that the browser's back button leads through the specification. The page's own buttons go back and forth along the same history, from artifact to section: the `Trail` of `places` notes which entries of the history the page added, and what each displays. The address also names the page of the help that shows in the place of the graph, if one does. The edits that are open are its `drafts`, and the browser keeps them, and the `Pins`, under the specification and the user's name. Where a section takes another title, `follow_titles()` leads the address, the edits and the pins to its new name.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{store}{0, 0}{struct}{ui::page::store}{Store}
      \+ loaded: RwSignal<bool> \\
      \+ away: RwSignal<Option<Failure>> \\
      \+ pdf: RwSignal<Option<Pdf>> \\
      \+ build: RwSignal<Option<Build>> \\
      \+ filter: RwSignal<Filter> \\
      \+ view: Memo<Shape> \\
      \+ matches: Memo<Arc<Vec<Match>>> \\
      \+ picking: RwSignal<Option<Picking>> \\
      \+ saving: RwSignal<bool> \\
      \+ carried: RwSignal<Option<Carried>> \\
      \+ dialog: RwSignal<Option<Dialog>> \\
      \+ notices: RwSignal<Vec<Notice>> \\
      \dots \\
      \umlops
      \+ load() \\
      \+ poll() \\
      \+ build\_pdf() \\
      \+ stop\_build() \\
      \+ download() \\
      \- take(spec) \\
      \+ go(route) \\
      \+ show(key) \\
      \+ focus(key) \\
      \+ expand(key) \\
      \+ bring(part) \\
      \+ front(): Part \\
      \+ edit(key) \\
      \+ edit\_own(section, passage) \\
      \+ relate(a, b) \\
      \+ start(draft) \\
      \+ start\_in(section) \\
      \+ move\_to(key, to) \\
      \+ check(e) \\
      \+ save(e) \\
      \+ delete(key) \\
      \+ close(e) \\
      \+ discard(shown) \\
      \+ step\_back(redo) \\
      \+ keep\_drafts() \\
      \- restore() \\
      \+ view\_drawing(v) \\
      \+ open\_help(page) \\
      \- follow\_titles(renamed) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{index}{7.6, 0}{struct}{ui::index}{Index}
      \+ domains: Vec<Domain> \\
      \dots \\
      \umlops
      \+ writes(): bool \\
      \+ find(key) \\
      \+ search(text): Vec<Match> \\
      \+ named(text) \\
      \+ marks(i): Vec<Mark> \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{route}{index.south west}{struct}{ui::route}{Route}
      \+ help: Option<String> \\
      \umlops
      \+ parse(fragment): Route \\
      \+ renamed(renamed): Option<Route> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{editing}{route.south west}{struct}{ui::page::store}{Editing}
      \+ was: RwSignal<Document> \\
      \+ stale: RwSignal<bool> \\
      \+ placed: RwSignal<bool> \\
      \dots \\
      \umlops
      \+ changed(): bool \\
      \+ name(): String \\
      \+ in\_words(): String \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{viewing}{editing.south west}{struct}{ui::page::store}{Viewing}
      \+ name: String \\
      \+ source: String \\
      \+ key: Option<String> \\
      \+ at: usize \\
      \+ line: Option<u32> \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{spec}{13.8, 0}{struct}{api}{Spec}
      \dots \\
    \end{umlclass}
    \begin{umlclass}{scope}{13.8, -2.6}{enum}{ui::route}{Scope}
      Domains \\
      Domain(String) \\
      Around(Around) \\
      Everything \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{shown}{scope.south west}{enum}{ui::route}{Shown}
      Nothing \\
      Artifact(String) \\
      New(u32) \\
      Section(String) \\
      Passage(String, Option<usize>) \\
      Between(String, String) \\
      \umlops
      \+ artifact(): Option<str> \\
      \+ section(): Option<str> \\
      \+ retitled(renamed): Option<Shown> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-4mm]{draft}{shown.south west}{struct}{api}{Draft}
      \dots \\
    \end{umlclass}
    \umlhas{store}{right=19mm}{index}{index}
    \umlhas{store}{right=51mm}{route}{route}
    \umlhas{store}{right=81mm}{editing}{drafts *}
    \umlhas{store}{right=121mm}{viewing}{viewing 0..1}
    \umlhas{index}{right=6mm}{spec}{spec}
    \umlhas{route}{right=2mm}{scope}{scope}
    \umlhas{route}{right=12mm}{shown}{show}
    \umlhas{editing}{right=8mm}{shown}{shown}
    \umlhas{editing}{right=34mm}{draft}{draft}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: what the page knows.}
  \label{fig:built-page-store}
\end{figure}
```

*Figure: Classes: what the page knows.*

[The states of an edit](as-built.the-page.md) start when the user opens the form of an artifact, of a passage or of a section's title, and end when it is saved or discarded. Until then it survives the page: the browser keeps it, under the specification and the user's name.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \umlstart{start}{-4.6, -1.5}
    \umlstate{stale}{0, 0}{\textbf{Changed}\\[1mm]waits for its check}
    \umlstate{checked}{0, -3}{\textbf{Checked}\\[1mm]shows its effects\\and its breaches}
    \umlstates[minimum width=68mm]{open}{\textbf{Open}}{(stale)(checked)}
    \umlstate{saving}{9.6, 0}{\textbf{Saving}\\[1mm]the program writes}
    \umlstate{conflict}{9.6, -3.2}{\textbf{In conflict}\\[1mm]shows what the file\\holds now}
    \umlstate{asks}{0, 3.6}{\textbf{Closing}\\[1mm]asks whether to discard\\what was changed}
    \umlstate{kept}{0, -6.9}{\textbf{Kept}\\[1mm]in the storage of the browser}
    \umlend{end}{9.6, 2.6}
    \umlgoes{start}{--}{open.west |- start}{edit(),\\start()}
    \umlgoes{[xshift=5mm]stale.south}{--}{[xshift=5mm]stale.south |- checked.north}{check() answers\\for this very draft}
    \umlgoes{[xshift=-5mm]checked.north}{--}{[xshift=-5mm]checked.north |- stale.south}{the draft or the\\files change}
    \umlgoes{[yshift=2mm]open.east |- saving.west}{--}{[yshift=2mm]saving.west}{save()}
    \umlgoes{[yshift=-2mm]saving.west}{--}{[yshift=-2mm]open.east |- saving.west}{refused: a\\notice says why}
    \umlgoes[swap]{[xshift=-4mm]saving.south}{--}{[xshift=-4mm]conflict.north}{refused: the file\\has changed}
    \umlgoes[swap]{[xshift=4mm]conflict.north}{--}{[xshift=4mm]saving.south}{“Save mine\\over it”}
    \umlgoes{conflict.west}{--}{open.east |- conflict.west}{“Take the file's”,\\or “Cancel”}
    \umlgoes[swap]{saving}{--}{end}{saved: took()}
    \umlgoes{[xshift=-5mm]open.north}{--}{[xshift=-5mm]asks.south}{close(),\\if changed}
    \umlgoes{[xshift=5mm]asks.south}{--}{[xshift=5mm]open.north}{“Keep\\editing”}
    \umlgoes{asks.east}{-|}{end.north}{}
    \node[uml word, anchor=south] at (5.6, 3.6) {“Discard”: discard()};
    \umlgoes{[xshift=24mm]open.north}{|-}{end.west}{}
    \node[uml word, anchor=south] at (5.9, 2.6) {close(), if not changed};
    \umlgoes[swap]{[xshift=-5mm]open.south}{--}{[xshift=-5mm]kept.north}{the page goes:\\keep\_drafts()}
    \umlgoes[swap]{[xshift=5mm]kept.north}{--}{[xshift=5mm]open.south}{the page comes\\back: restore()}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{States: an edit, in the page.}
  \label{fig:built-states-edit}
\end{figure}
```

*Figure: States: an edit, in the page.*

**The graph.** A graph comes about in three steps, of which [the first two](as-built.the-page.md) need no browser. `view` selects the artifacts and the relationships that the scope and the filters let through. A `Scene` gives them their places, with the layout of `reqman-layout`, and finds what lies at a point. The [`Stage`](as-built.the-page.md) holds the canvas: it follows the mouse, the fingers and the keyboard, moves the `Camera`, and has an `Artist` draw what the camera sees.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{view}{0, 0}{module}{ui}{view}
      \+ select(ix, scope, filter, expanded) \\
      \+ domains(ix, filter) \\
      \+ neighbours(ix, i, direction, filter) \\
    \end{umlclass}
    \begin{umlclass}{seen}{0, -3.4}{struct}{ui::view}{View}
      \+ nodes: Vec<Node> \\
      \+ edges: Vec<Edge> \\
      \+ types: Vec<usize> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{doms}{seen.south west}{struct}{ui::view}{Domains}
      \+ nodes: Vec<Vec<usize>> \\
      \+ edges: Vec<Between> \\
      \+ types: Vec<usize> \\
    \end{umlclass}
    \begin{umlclass}{filter}{6.4, 0}{struct}{ui::view}{Filter}
      \+ types: BTreeSet<String> \\
      \+ kinds: BTreeSet<String> \\
      \+ mark: Option<Mark> \\
      \umlops
      \+ is\_empty(): bool \\
      \+ alone(prefix, all) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{scene}{filter.south west}{struct}{ui::scene}{Scene}
      \+ width: f64 \\
      \+ height: f64 \\
      \- at: HashMap<String, usize> \\
      \umlops
      \+ artifacts(ix, view, before, aspect, measure) \\
      \+ map(ix, view, aspect, measure) \\
      \+ domains(ix, domains, aspect) \\
      \+ node(key): Option<usize> \\
      \+ node\_at(p): Option<usize> \\
      \+ edge\_at(p, reach): Option<usize> \\
      \+ frame\_at(p): Option<usize> \\
      \+ linked(node) \\
      \+ step(from, way): Option<usize> \\
    \end{umlclass}
    \begin{umlclass}{node}{13.4, -1.2}{struct}{ui::scene}{Node}
      \+ what: What \\
      \+ key: String \\
      \+ at: Point \\
      \+ size: Size \\
      \+ more: usize \\
      \+ own: bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{edge}{node.south west}{struct}{ui::scene}{Edge}
      \+ from: usize \\
      \+ to: usize \\
      \+ kind: Option<usize> \\
      \+ path: Vec<Cubic> \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{frame}{edge.south west}{struct}{ui::scene}{Frame}
      \+ domain: usize \\
      \+ at: Point \\
      \+ size: Size \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{layered}{scene.south west}{module}{layout}{layered}
      \+ layered(nodes, edges, previous, spacing) \\
    \end{umlclass}
    \begin{umlclass}{layout}{0, 0 |- layered.north west}{struct}{layout}{Layout}
      \+ nodes: Vec<Point> \\
      \+ layers: Vec<usize> \\
      \+ edges: Vec<Vec<Cubic>> \\
      \+ width: f64 \\
      \+ height: f64 \\
      \umlops
      \+ shift(dx, dy) \\
    \end{umlclass}
    \umluses{view}{right=10mm}{filter}{takes}
    \umluses{view}{down=15mm}{seen}{gives}
    \umluses{scene}{left=10mm}{seen}{artifacts()}
    \umluses{scene}{left=36mm}{doms}{domains()}
    \umlhas{scene}{right=4mm}{node}{nodes *}
    \umlhas{scene}{right=27mm}{edge}{edges *}
    \umlhas{scene}{right=48mm}{frame}{frames *}
    \umluses{scene}{down=28mm}{layered}{lays out with}
    \umluses{layered}{left=7mm}{layout}{gives}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: what a graph shows, and where.}
  \label{fig:built-page-scene}
\end{figure}
```

*Figure: Classes: what a graph shows, and where.*

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{stage}{0, 0}{struct}{ui::page::graph}{Stage}
      \- canvas: HtmlCanvasElement \\
      \- ctx: CanvasRenderingContext2d \\
      \- paint: Paint \\
      \- window: Size \\
      \- ratio: f64 \\
      \- paths: Paths \\
      \- domains: Option<Arc<Domains>> \\
      \- scope: Option<Scope> \\
      \- hover: Option<usize> \\
      \- glow: Glow \\
      \- fingers: Fingers \\
      \- waiting: bool \\
      \dots \\
      \umlops
      \- change(ix, scope, shape, selected) \\
      \- draw(store): bool \\
      \- resize(selected) \\
      \- glide\_to(to) \\
      \- settled(): Camera \\
      \- reveal(key) \\
      \- under(p) \\
      \- handle\_at(p, selected) \\
      \- button\_at(p, expanded) \\
      \- hit(p, store): Hit \\
    \end{umlclass}
    \begin{umlclass}{scene}{7.2, 0}{struct}{ui::scene}{Scene}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{camera}{scene.south west}{struct}{ui::scene}{Camera}
      \+ x: f64 \\
      \+ y: f64 \\
      \+ zoom: f64 \\
      \umlops
      \+ show(p): Point \\
      \+ under(p): Point \\
      \+ zoomed(p, factor): Camera \\
      \+ pinched(p, farthest, nearest) \\
      \+ whole(scene, window, margin, largest) \\
      \+ between(from, to, t, window) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{motion}{camera.south west}{struct}{ui::scene}{Motion}
      \+ from: Vec<Option<Point>> \\
      \+ gone: Vec<(What, Point, Size)> \\
      \umlops
      \+ new(\dots): Motion \\
    \end{umlclass}
    \begin{umlclass}{fingers}{13.8, 0}{struct}{ui::scene}{Fingers}
      \- 0: Vec<(i32, Point)> \\
      \umlops
      \+ down(id, at): bool \\
      \+ up(id) \\
      \+ moved(id, at) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{pinch}{fingers.south west}{struct}{ui::scene}{Pinch}
      \+ from: Point \\
      \+ to: Point \\
      \+ factor: f64 \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{artist}{stage.south west}{struct}{ui::page::draw}{Artist}
      \+ ctx: CanvasRenderingContext2d \\
      \+ paint: Paint \\
      \+ window: Size \\
      \+ ratio: f64 \\
      \umlops
      \+ draw(scene, paths, look, pose) \\
      \- node(look, what, place) \\
      \- artifact(look, i, place) \\
      \- domain(look, d, place) \\
      \- frame(f, ix, zoom, alpha) \\
      \- strong\_edge(ix, e, zoom, alpha) \\
      \- breach(ix, e, zoom, alpha) \\
      \- badge(m, x, y, r) \\
    \end{umlclass}
    \begin{umlclass}{look}{7.2, 0 |- artist.north west}{struct}{ui::page::draw}{Look}
      \+ ix: Index \\
      \+ selected: Option<usize> \\
      \+ hover: Option<usize> \\
      \+ lit: Option<usize> \\
      \+ faded: f64 \\
      \+ unsaved: HashSet<String> \\
      \+ drafted: [(usize, usize, usize)] \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{pose}{13.2, -12.8}{struct}{ui::page::draw}{Pose}
      \+ camera: Camera \\
      \+ edges: f64 \\
      \+ gone\_shows: f64 \\
      \dots \\
    \end{umlclass}
    \umlhas{stage}{right=6mm}{scene}{scene}
    \umlhas{stage}{right=40mm}{camera}{camera}
    \umlhas{stage}{right=80mm}{motion}{motion 0..1}
    \umlhas{motion}{up=24mm}{camera}{camera}
    \umluses{fingers}{down=12mm}{pinch}{moved()}
    \umluses{camera}{right=26mm}{pinch}{pinched()}
    \umluses{stage}{down=23mm}{artist}{draw()}
    \umluses{artist}{right=18mm}{look}{takes}
    \umluses{artist}{right=45mm}{pose}{takes}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the graph on its canvas.}
  \label{fig:built-page-stage}
\end{figure}
```

*Figure: Classes: the graph on its canvas.*

**Drawings in the page.** [The `Drawings` of the page](as-built.the-page.md) are known by their source, those of the help apart from those of the specification. A text that shows one follows it (`Followed`): while the source changes, the last picture stays until the next one is there. The page asks for three at a time. Of one diagram it asks for a single state, and while that is being drawn, only the newest of the later ones waits ([the states of a drawing](as-built.the-page.md)). Where the program answers that the user has to agree first, `allow()` has each of those drawings asked for again after that ([FDS-VIEW.CONSENT-01](../artifacts/FDS/VIEW.CONSENT.md)).

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{drawings}{0, 0}{struct}{ui::page::drawing}{Drawings}
      \- desk: StoredValue<Desk, LocalStorage> \\
      \- allowed: RwSignal<u32> \\
      \umlops
      \+ allow() \\
      \- want(wanted, revision) \\
      \- ask() \\
      \- answer(wanted, revision) \\
      \- of(source): Answer \\
      \- unable(source): bool \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{followed}{7.6, 0}{struct}{ui::page::drawing}{Followed}
      \- now: Memo<Option<Arc<Outcome>>> \\
      \- last: Memo<Option<Arc<Outcome>>> \\
      \dots \\
      \umlops
      \- old(): bool \\
      \- waits(): bool \\
      \- unable(): Option<String> \\
      \- asks(): Option<String> \\
    \end{umlclass}
    \begin{umlclass}{desk}{0, -5.8}{struct}{ui::page::drawing}{Desk}
      \- revision: u64 \\
      \- used: u64 \\
      \- help: bool \\
      \umlops
      \- of(source): Known \\
    \end{umlclass}
    \begin{umlclass}[xshift=-12mm, yshift=-6mm]{queue}{followed.south west}{struct}{ui::drawing}{Queue}
      \umlops
      \+ want(wanted) \\
      \+ ask(): Option<Wanted> \\
      \+ done(source) \\
      \+ holds(source): bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{known}{queue.south west}{struct}{ui::page::drawing}{Known}
      \- revision: Option<u64> \\
      \- used: u64 \\
    \end{umlclass}
    \begin{umlclass}{wanted}{12.8, 0 |- queue.north west}{struct}{ui::drawing}{Wanted}
      \+ source: String \\
      \+ key: Option<String> \\
      \+ place: u32 \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{outcome}{wanted.south west}{enum}{ui::page::drawing}{Outcome}
      Picture \\
      Stopped(String, Option<u32>) \\
      Unable(String) \\
      Asks(String) \\
      \umlops
      \- says(other): bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{shown}{outcome.south west}{struct}{ui::page::drawing}{Shown}
      \- source: String \\
      \- address: String \\
      \- size: Size \\
      \- parts: Vec<Part> \\
      \dots \\
    \end{umlclass}
    \umluses{followed}{left=16mm}{drawings}{want()}
    \umluses{drawings}{down=18mm}{desk}{keeps}
    \umlhas{desk}{right=18mm}{known}{known *}
    \umlhas{desk}{right=5mm}{queue}{queue}
    \umlhas{known}{right=8mm}{outcome}{answer 0..1}
    \umlhas{outcome}{down=18mm}{shown}{Picture}
    \umlhas{queue}{right=10mm}{wanted}{waiting *}
    \umlhas{queue}{right=17mm}{wanted}{asked *}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the drawings, in the page.}
  \label{fig:built-page-drawings}
\end{figure}
```

*Figure: Classes: the drawings, in the page.*

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \umlstart{start}{-3.4, 0}
    \umlstate{waiting}{0, 0}{\textbf{Waiting}\\[1mm]in the queue}
    \umlstate{asked}{0, -3.4}{\textbf{Asked for}\\[1mm]at most three are,\\and one state of a drawing}
    \umlstate{picture}{9.8, 0.5}{\textbf{Drawn}\\[1mm]its picture shows}
    \umlstate{stopped}{9.8, -1.5}{\textbf{Stopped}\\[1mm]the error and its line show}
    \umlstate{unable}{9.8, -3.7}{\textbf{Unable}\\[1mm]its LaTeX shows as code,\\with the reason}
    \umlstate{asks}{9.8, -6.1}{\textbf{Asks}\\[1mm]its LaTeX shows as code,\\with the way to the question}
    \umlstates{known}{\textbf{Answered}}{(picture)(stopped)(unable)(asks)}
    \umlend{end}{-3.4, -3.4}
    \umlgoes{start}{--}{waiting}{want()}
    \umlgoes{waiting}{--}{asked}{ask(), once\\there is room}
    \umlgoes[swap]{waiting}{--}{end}{a newer state\\takes its place}
    \umlgoes{asked}{--}{known.west |- asked}{answer()}
    \umlgoes{known.west |- waiting}{--}{waiting}{want(), if the files have\\changed, it was unable,\\or the user agreed}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{States: a drawing, in the page.}
  \label{fig:built-states-drawing}
\end{figure}
```

*Figure: States: a drawing, in the page.*

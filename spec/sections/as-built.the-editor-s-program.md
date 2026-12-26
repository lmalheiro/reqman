---
title: The Editor's Program
---

**The server.** [`Server`](as-built.the-editor-s-program.md) holds one `Session`, behind a lock, the `Drawings` of its texts, the `Builds` of its PDF, and the `Examples` of the help, which are drawn apart from them. Its `Door` says how it knows who asks: by the key in the address, or, when the editor is shared, by an `Access`, with a `Diary` that tells the user who came in and what was refused. A request becomes an `Errand` only once its sender may have what it asks for. When the server runs, its listener goes to `serve()`, which gives the port back at the end, so that the next server of the same specification finds it free.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{http}{0, 0}{module}{editor}{http}
      \+ serve(port, stop, answer) \\
      \+ read(body, most, within) \\
      \+ pass\_over(body, within) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{server}{http.south west}{struct}{editor::server}{Server}
      \- at: SocketAddr \\
      \- port: Mutex<Option<TcpListener>> \\
      \- stop: Notify \\
      \- consent: Option<Consent> \\
      \- builds: Builds \\
      \- examples: Examples \\
      \- easels: Semaphore \\
      \- files: Option<PathBuf> \\
      \umlops
      \+ new(session, port) \\
      \+ with(session, port, consent, drawings) \\
      \+ shared(session, port, access, diary) \\
      \+ run() \\
      \+ stop() \\
      \+ address(): String \\
      \- answer(request): Response \\
      \- admit(head) \\
      \- run\_errand(errand, body): Response \\
      \- call(call, user, body): Response \\
      \- draw(user, d): Response \\
      \- build(user): Response \\
      \- skills(user, work): Response \\
      \- wrote(user, answer): Response \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{session}{7, 0 |- server.north west}{struct}{editor::session}{Session}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{drawings}{session.south west}{struct}{editor::drawing}{Drawings}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-8mm]{door}{drawings.south west}{enum}{editor::server}{Door}
      Key(String) \\
      Shared \\
    \end{umlclass}
    \begin{umlclass}{access}{12.4, -6.1}{struct}{editor::access}{Access}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-5mm]{diary}{access.south west}{struct}{editor::server}{Diary}
      \dots \\
      \umlops
      \- note(what) \\
      \- refused(what) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{errand}{server.south west}{enum}{editor::server}{Errand}
      Page(File) \\
      SignIn \\
      Enter \\
      Leave(String, User) \\
      Call \\
      \umlops
      \- takes(): (usize, Duration) \\
    \end{umlclass}
    \begin{umlclass}[yshift=15mm]{call}{7, 0 |- errand.north west}{enum}{editor::server}{Call}
      Spec \{ fresh: bool \} \\
      Revision \\
      Artifact(String) \\
      Section(String) \\
      Help(String) \\
      Pdf \\
      Build \\
      Stop \\
      Drawing \\
      Allow \\
      Skills \\
      PutSkills \\
      Check \\
      Save \\
      Move \\
      Delete \\
      Undo \\
      Redo \\
      \umlops
      \- parse(method, path) \\
      \- takes(): Permission \\
    \end{umlclass}
    \begin{umlclass}[yshift=15mm]{perm}{12.4, 0 |- errand.north west}{enum}{editor::access}{Permission}
      Read \\
      Write \\
    \end{umlclass}
    \umluses{server}{up=18mm}{http}{run()}
    \umlhas{server}{right=6mm}{session}{session}
    \umlhas{server}{right=25mm}{drawings}{drawings}
    \umlhas{server}{right=48mm}{door}{door}
    \umlhas{door}{right=2mm}{access}{Shared}
    \umlhas{door}{right=13mm}{diary}{Shared}
    \umluses{server}{down=18mm}{errand}{admit()}
    \umlhas{errand}{right=16mm}{call}{Call}
    \umluses{call}{right=8mm}{perm}{takes()}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the server and its requests.}
  \label{fig:built-server}
\end{figure}
```

*Figure: Classes: the server and its requests.*

[The sequence of a request](as-built.the-editor-s-program.md) shows this order. `admit()` decides from the head of the request alone. Only then does the server read the body, whose size and time are limited, and more narrowly for someone who is not signed in. The work itself runs on a thread of its own, so that a slow drawing holds up nobody else.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{sequencediagram}
    \umlsequence
    \newinst{page}{the page}
    \newinst[2.2]{http}{http}
    \newinst[2.0]{server}{Server}
    \newinst[3.4]{access}{Access}
    \newinst[1.6]{session}{Session}
    \begin{call}{page}{a request}{http}{its answer}
      \begin{call}{http}{answer(request)}{server}{a response}
        \begin{call}{server}{admit(head)}{server}{an errand, or a refusal}
          \begin{sdblock}{opt}{[the editor is shared]}
            \begin{call}{server}{who(token, now, active)}{access}{a user, or none}
            \end{call}
          \end{sdblock}
        \end{call}
        \begin{sdalt}{alt}{[a refusal]}
          \umlmess{server}{pass\_over(body, within)}{http}
          \sdpart{[an errand]}
          \umlmess{server}{read(body, most, within)}{http}
          \begin{call}{server}{run\_errand(errand, body)}{server}{}
            \begin{call}{server}{document(key), save(save), \dots}{session}{what the page asked for}
            \end{call}
          \end{call}
        \end{sdalt}
      \end{call}
    \end{call}
  \end{sequencediagram}
  \end{adjustbox}
  \caption{Sequence: a request of the page.}
  \label{fig:built-seq-request}
\end{figure}
```

*Figure: Sequence: a request of the page.*

**People.** [`Users`](as-built.the-editor-s-program.md) is the list in `users.toml`, which holds a digest of each password, and never the password. `Access` holds the sessions, in memory only: they end with the program. At each request, `who()` reads the person's entry again, so that a new role, a new password or a removal counts at once. [The states of a person](as-built.the-editor-s-program.md) follow from that.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{access}{0, 0}{struct}{editor::access}{Access}
      \- idle: Duration \\
      \umlops
      \+ enter(name, password, now) \\
      \+ who(token, now, active) \\
      \+ leave(token) \\
      \- lasts(o, now): bool \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{open}{6.4, 0}{struct}{editor::access}{Open}
      \- name: String \\
      \- password: String \\
      \- since: SystemTime \\
      \- used: SystemTime \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{address}{open.south west}{struct}{editor::access}{Address}
      \- secure: bool \\
      \- host: String \\
      \umlops
      \+ parse(text) \\
      \+ is(host): bool \\
      \+ cookie(token): String \\
      \+ token(cookies) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{users}{access.south west}{struct}{editor::access}{Users}
      \- file: PathBuf \\
      \- specification: PathBuf \\
      \umlops
      \+ add(name, role) \\
      \+ set\_role(name, role) \\
      \+ renew(name) \\
      \+ remove(name) \\
      \+ list() \\
      \- find(name) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{user}{6.4, -6.9}{struct}{editor::access}{User}
      \+ name: String \\
      \- specification: PathBuf \\
      \- password: String \\
    \end{umlclass}
    \begin{umlclass}{role}{12, 0 |- user.north west}{enum}{editor::access}{Role}
      Reader \\
      Author \\
      \umlops
      \+ name(): str \\
      \+ may(permission): bool \\
    \end{umlclass}
    \begin{umlclass}{perm}{12, -4.4}{enum}{editor::access}{Permission}
      Read \\
      Write \\
    \end{umlclass}
    \umlhas{access}{right=12mm}{open}{open *}
    \umlhas{access}{right=30mm}{address}{address}
    \umlhas{access}{down=16mm}{users}{users}
    \umluses{users}{right=35mm}{user}{keeps}
    \umlhas{user}{right=10mm}{role}{role}
    \umluses{role}{up=15mm}{perm}{may()}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the people who may use a shared editor.}
  \label{fig:built-access}
\end{figure}
```

*Figure: Classes: the people who may use a shared editor.*

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \umlstart{start}{0, 0}
    \umlstate{listed}{3.2, 0}{\textbf{Signed out}\\[1mm]reaches the sign-in\\page alone}
    \umlstate{reader}{11.4, 1.1}{\textbf{Reader}\\[1mm]may() Read}
    \umlstate{author}{11.4, -1.9}{\textbf{Author}\\[1mm]may() Read and Write}
    \umlstates[minimum width=48mm]{in}{\textbf{Signed in}}{(reader)(author)}
    \umlgoes{start}{--}{listed}{add()}
    \umlgoes{listed.12}{--}{in.west |- listed.12}{enter() with the password}
    \umlgoes{in.west |- listed.-12}{--}{listed.-12}{leave(), or who()\\finds no right to stay}
    \umlgoes{[xshift=-4mm]reader.south}{--}{[xshift=-4mm]author.north}{}
    \umlgoes{[xshift=4mm]author.north}{--}{[xshift=4mm]reader.south}{}
    \node[uml word, anchor=west] at ($(reader.south)!0.5!(author.north) + (6mm, 0)$) {set\_role()};
  \end{tikzpicture}
  \end{adjustbox}
  \caption{States: a person, as a shared editor knows them.}
  \label{fig:built-states-person}
\end{figure}
```

*Figure: States: a person, as a shared editor knows them.*

**The open specification.** [A `Session`](as-built.the-editor-s-program.md) holds the sources as they were read last, with what they say (`Sources`), the project file (`Config`, which the commands have [in common](as-built.the-commands-and-the-agents-server.md) with the editor), and the state of the main line that the working copy started from (`Base`), from which the next versions are counted, with what the page says of it. An edit that is applied but not written yet is an `Applied`; one that is written becomes a `Step`, which can be undone until the program ends. It is `About` an artifact or a section, to which undoing it leads back.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{session}{0, 0}{struct}{editor::session}{Session}
      \- root: PathBuf \\
      \- main: String \\
      \- repo: Option<Repo> \\
      \- lacking: Option<String> \\
      \- seen: Seen \\
      \- revision: u64 \\
      \- trouble: Option<String> \\
      \- user: Option<User> \\
      \dots \\
      \umlops
      \+ open(start, main) \\
      \+ work\_for(user) \\
      \+ refresh(): bool \\
      \+ reload(): bool \\
      \- settle() \\
      \- find\_base() \\
      \+ spec(): Spec \\
      \+ now(): Now \\
      \- pdf(): Option<Pdf> \\
      \+ document(key) \\
      \+ section(name) \\
      \+ check(draft): Answer<Checked> \\
      \~ check\_own(draft, at) \\
      \- apply(draft, key, old) \\
      \- import(changed): Answer<Imported> \\
      \- diagnose(state, citations) \\
      \- ready(key, from) \\
      \+ save(save): Answer<Saved> \\
      \~ save\_own(save, at) \\
      \+ arrange(to): Answer<Saved> \\
      \- keep(step) \\
      \- read\_back(): Answer<()> \\
      \+ delete(delete): Answer<Saved> \\
      \+ step\_back(redo): Answer<Saved> \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{sources}{7, 0}{struct}{editor::session}{Sources}
      \- files: Files \\
      \- drawings: HashSet<String> \\
      \- citations: Vec<Citation> \\
      \- report: Vec<Diagnostic> \\
      \- packages: Vec<PathBuf> \\
      \dots \\
      \umlops
      \- state(): State \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{config}{sources.south west}{struct}{ops::sources}{Config}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{base}{config.south west}{struct}{editor::session}{Base}
      \- shown: Base \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{step}{base.south west}{struct}{editor::session}{Step}
      \- by: Option<String> \\
      \- label: String \\
      \- before: Files \\
      \- after: Files \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{applied}{session.south west}{struct}{editor::session}{Applied}
      \- files: Files \\
      \- ident: Ident \\
      \- was: Option<Ident> \\
      \- references: usize \\
      \- warnings: Vec<Problem> \\
      \dots \\
      \umlops
      \- html(): Option<String> \\
    \end{umlclass}
    \begin{umlclass}{layout}{13.2, 0}{struct}{import::source}{Layout}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{imported}{layout.south west}{struct}{import}{Imported}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{state}{imported.south west}{struct}{core::state}{State}
      \dots \\
    \end{umlclass}
    \begin{umlclass}{about}{13.2, 0 |- step.north west}{enum}{editor::session}{About}
      Artifact(String) \\
      Section \{ \dots \} \\
    \end{umlclass}
    \umlhas{session}{right=18mm}{sources}{now}
    \umlhas{session}{right=51mm}{config}{config}
    \umlhas{session}{right=66mm}{base}{base 0..1}
    \umlhas{session}{right=84mm}{step}{undo *}
    \umlhas{session}{right=90mm}{step}{redo *}
    \umlhas{step}{right=8mm}{about}{about}
    \umluses{session}{down=19mm}{applied}{apply()}
    \umlhas{sources}{right=6mm}{layout}{layout}
    \umlhas{sources}{right=26mm}{imported}{imported}
    \umlhas{imported}{down=11mm}{state}{state}
    \umlhas[pos=0.25]{base.east}{-|}{state.south}{state}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the specification that is open.}
  \label{fig:built-session}
\end{figure}
```

*Figure: Classes: the specification that is open.*

The files stay the master. Whenever the page asks whether anything is new, and before each edit that it writes, the session looks whether another program has changed them, and reads them again if so. While they cannot be read, it shows what they said last, and refuses edits ([the states of the open specification](as-built.the-editor-s-program.md)). It refuses them, too, while Git lacks files of the base: then `lacking` says which, until a fetch brings them ([FDS-INTEROP.GITREAD-02](../artifacts/FDS/INTEROP.GITREAD.md)). The times of the files also tell whether the PDF beside the main file is as new as they are: `pdf()` looks at it each time that the page asks, and the module `pdf` tells a whole one from one that LaTeX has not finished.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \umlstart{start}{-2.6, 0}
    \umlstate{readable}{0, 0}{\textbf{Readable}\\[1mm]shows what the files say;\\takes edits}
    \umlstate{trouble}{9.4, 0}{\textbf{In trouble}\\[1mm]shows what the files said last,\\and why they cannot be read;\\refuses edits}
    \umlgoes{start}{--}{readable}{open()}
    \umlgoes{readable.15}{--}{trouble.west |- readable.15}{reload() finds a file\\that cannot be read}
    \umlgoes{trouble.west |- readable.-15}{--}{readable.-15}{reload() reads\\them all}
    \umlgoes{readable}{to[out=118, in=62, looseness=4.5]}{readable}{refresh() finds files or branches changed}
    \umlgoes{readable}{to[out=-62, in=-118, looseness=4.5]}{readable}{save(), arrange(), delete(), step\_back(): put(), read\_back()}
    \umlgoes{trouble}{to[out=-62, in=-118, looseness=4.5]}{trouble}{refresh() finds them changed, and still unreadable}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{States: the specification that is open.}
  \label{fig:built-states-specification}
\end{figure}
```

*Figure: States: the specification that is open.*

**An edit.** While an author writes, [the program checks each state of the draft](as-built.the-editor-s-program.md), a moment after the last key. It applies the draft to the texts in memory, imports the result, gives the artifact its next version, has the references follow, and runs the checks on the specification that would come out. So what the author sees before saving is what the files will say. The draft of a section's title, or of one of its passages, comes with the same request ([FDS-EDIT.NARRATIVE-01](../artifacts/FDS/EDIT.NARRATIVE.md)): `check()` hands it on to `check_own()`, and `save()` to `save_own()`. These put the words in their place, run the same checks, and refuse what would add or take away an artifact or a section. No version follows from such an edit.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{sequencediagram}
    \umlsequence
    \newinst{store}{Store}
    \newinst[1.9]{server}{Server}
    \newinst[1.9]{session}{Session}
    \newinst[4.2]{source}{import::source}
    \newinst[0.5]{import}{import}
    \newinst[0.5]{core}{core}
    \begin{call}{store}{check(e)}{server}{Checked}
      \begin{call}{server}{check(draft)}{session}{Checked}
        \begin{call}{session}{apply(draft, key, old)}{session}{Applied}
          \postlevel
          \begin{call}{session}{rewrite(text, found, parts, layout)}{source}{the file with the edit}
          \end{call}
          \begin{call}{session}{import(main, read, options)}{import}{the specification with the edit}
          \end{call}
          \begin{call}{session}{versions(base, head)}{core}{its next version}
          \end{call}
          \begin{sdblock}{opt}{[it takes a version]}
            \begin{call}{session}{rename(text, successor), for each file}{source}{the references to it, too}
            \end{call}
            \begin{call}{session}{import(main, read, options)}{import}{the specification as it will be}
            \end{call}
          \end{sdblock}
          \begin{call}{session}{check(input)}{core}{its breaches}
          \end{call}
        \end{call}
      \end{call}
    \end{call}
  \end{sequencediagram}
  \end{adjustbox}
  \caption{Sequence: a draft is checked.}
  \label{fig:built-seq-check}
\end{figure}
```

*Figure: Sequence: a draft is checked.*

[Saving](as-built.the-editor-s-program.md) does the same once more, and then writes. It refuses if the artifact is no longer what the edit started from, and gives the page the text that the file holds now. `put()`, with which `reqman fix` writes too, compares each file with the text that it is about to replace, and replaces all of them or none. In the memory of the session, each line ends with a line feed alone; a file whose lines end as on Windows gets them back so (`unified()`, `ends_as_on_windows()`). The answer is the specification as the files have it, read back from the disk. A move takes no draft and no check, since it alters nothing: the page sends a `Move`, and `arrange()` finds the place in the files as they are, moves the artifact's lines there, and writes the files in the same way.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{sequencediagram}
    \umlsequence
    \newinst{store}{Store}
    \newinst[1.9]{server}{Server}
    \newinst[1.9]{session}{Session}
    \newinst[4.6]{sources}{ops::sources}
    \newinst[1.2]{files}{the files}
    \begin{call}{store}{save(e)}{server}{Saved}
      \begin{call}{server}{save(save)}{session}{Saved}
        \begin{call}{session}{ready(key, from)}{session}{the edit started from what they say}
          \postlevel
          \begin{call}{session}{refresh()}{files}{read again, if they changed}
          \end{call}
        \end{call}
        \postlevel
        \begin{call}{session}{apply(draft, key, old)}{session}{the new text of each file}
        \end{call}
        \postlevel
        \begin{call}{session}{write(label, about, files)}{session}{}
          \postlevel
          \begin{call}{session}{put(root, from, to)}{sources}{replaced, all of them or none}
          \end{call}
          \begin{call}{session}{keep(step)}{session}{the edit can be undone}
          \end{call}
          \postlevel
          \begin{call}{session}{read\_back()}{files}{what they say now}
          \end{call}
        \end{call}
      \end{call}
    \end{call}
    \postlevel
    \begin{call}{store}{took(saved)}{store}{shows what the files say}
    \end{call}
  \end{sequencediagram}
  \end{adjustbox}
  \caption{Sequence: a draft is saved.}
  \label{fig:built-seq-save}
\end{figure}
```

*Figure: Sequence: a draft is saved.*

**Where LaTeX works.** Drawings and builds have LaTeX work on [a `Bench`](as-built.the-editor-s-program.md): a temporary directory, and the only way to start a program there. A `Task` is such a program with what it takes. `Reads` says whose words it reads: those of a passage of the specification, those of the whole document, what LaTeX wrote of that, or what reqman alone has made. From this, `reach()` lists what the program may open of the `Project` and of the system, and `within()` has the kernel see to it ([REQ-INTEROP.SANDBOX-01](../artifacts/REQ/INTEROP.SANDBOX.md)). A `Cut` says why a program did not come to an end of its own. What LaTeX says of its work, its errors above all, the module `log` reads for both.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{drawings}{0, 0}{struct}{editor::drawing}{Drawings}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{yard}{drawings.south west}{struct}{editor::builds}{Yard}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{cut}{yard.south west}{enum}{editor::bench}{Cut}
      Missing \\
      Unable(String) \\
      Asks(String) \\
      Refused(String) \\
      Stopped \\
    \end{umlclass}
    \begin{umlclass}{bench}{4.8, 0}{struct}{editor::bench}{Bench}
      \- dir: Result<TempDir, String> \\
      \- stopping: AtomicBool \\
      \- strict: bool \\
      \- unheld: bool \\
      \umlops
      \+ new(): Bench \\
      \+ for\_others(): Bench \\
      \+ path() \\
      \+ own(): PathBuf \\
      \+ holds() \\
      \+ run(task, project) \\
      \- reach(task, project): Reach \\
      \- work(task, project) \\
      \+ stop() \\
      \+ clear() \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{task}{11.4, 0}{struct}{editor::bench}{Task}
      \+ program: str \\
      \+ args: [str] \\
      \+ dir: Path \\
      \+ at: Option<Path> \\
      \+ first: Option<Path> \\
      \+ prints: Option<Path> \\
      \+ limit: Duration \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{reads}{16.4, 0}{enum}{editor::bench}{Reads}
      Passage \\
      Document \\
      Written \\
      Given \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{project}{task.south west}{struct}{editor::bench}{Project}
      \+ root: PathBuf \\
      \+ directory: PathBuf \\
      \+ packages: Vec<PathBuf> \\
      \+ others: Vec<PathBuf> \\
      \+ trusted: bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{reach}{bench.south west}{struct}{editor::confine}{Reach}
      \+ programs: Vec<PathBuf> \\
      \+ read: Vec<PathBuf> \\
      \+ write: Vec<PathBuf> \\
    \end{umlclass}
    \begin{umlclass}{confine}{0, 0 |- reach.north west}{module}{editor}{confine}
      \+ within(reach, f) \\
      \+ holds() \\
    \end{umlclass}
    \umlhas{drawings}{right=6mm}{bench}{bench}
    \umlhas{yard}{right=6mm}{bench}{bench}
    \umluses{bench}{left=42mm}{cut}{run()}
    \umluses{bench}{right=8mm}{task}{run()}
    \umluses{bench}{right=56mm}{project}{run()}
    \umlhas{task}{right=8mm}{reads}{reads}
    \umluses{bench}{down=12mm}{reach}{reach()}
    \umluses{confine}{right=6mm}{reach}{takes}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: where LaTeX works, and what holds it there.}
  \label{fig:built-bench}
\end{figure}
```

*Figure: Classes: where LaTeX works, and what holds it there.*

**Drawings.** [`Drawings`](as-built.the-editor-s-program.md) has LaTeX draw the diagrams of the bodies. What takes the longest is the document's preamble. LaTeX therefore reads it once and writes down what it then knows, as a format (`Start`), from which each drawing begins. For the toolchain's own pictures, the domain overview, the diagram of a domain and a local diagram, `Overview` hands the post-processor what the session holds: for a domain or a local diagram, a `Card` for each artifact, with its title as the sources write it, whether its obligations are met, and its stereotype ([FDS-VIEW.DOCDOMAIN-01](../artifacts/FDS/VIEW.DOCDOMAIN.md), [FDS-EDIT.INSERT-01](../artifacts/FDS/EDIT.INSERT.md)).

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{drawings}{0, 0}{struct}{editor::drawing}{Drawings}
      \- count: AtomicU64 \\
      \- free: Mutex<usize> \\
      \- freed: Condvar \\
      \umlops
      \+ prepare(document) \\
      \+ draw(document, source) \\
      \- start(bench, document) \\
      \- typeset(bench, start, document, source) \\
      \- attempt(bench, format, document, source) \\
      \- run(program, args, dir, document) \\
      \- turn(): Turn \\
      \+ stop() \\
      \+ clear() \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{start}{7.8, 0}{struct}{editor::drawing}{Start}
      \- made: Instant \\
      \- number: u64 \\
      \- dir: PathBuf \\
      \- format: Option<PathBuf> \\
      \- proven: AtomicBool \\
      \- faulty: AtomicBool \\
      \dots \\
      \umlops
      \- holds(document): bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-6mm]{failure}{start.south west}{enum}{editor::drawing}{Failure}
      Unable(String) \\
      Asks(String) \\
      Stopped(String, Option<u32>) \\
      Preamble(String) \\
    \end{umlclass}
    \begin{umlclass}{doc}{13, 0}{struct}{editor::drawing}{Document}
      \+ preamble: String \\
      \+ project: Project \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{over}{doc.south west}{struct}{editor::overview}{Overview}
      \- 0: String \\
      \umlops
      \+ of(st): Overview \\
      \+ with\_domains(st, overview, domains, locals, card): Overview \\
      \+ drawn(source, id, st, card) \\
      \+ json(): str \\
      \+ lay\_out(dir) \\
    \end{umlclass}
    \begin{umlclass}[yshift=-12mm]{card}{over.south west}{struct}{editor::overview}{Card}
      \+ title: String \\
      \+ met: Option<bool> \\
      \+ stereotype: String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{bench}{drawings.south west}{struct}{editor::bench}{Bench}
      \dots \\
    \end{umlclass}
    \begin{umlclass}[xshift=7mm]{drawing}{bench.north east}{enum}{api}{Drawing}
      \dots \\
    \end{umlclass}
    \umlhas{drawings}{right=19mm}{start}{start 0..1}
    \umlhas{drawings}{down=46mm}{drawing}{known *}
    \umluses{drawings}{right=49mm}{failure}{typeset()}
    \umlhas{start}{right=12mm}{doc}{document}
    \umlhas{doc}{down=17mm}{over}{overview 0..1}
    \umluses{over}{down=12mm}{card}{with\_domains()}
    \umlhas{drawings}{down=14mm}{bench}{bench}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the drawings that LaTeX makes.}
  \label{fig:built-drawings}
\end{figure}
```

*Figure: Classes: the drawings that LaTeX makes.*

[The sequence of a drawing](as-built.the-editor-s-program.md) starts in the page. The server takes what the drawing starts from out of the session, and lets the session go before LaTeX runs, so that edits are checked meanwhile. A drawing that is known already comes from memory.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{sequencediagram}
    \umlsequence
    \newinst{page}{page::drawing}
    \newinst[1.9]{server}{Server}
    \newinst[2.1]{session}{Session}
    \newinst[0.9]{drawings}{Drawings}
    \newinst[3.2]{latex}{pdflatex}
    \newinst[0.3]{cairo}{pdftocairo}
    \begin{call}{page}{answer(wanted, revision)}{server}{Drawing}
      \begin{call}{server}{drawn\_in(key, source)}{session}{Document}
      \end{call}
      \begin{call}{server}{draw(document, source)}{drawings}{Drawing}
        \begin{sdblock}{opt}{[the preamble, or a file that it reads, changed]}
          \begin{call}{drawings}{start(bench, document)}{latex}{a format with the preamble}
          \end{call}
        \end{sdblock}
        \begin{sdblock}{opt}{[the drawing is not known yet]}
          \begin{call}{drawings}{typeset(bench, start, document, source)}{drawings}{Picture, or Failure}
            \postlevel
            \begin{call}{drawings}{attempt(bench, format, \dots)}{latex}{a page as large as the drawing}
            \end{call}
            \begin{call}{drawings}{the page}{cairo}{its picture, as SVG}
            \end{call}
          \end{call}
        \end{sdblock}
      \end{call}
    \end{call}
    \postlevel
    \begin{call}{page}{ask()}{page}{asks for the next one that waits}
    \end{call}
  \end{sequencediagram}
  \end{adjustbox}
  \caption{Sequence: a diagram is drawn.}
  \label{fig:built-seq-draw}
\end{figure}
```

*Figure: Sequence: a diagram is drawn.*

**Builds of the PDF.** [`Builds`](as-built.the-editor-s-program.md) has LaTeX read the whole document, one build at a time ([FDS-VIEW.BUILD-01](../artifacts/FDS/VIEW.BUILD.md)). An `Order` is what the session gives for it: the sources as they are now, the implementation markers in the code, and `Places`, which know the artifact or the section that a line belongs to, for the error that LaTeX may stop at. A thread of its own then works on a `Desk`, a directory with copies of the sources, in which LaTeX writes. `passes()` has LaTeX read the document again until nothing has changed that it reads back, and the post-processor work after each time. What the last whole build has left (`Made`) stays for the next one, which takes fewer passes with it.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{builds}{0, 0}{struct}{editor::builds}{Builds}
      \umlops
      \+ on(bench): Builds \\
      \+ now(): Option<Build> \\
      \+ begin(order): Build \\
      \+ give\_up() \\
      \+ stop(): Option<Build> \\
    \end{umlclass}
    \begin{umlclass}{order}{6.8, 0}{struct}{editor::builds}{Order}
      \+ at: SystemTime \\
      \+ project: Project \\
      \+ main: String \\
      \+ files: BTreeMap<String, String> \\
    \end{umlclass}
    \begin{umlclass}{marker}{13.4, 0}{struct}{editor::builds}{Marker}
      \+ id: String \\
      \+ target: String \\
      \+ kind: String \\
      \+ address: Option<String> \\
      \+ shown: String \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{places}{order.south west}{struct}{editor::builds}{Places}
      \umlops
      \- at(file, line): Option<Stretch> \\
      \- of(made): Option<Stretch> \\
    \end{umlclass}
    \begin{umlclass}{stretch}{13.4, 0 |- places.north west}{struct}{editor::builds}{Stretch}
      \+ file: String \\
      \+ lines: (u32, u32) \\
      \+ name: String \\
      \+ spot: Spot \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{yard}{builds.south west}{struct}{editor::builds}{Yard}
      \- bench: Arc<Bench> \\
      \- wanted: AtomicBool \\
      \umlops
      \- build(order) \\
      \- make(order) \\
      \- passes(order, kept) \\
      \- pass(order, desk, pass) \\
      \- latex(order, desk, pass, halts) \\
      \- python(args, dir, order) \\
      \- run(task, order) \\
      \- hand\_over(whole, to, name, at) \\
    \end{umlclass}
    \begin{umlclass}{state}{6.8, -6.2}{struct}{editor::builds}{State}
      \- thread: Option<JoinHandle<()>> \\
    \end{umlclass}
    \begin{umlclass}{build}{13.4, -6.2}{struct}{api}{Build}
      \+ number: u64 \\
      \umlops
      \+ runs(): bool \\
    \end{umlclass}
    \begin{umlclass}[yshift=-8mm]{stage}{build.south west}{enum}{api}{Stage}
      Pass \{ number: u32, page: u32, of: Option<u32> \} \\
      Waits(String) \\
      Done(Vec<String>) \\
      Failed(Problem) \\
      Stopped \\
    \end{umlclass}
    \begin{umlclass}[yshift=-9mm]{desk}{yard.south west}{struct}{editor::builds}{Desk}
      \- dir: PathBuf \\
      \- tree: PathBuf \\
      \- copies: HashSet<PathBuf> \\
      \- out: PathBuf \\
      \- job: String \\
      \umlops
      \- lay\_out(bench, order, kept) \\
      \- written() \\
      \- read() \\
      \- judge(order, pass) \\
      \- told(fault, order): Problem \\
    \end{umlclass}
    \begin{umlclass}{made}{6.8, 0 |- desk.north west}{struct}{editor::builds}{Made}
      \- main: String \\
      \- files: Vec<String> \\
      \- pages: u32 \\
      \- notes: Vec<String> \\
    \end{umlclass}
    \begin{umlclass}[yshift=-7mm]{fault}{made.south west}{struct}{editor::log}{Fault}
      \+ place: Option<(String, u32)> \\
      \+ message: String \\
      \+ runaway: Option<String> \\
    \end{umlclass}
    \umluses{builds}{right=8mm}{order}{begin()}
    \umlhas{order}{right=8mm}{marker}{markers *}
    \umlhas{order}{down=12mm}{places}{places}
    \umlhas{places}{right=8mm}{stretch}{0 *}
    \umlhas{builds}{down=12mm}{yard}{0}
    \umlhas{yard}{right=30mm}{state}{state}
    \umlhas{state}{right=8mm}{build}{last 0..1}
    \umlhas{build}{down=8mm}{stage}{stage}
    \umlhas{state}{down=12mm}{made}{kept 0..1}
    \umluses{yard}{down=12mm}{desk}{passes()}
    \umlhas{made}{left=8mm}{desk}{desk}
    \umluses{desk}{right=40mm}{fault}{judge()}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: a build of the PDF.}
  \label{fig:built-builds}
\end{figure}
```

*Figure: Classes: a build of the PDF.*

[The sequence of a build](as-built.the-editor-s-program.md) goes on after its request is answered. The page learns how far it has come from the answers to `poll()`, which it sends every other second anyway. Each of them holds the `Stage` of the last build, which changes as [the states of a build](as-built.the-editor-s-program.md) show.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{sequencediagram}
    \umlsequence
    \newinst{store}{Store}
    \newinst[2.4]{server}{Server}
    \newinst[1.2]{session}{Session}
    \newinst[0.8]{builds}{Builds}
    \newinst[1.2]{yard}{Yard}
    \newinst[3.4]{latex}{pdflatex}
    \newinst[1.4]{python}{python3}
    \begin{call}{store}{build\_pdf()}{server}{a Build, or a question}
      \begin{call}{server}{order(at)}{session}{Order}
      \end{call}
      \begin{call}{server}{begin(order)}{builds}{Build}
        \umlmess{builds}{build(order)}{yard}
      \end{call}
    \end{call}
    \postlevel
    \begin{call}{yard}{make(order)}{yard}{what the document lacks}
      \begin{sdblock}{loop}{[something that LaTeX reads back is new]}
        \begin{call}{yard}{latex(order, desk, pass, halts)}{latex}{the pages, or an error}
        \end{call}
        \begin{call}{yard}{python(args, dir, order)}{python}{the diagrams, the tables and the report}
        \end{call}
      \end{sdblock}
      \begin{call}{yard}{hand\_over(whole, to, name, at)}{yard}{the new PDF is in its place}
      \end{call}
    \end{call}
    \postlevel
    \begin{call}{store}{poll()}{server}{Now, with the Build}
      \begin{call}{server}{now()}{builds}{Build}
      \end{call}
    \end{call}
  \end{sequencediagram}
  \end{adjustbox}
  \caption{Sequence: the PDF is built.}
  \label{fig:built-seq-build}
\end{figure}
```

*Figure: Sequence: the PDF is built.*

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \umlstart{start}{-3.3, -0.7}
    \umlstate{pass}{0, 0}{\textbf{Pass}\\[1mm]LaTeX reads the document,\\and the page counts along}
    \umlstate{waits}{0, -3.6}{\textbf{Waits}\\[1mm]another program keeps the\\PDF open, on Windows}
    \umlstate{failed}{10, 0.6}{\textbf{Failed}\\[1mm]the message, and whose the line is}
    \umlstate{stopped}{10, -1.4}{\textbf{Stopped}\\[1mm]the PDF is the one of before}
    \umlstate{done}{10, -3.4}{\textbf{Done}\\[1mm]the new PDF is in its place}
    \umlstates{ended}{\textbf{Ended}}{(failed)(stopped)(done)}
    \umlgoes{start}{--}{pass.west |- start}{begin()}
    \umlgoes{pass}{to[out=118, in=62, looseness=5]}{pass}{there is something new to read}
    \umlgoes{[yshift=3mm]pass.east}{--}{[yshift=3mm]pass.east -| ended.west}{an error that counts; stop(); hand\_over()}
    \umlgoes{[yshift=-3mm]pass.east -| ended.west}{--}{[yshift=-3mm]pass.east}{begin(), for the next one}
    \umlgoes{pass.south}{--}{pass.south |- waits.north}{put() cannot\\replace the PDF}
    \umlgoes{waits.east}{--}{waits.east -| ended.west}{it is closed there; stop()}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{States: a build of the PDF.}
  \label{fig:built-states-build}
\end{figure}
```

*Figure: States: a build of the PDF.*

**The user's word.** Where the system does not hold LaTeX, `run()` starts it only for a `Project` that is `trusted`, and answers for any other that the user has to agree first ([FDS-VIEW.CONSENT-01](../artifacts/FDS/VIEW.CONSENT.md)). [`Consent`](as-built.the-editor-s-program.md) is what the user says of one specification. The server asks it anew for each drawing and each build, so that a line taken out of `trusted.toml` counts from the next one on, and `start()` gives it for what it has just written. The server of a shared editor has none, and refuses the word of whoever signed in. `data` keeps that file as it keeps `users.toml`: whole, and readable for its user alone.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{server}{0, 0}{struct}{editor::server}{Server}
      \dots \\
      \umlops
      \- drawn\_in(s, key, source): Document \\
      \- trusted(): bool \\
      \- call(call, user, body): Response \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{consent}{7.6, -0.6}{struct}{editor::consent}{Consent}
      \- file: Result<PathBuf, String> \\
      \- main: PathBuf \\
      \- meanwhile: AtomicBool \\
      \umlops
      \+ of(main): Consent \\
      \+ at(file, main): Consent \\
      \+ given(): bool \\
      \+ give() \\
    \end{umlclass}
    \begin{umlclass}{data}{14, 0}{module}{editor}{data}
      \+ file(name) \\
      \+ read(file) \\
      \+ write(file, comment, value) \\
    \end{umlclass}
    \begin{umlclass}{start}{0, -3.2}{module}{editor}{start}
      \+ start(dir) \\
      \dots \\
    \end{umlclass}
    \begin{umlclass}{allowed}{0, 2.4}{struct}{api}{Allowed}
      \+ lost: Option<String> \\
    \end{umlclass}
    \begin{umlclass}{users}{14, -3.6}{struct}{editor::access}{Users}
      \dots \\
    \end{umlclass}
    \umluses{server}{up=9mm}{allowed}{call()}
    \umlhas{server}{right=12mm}{consent}{consent 0..1}
    \umluses{start}{right=5mm}{consent}{start()}
    \umluses{consent}{right=8mm}{data}{keeps}
    \umluses{users}{up=10mm}{data}{list()}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the user's word on a specification.}
  \label{fig:built-consent}
\end{figure}
```

*Figure: Classes: the user's word on a specification.*

[The sequence of the question](as-built.the-editor-s-program.md) begins with a drawing that LaTeX is held back from. Its text says so, with the LaTeX and the way to the question. Once the user agrees, the page asks again for what shows. The request for a build meets the same question, and `allow()` then repeats that request. Where the list cannot take the word, it counts until the program ends, and `Allowed` says why.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{sequencediagram}
    \umlsequence
    \newinst{user}{the user}
    \newinst[1.6]{page}{page::drawing}
    \newinst[0.9]{store}{Store}
    \newinst[1.7]{server}{Server}
    \newinst[1.9]{consent}{Consent}
    \newinst[1.1]{drawings}{Drawings}
    \begin{call}{page}{answer(wanted, revision)}{server}{a question, and why}
      \begin{call}{server}{given()}{consent}{not yet}
      \end{call}
      \begin{call}{server}{draw(document, source)}{drawings}{a question, and why}
      \end{call}
    \end{call}
    \postlevel
    \begin{call}{user}{agrees}{store}{the pictures}
      \begin{call}{store}{allow(build)}{server}{Allowed}
        \begin{call}{server}{give()}{consent}{kept, or why not}
        \end{call}
      \end{call}
      \postlevel
      \begin{call}{store}{allow()}{page}{asks again}
      \end{call}
    \end{call}
  \end{sequencediagram}
  \end{adjustbox}
  \caption{Sequence: the user lets LaTeX draw.}
  \label{fig:built-seq-consent}
\end{figure}
```

*Figure: Sequence: the user lets LaTeX draw.*

**The help.** [The module `help`](as-built.the-editor-s-program.md) holds the pages of `docs/help`, which it takes in when the program is built ([FDS-EDIT.HELP-01](../artifacts/FDS/EDIT.HELP.md)). `contents()` lists them for the page's menu, with the version of the release, and `page()` gives one as HTML. Whoever asks first has the `Book` made, which stays. It takes the examples out of all pages, puts each in a chapter of its own at the end of the template's sample, and imports that specification from memory, as any other. So what stands beside an example, a text, a table of types, or an artifact with its relationships, is what reqman makes of it, and an example that names an artifact finds it. `Examples` draws the diagrams among them, in `Drawings` of its own, with the preamble of that specification.

```latex
\begin{figure}[H]
  \begin{adjustbox}{max width=1.35\linewidth, center}
  \begin{tikzpicture}[uml]
    \begin{umlclass}{help}{0, 0}{module}{editor}{help}
      \+ contents(): Help \\
      \+ page(name) \\
      \- book() \\
    \end{umlclass}
    \begin{umlclass}{menu}{7.2, 0}{struct}{api}{Help}
      \+ release: String \\
    \end{umlclass}
    \begin{umlclass}{topic}{13, 0}{struct}{api}{Topic}
      \+ name: String \\
      \+ title: String \\
    \end{umlclass}
    \begin{umlclass}{book}{0, -3.4}{struct}{editor::help}{Book}
      \- preamble: String \\
      \- drawings: HashSet<String> \\
      \umlops
      \- read() \\
      \- page(md, first, examples): String \\
      \- gives(example, n): String \\
      \- artifact(a): String \\
      \- document(directory, source): Document \\
    \end{umlclass}
    \begin{umlclass}{helppage}{7.2, -3.4}{struct}{api}{HelpPage}
      \+ name: String \\
      \+ title: String \\
      \+ html: String \\
    \end{umlclass}
    \begin{umlclass}{imported}{13, -5}{struct}{import}{Imported}
      \dots \\
    \end{umlclass}
    \begin{umlclass}{examples}{7.2, -6.6}{struct}{editor::help}{Examples}
      \- 0: Drawings \\
      \umlops
      \+ new(drawings): Examples \\
      \+ draw(source) \\
      \+ stop() \\
      \+ clear() \\
    \end{umlclass}
    \begin{umlclass}{server}{13, -6.6}{struct}{editor::server}{Server}
      \dots \\
    \end{umlclass}
    \umluses{help}{right=8mm}{menu}{gives}
    \umlhas{menu}{right=8mm}{topic}{pages *}
    \umluses{help}{down=8mm}{book}{book()}
    \umlhas{book}{right=8mm}{helppage}{pages *}
    \umlhas[pos=0.78]{book}{right=22mm}{imported}{imported}
    \umlhas{server}{left=8mm}{examples}{examples}
  \end{tikzpicture}
  \end{adjustbox}
  \caption{Classes: the help and its examples.}
  \label{fig:built-help}
\end{figure}
```

*Figure: Classes: the help and its examples.*

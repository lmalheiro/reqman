//! The help on reqman and on the LaTeX of a specification, which each release
//! carries with it (ADR-EDIT.HELP-01). Its pages are Markdown under
//! `docs/help`. A block of code marked `latex` in one is an example: the page
//! shows its source, and beside it what the document makes of it.
//!
//! The examples stand in a specification of their own, which is in memory
//! alone: the sample of a new one (ADR-EDIT.SAMPLE-01), with a chapter for
//! each example after its own. So they read, refer and draw alike whatever
//! specification is open.

// IMP-EDITOR.HELP-01: satisfy FDS-EDIT.HELP-01 partial: steps 1, 3, 4 and 6, and the failures; the page of the clients does the rest, in page/help.rs of reqman-ui

use crate::bench::Project;
use crate::drawing::{Document, Drawings};
use crate::overview::{Card, Overview};
use crate::{start, text};
use reqman_api as api;
use reqman_core::check;
use reqman_core::model::{Artifact, ObTarget};
use reqman_core::render::{escape_html, markdown_to_html};
use reqman_import::label::Home;
use reqman_import::{Block, Imported, Options, convert, import, source};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

/// The pages in their order, by the names of their files. The first line of
/// each is its title.
const PAGES: [(&str, &str); 7] = [
    ("getting-started", include_str!("../../../docs/help/getting-started.md")),
    ("clients", include_str!("../../../docs/help/clients.md")),
    ("model", include_str!("../../../docs/help/model.md")),
    ("artifacts", include_str!("../../../docs/help/artifacts.md")),
    ("text", include_str!("../../../docs/help/text.md")),
    ("diagrams", include_str!("../../../docs/help/diagrams.md")),
    ("agents", include_str!("../../../docs/help/agents.md")),
];

/// What the menu of help lists.
pub fn contents() -> api::Help {
    let title = |(name, text): &(&str, &str)| api::Topic { name: name.to_string(), title: titled(text).0.to_string() };
    api::Help { release: env!("CARGO_PKG_VERSION").to_string(), pages: PAGES.iter().map(title).collect() }
}

/// A page of the help, if there is one of this name.
pub fn page(name: &str) -> Option<Result<api::HelpPage, String>> {
    PAGES.iter().find(|(n, _)| *n == name)?;
    Some(book().as_ref().map(|b| b.pages[name].clone()).map_err(String::clone))
}

/// Draws the examples, with the preamble of a new specification.
pub struct Examples(Drawings);

impl Examples {
    pub fn new(drawings: Drawings) -> Examples {
        Examples(drawings)
    }

    /// The picture of one, if the help has it.
    pub fn draw(&self, source: &str) -> Option<api::Drawing> {
        let book = book().as_ref().ok().filter(|b| b.drawings.contains(source))?;
        Some(self.0.draw(&book.document(self.0.bench().own(), source), source))
    }

    pub fn stop(&self) {
        self.0.stop();
    }

    pub fn clear(&self) {
        self.0.clear();
    }
}

/// The help, read.
struct Book {
    pages: BTreeMap<&'static str, api::HelpPage>,
    /// The specification that the examples stand in.
    imported: Imported,
    /// What its main file says before the document.
    preamble: String,
    /// The drawings of the examples, by their sources.
    drawings: HashSet<String>,
}

/// The help is the same all the time that the program runs.
fn book() -> &'static Result<Book, String> {
    static BOOK: OnceLock<Result<Book, String>> = OnceLock::new();
    BOOK.get_or_init(Book::read)
}

/// The title of a page, and what follows it.
fn titled(text: &str) -> (&str, &str) {
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    (first.trim_start_matches('#').trim(), rest)
}

/// The examples of a page.
fn examples(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    while lines.any(|l| l == "```latex") {
        out.push(lines.by_ref().take_while(|l| *l != "```").collect::<Vec<_>>().join("\n"));
    }
    out
}

/// Whether an example declares types, which stand before the document.
fn declares(example: &str) -> bool {
    example.lines().all(|l| l.starts_with("\\reqmantype"))
}

/// The files of the specification that the examples stand in, the main one
/// first.
fn files(examples: &[String]) -> Vec<(String, String)> {
    const ENDS: &str = "\\end{document}";
    let mut files = start::files("notes", "Notes");
    let (mut types, mut chapters) = (String::new(), String::new());
    for (n, example) in examples.iter().enumerate() {
        if declares(example) {
            types.push_str(&format!("{example}\n"));
        } else {
            chapters.push_str(&format!("\\chapter{{Example {n}}}\n{example}\n\n"));
        }
    }
    let main = &mut files[0].1;
    // Types come in the order of their declarations: the sample's first.
    *main = main.replace("\\maketitle", &format!("{types}\\maketitle"));
    *main = main.replace(ENDS, &format!("{chapters}{ENDS}"));
    files
}

impl Book {
    fn read() -> Result<Book, String> {
        let texts: Vec<(&str, String)> = PAGES.iter().map(|(name, t)| (*name, t.replace("\r\n", "\n"))).collect();
        let of_page: Vec<Vec<String>> = texts.iter().map(|(_, t)| examples(t)).collect();
        let all: Vec<String> = of_page.concat();
        let files = files(&all);
        let (main, preamble) = &files[0];
        let end = preamble.find("\\begin{document}").unwrap_or(preamble.len());
        let preamble = preamble[..end].to_string();
        let read = |path: &str| {
            let found = files.iter().find(|(p, _)| p == path);
            found.map(|(_, text)| text.clone()).ok_or_else(|| format!("the sample holds no {path}"))
        };
        let imported = import(main, &read, &Options { keep_labels: true, ..Default::default() })?;
        let mut book = Book { pages: BTreeMap::new(), imported, preamble, drawings: HashSet::new() };
        book.drawings = all.iter().flat_map(|e| convert::drawings(e)).map(|d| d.source).collect();
        let mut n = 0;
        for ((name, text), examples) in texts.iter().zip(&of_page) {
            let (title, rest) = titled(text);
            let html = book.page(rest, n, examples);
            n += examples.len();
            let page = api::HelpPage { name: name.to_string(), title: title.to_string(), html };
            book.pages.insert(name, page);
        }
        Ok(book)
    }

    /// A page as HTML, whose first example is the `first` of all.
    fn page(&self, md: &str, first: usize, examples: &[String]) -> String {
        const OPENS: &str = "<pre><code class=\"language-latex\">";
        const ENDS: &str = "</code></pre>";
        let mut html = markdown_to_html(md, "", &self.imported.state);
        // The pages name one another by their files, as they do in the
        // repository.
        for (name, _) in PAGES {
            html = html.replace(&format!("href=\"{name}.md\""), &format!("href=\"#help={name}\""));
        }
        let mut pieces = html.split(OPENS);
        let mut out = pieces.next().unwrap_or_default().to_string();
        for (i, piece) in pieces.enumerate() {
            let (source, rest) = piece.split_once(ENDS).unwrap_or((piece, ""));
            let gives = examples.get(i).map(|e| self.gives(e, first + i)).unwrap_or_default();
            out.push_str(&format!(
                "<div class=\"example\"><pre class=\"source\"><code>{source}{ENDS}<div class=\"gives\">{gives}</div></div>{rest}"
            ));
        }
        out
    }

    /// What the document makes of the n-th example.
    fn gives(&self, example: &str, n: usize) -> String {
        if declares(example) {
            let declared = |prefix: &str| example.contains(&format!("\\reqmantype{{{prefix}}}"));
            return text::types(&self.imported, &|t| declared(&t.prefix));
        }
        let name = format!("example-{n}");
        let blocks = self.imported.blocks.get(&name).map(Vec::as_slice).unwrap_or_default();
        let artifacts = blocks.iter().filter_map(|b| match b {
            Block::Artifact(key) => self.imported.state.get(key),
            _ => None,
        });
        let artifacts: String = artifacts.map(|a| self.artifact(a)).collect();
        if !artifacts.is_empty() {
            return artifacts;
        }
        let body = self.imported.state.sections.get(&name).map(|s| s.body.as_str()).unwrap_or_default();
        inert(&text::html(body, &Home::Section(name), &self.imported))
    }

    /// An artifact as the document sets it out, with its relationships and
    /// what must cover it.
    fn artifact(&self, a: &Artifact) -> String {
        let st = &self.imported.state;
        let row = |label: &str, what: &str| format!("<dt>{label}</dt><dd>{what}</dd>");
        let mut ties = String::new();
        for r in &a.relationships {
            ties.push_str(&row(r.kind.outgoing_label(), &r.target.to_string()));
        }
        for o in &a.obligations {
            let kind = reqman_core::model::RelKind::parse(&o.kind).map_or(o.kind.as_str(), |k| k.incoming_label());
            let target = match &o.target {
                ObTarget::Type(prefix) => format!("any {prefix}"),
                ObTarget::Artifact(id) => id.to_string(),
            };
            let note = o.note.as_ref().map(|n| format!(": {}", escape_html(n))).unwrap_or_default();
            ties.push_str(&row(&format!("must be {kind}"), &format!("{target}{note}")));
        }
        if let Some(reason) = &a.terminal {
            ties.push_str(&row("needs nothing further", &escape_html(reason)));
        }
        let home = Home::Artifact(a.key().clone());
        format!(
            "<article class=\"given\"><p class=\"kind\">«{}» · {}</p><h4>{} {}</h4>{}<dl>{ties}</dl></article>",
            escape_html(&text::stereotype(&self.imported, &st.stereotype_of(a))),
            a.status.name(),
            a.id,
            escape_html(&a.title),
            inert(&text::html(&a.body, &home, &self.imported)),
        )
    }

    /// What LaTeX needs to draw an example, given the directory of reqman's
    /// own packages: it reads no other file.
    fn document(&self, directory: std::path::PathBuf, source: &str) -> Document {
        let st = &self.imported.state;
        let markers = HashMap::new();
        let card = |a: &Artifact| Card {
            title: source::escape(&a.title),
            met: (!a.obligations.is_empty())
                .then(|| a.obligations.iter().all(|o| check::obligation_met(st, &markers, a, o))),
            stereotype: st.stereotype_of(a),
        };
        Document {
            preamble: self.preamble.clone(),
            // reqman's own, all of it.
            project: Project { root: directory.clone(), directory, trusted: true, ..Default::default() },
            names: None,
            overview: Overview::drawn(source, None, st, &card),
        }
    }
}

/// A text of the examples without the links within their specification,
/// which is not the one that is open. Its links to the web stay.
fn inert(html: &str) -> String {
    let mut pieces = html.split("<a ");
    let mut out = pieces.next().unwrap_or_default().to_string();
    for piece in pieces {
        let (tag, rest) = piece.split_once('>').unwrap_or((piece, ""));
        let (words, after) = rest.split_once("</a>").unwrap_or((rest, ""));
        if tag.contains("href=\"http") || tag.contains("href=\"mailto") {
            out.push_str(&format!("<a {tag}>{words}</a>{after}"));
        } else {
            out.push_str(&format!("<span class=\"named\">{words}</span>{after}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    // IMP-TEST.HELP-01: satisfy TC-EDIT.HELP-01 partial: step 2, and of step 4 what each page holds and the release; keys.rs of reqman-ui has step 3, tests/shared.rs asks for the pages as a reader, and steps 1 and 5 need a person at a client

    use super::*;
    use reqman_git::programs;

    fn read() -> &'static Book {
        book().as_ref().unwrap()
    }

    /// Whether this machine has the programs, and says which it lacks.
    fn has(names: &[&str]) -> bool {
        let lacks = names.iter().find(|p| programs::find(p).is_none());
        lacks.inspect(|p| eprintln!("Not checked: no {p}")).is_none()
    }

    fn all() -> Vec<String> {
        PAGES.iter().flat_map(|(_, text)| examples(&text.replace("\r\n", "\n"))).collect()
    }

    #[test]
    fn the_menu_lists_the_pages_in_their_order_and_names_the_release() {
        let help = contents();
        let titles: Vec<&str> = help.pages.iter().map(|p| p.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Getting started",
                "Using the clients",
                "The model",
                "Artifacts and relationships",
                "Text, formulas and references",
                "Diagrams",
                "Working with coding agents",
            ]
        );
        assert_eq!(help.release, env!("CARGO_PKG_VERSION"));
        for topic in &help.pages {
            let page = page(&topic.name).unwrap().unwrap();
            assert_eq!((&page.name, &page.title), (&topic.name, &topic.title));
            // Its links lead to pages of the help, or to the web.
            assert!(!page.html.contains("Not followed"), "{}", page.html);
            assert!(!page.html.contains("class=\"missing\""), "{}", page.html);
            for link in page.html.split("href=\"").skip(1) {
                let to = link.split('"').next().unwrap();
                let known = to.strip_prefix("#help=").is_some_and(|name| PAGES.iter().any(|(n, _)| *n == name));
                assert!(known || to.starts_with("https://"), "{to}");
            }
        }
        assert!(page("nothing").is_none());
        assert!(page("../model").is_none());
    }

    #[test]
    fn the_examples_keep_the_rules_that_the_help_tells() {
        let book = read();
        let i = &book.imported;
        assert!(i.unknown.is_empty(), "{:?}", i.unknown);
        assert!(i.missing.is_empty(), "{:?}", i.missing);
        assert!(i.warnings.is_empty(), "{:?}", i.warnings);
        let read = check::Input { state: &i.state, label: String::new(), format: &[], citations: &[], marks: None };
        let breaches: Vec<_> =
            check::check(&read).diagnostics.into_iter().filter(|d| d.rule != "coverage.unmet").collect();
        assert!(breaches.is_empty(), "{breaches:#?}");
    }

    #[test]
    fn each_construct_has_an_example_and_what_that_gives() {
        let examples = all().join("\n");
        for construct in [
            "\\reqmantype{",
            "\\begin{requirement}{",
            "\\deriveReqt{",
            "\\refine{",
            "\\satisfy{",
            "\\verify{",
            "\\trace{",
            "\\copies{",
            "\\conflictsWith{",
            "\\reqcover{",
            "\\reqexpect{",
            "\\reqterminal[",
            "\\reqref{",
            "\\ref{fig:",
            "\\ref{tab:",
            "\\hyperref[",
            "\\emph{",
            "\\begin{itemize}",
            "\\begin{enumerate}",
            "\\begin{table}",
            "\\texttt{",
            "\\begin{verbatim}",
            "\\(",
            "\\[",
            "\\localreqdiagram*{",
            "\\reqdomaindiagram{",
            "\\reqoverviewdiagram",
            "\\begin{umlclass}",
            "\\umlpackage",
            "\\begin{sequencediagram}",
            "\\mess{",
            "\\umlstate",
            "\\node[ask]",
        ] {
            assert!(examples.contains(construct), "{construct}");
        }
        let gives = |name: &str| -> Vec<String> {
            let html = page(name).unwrap().unwrap().html;
            html.split("<div class=\"gives\">")
                .skip(1)
                .map(|g| g.split("</div></div>").next().unwrap().into())
                .collect()
        };
        for (name, _) in PAGES {
            for (n, given) in gives(name).iter().enumerate() {
                assert!(!given.trim().is_empty(), "{name}, example {n}");
            }
        }
        let artifacts = gives("artifacts");
        for words in ["«stakeholder requirement» · draft", "<h4>HLR-", "<dt>must be refined by</dt><dd>any UC</dd>"]
        {
            assert!(artifacts[0].contains(words), "{words}: {}", artifacts[0]);
        }
        assert!(artifacts[1].contains("<td>RSK</td>") && !artifacts[1].contains("<td>HLR</td>"), "{}", artifacts[1]);
        assert!(gives("text").iter().any(|g| g.contains("<math")), "a formula is set");
        assert!(gives("diagrams").iter().all(|g| g.contains("<pre class=\"drawing\">")), "each is drawn");
    }

    #[test]
    fn every_example_draws_without_an_error() {
        if !has(&["pdflatex", "pdftocairo", "python3", "dot"]) {
            return;
        }
        let examples = Examples::new(Drawings::new());
        assert_eq!(examples.draw("\\begin{tikzpicture}\\end{tikzpicture}"), None);
        let sources: Vec<&String> = read().drawings.iter().collect();
        assert!(sources.len() >= 9, "{sources:?}");
        // The first dumps the preamble, and the others start from it.
        let draw = |source: &str| match examples.draw(source).unwrap() {
            api::Drawing::Picture(p) => {
                assert!(p.width > 60.0 && p.height > 20.0, "{source}: {} x {}", p.width, p.height)
            }
            api::Drawing::Unable(why) if why.contains("not on this machine") => eprintln!("Not checked: {why}"),
            other => panic!("{source}: {other:?}"),
        };
        draw(sources[0]);
        std::thread::scope(|s| {
            for part in sources[1..].chunks(4) {
                s.spawn(move || part.iter().for_each(|source| draw(source)));
            }
        });
    }

    #[test]
    fn latex_builds_a_document_that_holds_every_example() {
        if !has(&["pdflatex"]) {
            return;
        }
        let place = tempfile::tempdir().unwrap();
        for (path, text) in files(&all()) {
            let file = place.path().join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        let out = programs::command("pdflatex")
            .args(["-interaction=nonstopmode", "-halt-on-error", "notes.tex"])
            .current_dir(place.path().join("docs"))
            .env_remove("TEXINPUTS")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{}", &said[said.find("\n!").unwrap_or_default()..]);
    }
}

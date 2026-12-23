//! What the labels of a specification stand at, and what a reference to one
//! says.
//!
//! LaTeX puts a number where a text refers to a label, and only LaTeX knows
//! which: `reqman.sty` gives every artifact a numbered figure, and classes and
//! packages count in ways of their own. A reference here says a name instead,
//! which the sources hold: the title of a section, or the words that open a
//! caption.

use crate::convert::{self, Converter, Reference};
use crate::latex;
use reqman_core::format;
use reqman_core::ident::{Ident, Key};
use std::cell::LazyCell;
use std::collections::BTreeMap;

/// The text that holds a label.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Home {
    Artifact(Key),
    /// A section, by its name.
    Section(String),
}

impl Home {
    /// The path of its file in the specification.
    pub fn path(&self) -> String {
        match self {
            Home::Artifact(key) => format::artifact_path(key),
            Home::Section(name) => format::section_path(name),
        }
    }
}

/// What a label stands at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    pub home: Home,
    /// Plain text, with code between grave accents, as in the caption.
    pub name: String,
    /// The figure or the table. A label without one stands for the text that
    /// holds it.
    pub float: Option<Float>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Float {
    /// `Figure` or `Table`, where its environment says so.
    pub kind: &'static str,
    pub caption: String,
    /// Which of the captions that the text shows is its own, or that of the
    /// figure it is a part of.
    pub shown: Option<usize>,
    /// Which drawing of the text it is, and the LaTeX of that.
    pub drawing: Option<(usize, String)>,
}

impl Label {
    /// What a text says in the place of the number.
    pub fn words(&self) -> String {
        match (&self.home, &self.float) {
            // An identifier needs no quotes.
            (Home::Artifact(_), None) => self.name.clone(),
            _ => format!("“{}”", self.name),
        }
    }
}

/// A label as the sources set it.
#[derive(Clone, Debug)]
struct Set {
    home: Home,
    /// The title of the section, or the identifier of the artifact.
    name: String,
    /// What `\reqid` and `\reqdesc` stand for there.
    names: Option<(String, String)>,
    caption: Option<Caption>,
}

impl Set {
    /// What LaTeX's `\autoref` puts before the number.
    fn kind(&self) -> &'static str {
        match (&self.caption, &self.home) {
            (Some(c), _) => c.kind,
            (None, Home::Section(_)) => "Section",
            // An identifier says what it is.
            (None, Home::Artifact(_)) => "",
        }
    }
}

/// The caption that a label is for, in LaTeX.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Caption {
    kind: &'static str,
    text: String,
    /// The other form that `\caption[...]` gives, for the list of figures.
    short: Option<String>,
    shown: Option<usize>,
    drawing: Option<(usize, String)>,
}

/// The labels of a specification.
#[derive(Clone, Debug, Default)]
pub struct Labels {
    set: BTreeMap<String, Set>,
    /// How many captions and drawings each section showed so far, whose text
    /// comes in several parts.
    passed: BTreeMap<String, (usize, usize)>,
}

impl Labels {
    /// Notes the labels of the next part of a section's text.
    pub(crate) fn add_section(&mut self, text: &str, name: &str, title: &str) {
        let shown = Shown::of(text);
        let (captions, drawings) = self.passed.entry(name.to_string()).or_default();
        for (label, mut caption) in find(text, || &shown) {
            if let Some(c) = &mut caption {
                c.shown = c.shown.map(|n| n + *captions);
                c.drawing = c.drawing.take().map(|(n, source)| (n + *drawings, source));
            }
            let home = Home::Section(name.to_string());
            self.set.insert(label, Set { home, name: title.to_string(), names: None, caption });
        }
        *captions += shown.floats.iter().map(|f| f.captions.len()).sum::<usize>();
        *drawings += shown.drawings.len();
    }

    /// Notes a label that stands at a section's heading.
    pub(crate) fn add_heading(&mut self, label: &str, name: &str, title: &str) {
        let home = Home::Section(name.to_string());
        self.set.insert(label.trim().to_string(), Set { home, name: title.to_string(), names: None, caption: None });
    }

    /// Notes the labels of an artifact's body, and the one that `reqman.sty`
    /// gives the artifact.
    pub(crate) fn add_artifact(&mut self, text: &str, id: &Ident, title: &str) {
        let set = |caption| Set {
            home: Home::Artifact(id.key.clone()),
            name: id.to_string(),
            names: Some((id.to_string(), title.to_string())),
            caption,
        };
        self.set.insert(format!("req:{id}"), set(None));
        // Most have no label.
        let shown = LazyCell::new(|| Shown::of(text));
        for (label, caption) in find(text, || &shown) {
            self.set.insert(label, set(caption));
        }
    }

    /// Whether any text sets a label.
    pub fn holds(&self, label: &str) -> bool {
        self.set.contains_key(label)
    }

    /// What a label stands at, if any text sets it.
    pub fn get(&self, label: &str) -> Option<Label> {
        // A caption may refer to another, whose own references say no more
        // than their labels.
        self.read(label, 2)
    }

    fn read(&self, label: &str, deep: usize) -> Option<Label> {
        let set = self.set.get(label).filter(|_| deep > 0)?;
        let Some(c) = &set.caption else {
            return Some(Label { home: set.home.clone(), name: set.name.clone(), float: None });
        };
        let plain = |latex: &str| {
            let refer = |l: &str| {
                let words = self.read(l, deep - 1)?.words();
                Some(Reference { target: String::new(), words, kind: self.set[l].kind() })
            };
            let mut c = Converter { reqid: set.names.clone(), ..Converter::new(String::new(), &|_| None, &refer) };
            convert::normalize(&c.inline(latex, true))
        };
        let caption = plain(&c.text);
        let short = c.short.as_deref().map(plain).filter(|s| !s.is_empty());
        let name = short.map(|s| s.trim_end_matches('.').to_string()).unwrap_or_else(|| opening(&caption));
        Some(Label {
            home: set.home.clone(),
            name: if name.is_empty() { label.to_string() } else { name },
            float: Some(Float { kind: c.kind, caption, shown: c.shown, drawing: c.drawing.clone() }),
        })
    }

    /// The labels that stand at the captions of a text, with which each is.
    pub fn at_captions<'a>(&'a self, home: &'a Home) -> impl Iterator<Item = (&'a str, usize)> {
        let here = self.set.iter().filter(move |(_, s)| s.home == *home);
        here.filter_map(|(label, s)| Some((label.as_str(), s.caption.as_ref()?.shown?)))
    }

    /// How a reference to a label reads in Markdown that is there to stay: by
    /// name, with the file that holds it.
    pub(crate) fn by_name(&self, label: &str) -> Option<Reference> {
        let at = self.get(label)?;
        Some(Reference { target: at.home.path(), words: convert::escape(&at.words()), kind: self.set[label].kind() })
    }

    /// How it reads in Markdown whose reader asks for the name: by the label
    /// itself, so that the text is the same whatever the caption says now.
    pub(crate) fn by_label(&self, label: &str) -> Reference {
        let kind = self.set.get(label).map_or("", Set::kind);
        Reference { target: address(label), words: convert::escape(label), kind }
    }
}

/// What the address of a label starts with.
pub const ADDRESS: &str = "#label/";

/// The target of a link to a label.
pub fn address(label: &str) -> String {
    let mut out = ADDRESS.to_string();
    for b in label.bytes() {
        match b {
            b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' | b':' | b'.' | b'-' | b'_' => out.push(b.into()),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The label that an address names.
pub fn addressed(target: &str) -> Option<String> {
    let mut rest = target.strip_prefix(ADDRESS)?.bytes();
    let mut out = Vec::new();
    while let Some(b) = rest.next() {
        out.push(match b {
            b'%' => u8::from_str_radix(&String::from_utf8(vec![rest.next()?, rest.next()?]).ok()?, 16).ok()?,
            _ => b,
        });
    }
    String::from_utf8(out).ok()
}

/// How long a name may be that holds a comma, and any name.
const SHORT: usize = 40;
const LONG: usize = 60;

/// The words that open a caption, up to where it goes into detail.
fn opening(caption: &str) -> String {
    let length = |text: &str| text.chars().filter(|c| *c != '`').count();
    // Nothing within code or quotes is the end.
    let mut inside = Inside::default();
    let (mut end, mut comma) = (caption.len(), None);
    let mut before = ' ';
    for (i, c) in caption.char_indices() {
        let mut after = caption[i + c.len_utf8()..].chars();
        let ends = after.next().is_none_or(char::is_whitespace);
        let stops = match c {
            _ if inside.after(c) || i == 0 => false,
            ',' => {
                comma = comma.or(ends.then_some(i));
                false
            }
            // One within a sentence ends an abbreviation.
            '.' => ends && !after.next().is_some_and(char::is_lowercase),
            ':' | ';' | '?' | '!' => ends,
            '(' | '[' | '–' => before.is_whitespace(),
            '—' => true,
            _ => false,
        };
        if stops {
            end = i;
            break;
        }
        before = c;
    }
    let mut name = caption[..end].trim_end();
    if let Some(comma) = comma.filter(|_| length(name) > SHORT) {
        name = &name[..comma];
    }
    if length(name) <= LONG {
        return name.to_string();
    }
    let mut inside = Inside::default();
    let gaps = name.char_indices().filter(|(_, c)| !inside.after(*c) && c.is_whitespace()).map(|(i, _)| i);
    match gaps.take_while(|&i| length(&name[..i]) <= LONG).last() {
        Some(cut) => format!("{}…", name[..cut].trim_end_matches([',', ' '])),
        // A word longer than that is whole.
        None => name.to_string(),
    }
}

/// Whether a text is within code or quotes, character by character.
#[derive(Default)]
struct Inside {
    code: bool,
    quotes: usize,
}

impl Inside {
    /// Goes past a character.
    fn after(&mut self, c: char) -> bool {
        match c {
            '`' => self.code = !self.code,
            '“' if !self.code => self.quotes += 1,
            '”' if !self.code => self.quotes = self.quotes.saturating_sub(1),
            _ => {}
        }
        self.code || self.quotes > 0
    }
}

/// A macro of the toolchain that sets a label of its own: its name, that
/// label, and the kind and the caption of what the label stands at.
type Generated = (&'static str, &'static str, &'static str, &'static str);

/// The table of the declared types.
pub const TYPES: Generated = (
    "includereqstereotypes",
    "tab:sysml-requirement-stereotypes",
    "Table",
    "Artifact types and their stereotypes",
);

const GENERATED: &[Generated] =
    &[TYPES, ("includetracingreport", "sec:tracing-report", "Section", "Traceability Report")];

/// Those that take the label first and the caption last, with the number of
/// their arguments in braces.
const DIAGRAMS: &[(&str, usize)] = &[("localreqdiagram", 3), ("localreqdiagrams", 4)];

/// What the captions in an environment are for.
fn kind_of(env: &str) -> Option<&'static str> {
    match env.trim_end_matches('*') {
        e if e.ends_with("figure") => Some("Figure"),
        e if e.ends_with("table") || e == "xltabular" => Some("Table"),
        _ => None,
    }
}

/// The floats and the drawings that a text shows.
struct Shown {
    floats: Vec<convert::Float>,
    drawings: Vec<convert::Drawing>,
}

impl Shown {
    fn of(text: &str) -> Shown {
        Shown { floats: convert::floats(text), drawings: convert::drawings(text) }
    }

    /// Which of the captions is that of a label, or that of the figure which
    /// the label's is a part of.
    fn caption(&self, at: usize) -> Option<usize> {
        let i = self.floats.iter().position(|f| f.span.contains(&at))?;
        let captions = &self.floats[i].captions;
        // The last that comes before it, or else the next. The one of the
        // whole comes after its parts.
        let part = self.floats[i].parts.iter().any(|p| p.contains(&at));
        let next = captions.iter().position(|c| c.start > at).filter(|_| part);
        let own = next.unwrap_or_else(|| captions.iter().filter(|c| c.start < at).count().saturating_sub(1));
        let before: usize = self.floats[..i].iter().map(|f| f.captions.len()).sum();
        (!captions.is_empty()).then_some(before + own)
    }
}

/// The labels that a text sets, each with the caption it is for. As for
/// LaTeX, that is the last one before it in the environments that are still
/// open. A label that comes before the caption of its float is taken to be
/// for that one all the same.
fn find<'a>(text: &str, shown: impl Fn() -> &'a Shown) -> Vec<(String, Option<Caption>)> {
    // Most texts set none.
    if !["\\label", "\\include", "\\localreqdiagram", "\\reqdomaindiagram"].iter().any(|m| text.contains(m)) {
        return Vec::new();
    }
    // Each with where it stands, if that is in an environment.
    let mut found: Vec<(Option<usize>, String, Option<usize>)> = Vec::new();
    let mut captions: Vec<Caption> = Vec::new();
    // The kind of float that each open environment is in, and the last
    // caption there. The text itself is none.
    let mut open: Vec<(&'static str, Option<usize>)> = vec![("", None)];
    // The labels that wait for a caption.
    let mut early: Vec<usize> = Vec::new();
    let caption = |kind, text: &str, short: Option<&str>| Caption {
        kind,
        text: text.to_string(),
        short: short.map(str::to_string),
        shown: None,
        drawing: None,
    };
    let mut i = 0;
    while let Some(at) = text[i..].find('\\').map(|p| p + i) {
        let Some((name, after)) = latex::macro_at(text, at) else { break };
        i = after;
        let (kind, last) = *open.last().expect("the text itself is open");
        let inside = open.len() > 1;
        match name {
            "begin" => {
                let Some((env, content)) = latex::arg(text, after) else { continue };
                i = content;
                match latex::environment(text, at, env).filter(|_| env == "verbatim") {
                    Some((_, _, end)) => i = end,
                    None => open.push((kind_of(env).unwrap_or(kind), last)),
                }
            }
            "end" => {
                i = latex::arg(text, after).map_or(after, |(_, e)| e);
                if open.len() > 1 {
                    open.pop();
                }
                if open.last().is_some_and(|(kind, _)| kind.is_empty()) {
                    early.clear();
                }
            }
            "caption" | "captionof" => {
                let mut kind = kind;
                let mut at = after + usize::from(text[after..].starts_with('*'));
                if name == "captionof" {
                    let Some((of, e)) = latex::arg(text, at) else { continue };
                    (kind, at) = (kind_of(of).unwrap_or(kind), e);
                }
                let (short, at) = latex::opt_arg(text, at).map_or((None, at), |(s, e)| (Some(s), e));
                let Some((words, _)) = latex::arg(text, at) else { continue };
                captions.push(caption(kind, words, short));
                let this = Some(captions.len() - 1);
                open.last_mut().expect("the text itself is open").1 = this;
                for label in early.drain(..) {
                    found[label].2 = this;
                }
                // Its words may hold the label.
                i = at;
            }
            "label" => {
                let Some((label, end)) = latex::arg(text, after) else { continue };
                i = end;
                if last.is_none() && !kind.is_empty() {
                    early.push(found.len());
                }
                found.push((inside.then_some(at), label.trim().to_string(), last));
            }
            _ => {
                if let Some((_, label, kind, words)) = GENERATED.iter().find(|(m, ..)| *m == name) {
                    captions.push(caption(kind, words, None));
                    found.push((inside.then_some(at), label.to_string(), Some(captions.len() - 1)));
                } else if let Some((_, n)) = DIAGRAMS.iter().find(|(m, _)| *m == name) {
                    let (args, end) = convert::arguments_at(text, after, *n);
                    if let ([label, .., words], true) = (args.as_slice(), args.len() == *n) {
                        captions.push(caption("Figure", words, None));
                        found.push((inside.then_some(at), label.trim().to_string(), Some(captions.len() - 1)));
                    }
                    i = end;
                } else if name == convert::DOMAIN {
                    // `\reqdomaindiagram[width]{DOMAIN}{caption}` labels its
                    // figure with the domain, and says which it is where the
                    // caption is empty, as reqman.sty does.
                    let (args, end) = convert::arguments_at(text, after, 2);
                    if let [domain, words] = args.as_slice() {
                        let domain = domain.trim();
                        let default = format!("The domain {domain}: its artifacts and the relationships between them.");
                        let words = if words.trim().is_empty() { &default } else { *words };
                        captions.push(caption("Figure", words, None));
                        found.push((inside.then_some(at), format!("domain-{domain}"), Some(captions.len() - 1)));
                    }
                    i = end;
                }
            }
        }
    }
    let caption = |at: Option<usize>, i: usize| {
        let mut c = captions[i].clone();
        if let Some(at) = at {
            let shown = shown();
            let drawing = shown.drawings.iter().enumerate().find(|(_, d)| d.span.contains(&at));
            c.shown = shown.caption(at);
            c.drawing = drawing.map(|(n, d)| (n, d.source.clone()));
        }
        c
    };
    found.into_iter().map(|(at, label, c)| (label, c.map(|i| caption(at, i)))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICTURE: &str = "\\begin{tikzpicture}\\node {a};\\end{tikzpicture}";

    fn labels(text: &str) -> Labels {
        let mut labels = Labels::default();
        labels.add_section(&latex::strip_comments(text), "x", "The Section");
        labels
    }

    fn name(caption: &str) -> String {
        let text = format!("\\begin{{figure}}{PICTURE}\\caption{caption}\\label{{fig:x}}\\end{{figure}}");
        labels(&text).get("fig:x").unwrap().name
    }

    #[test]
    fn a_name_is_what_a_caption_opens_with() {
        assert_eq!(name("{System context of \\texttt{a\\_tool}.}"), "System context of `a_tool`");
        assert_eq!(name("{A plain hit: no lock, no writer.}"), "A plain hit");
        assert_eq!(name("{A request (\\emph{follower}). The rest.}"), "A request");
        assert_eq!(name("{Proxy, cache and storage}"), "Proxy, cache and storage");
        assert_eq!(
            name("{A cache miss, driven by the proxy and mediated by the cache, which alone (it does) hands it out.}"),
            "A cache miss"
        );
        assert_eq!(name("{Hits vs. misses of \\texttt{get(a, b): c} in v1.2 --- all of them}"), "Hits vs. misses of `get(a, b): c` in v1.2");
        assert_eq!(
            name("{Path for a key whose combined hash in hexadecimal digits is \\texttt{a1b2c3d4e5f6\\dots}.}"),
            "Path for a key whose combined hash in hexadecimal digits is…"
        );
        // An author may give another.
        assert_eq!(name("[Short \\emph{one}.]{A long one}"), "Short one");
        assert_eq!(name("[]{A long one}"), "A long one");
        assert_eq!(name("{}"), "fig:x");
    }

    #[test]
    fn a_label_is_for_the_caption_that_latex_would_number() {
        let found = labels(&format!(
            "\\label{{sec:here}}\n\\begin{{figure}}[H]\n\\begin{{subfigure}}{{3cm}}{PICTURE}\\caption{{One.}}\
             \\label{{a}}\\end{{subfigure}}\n\\begin{{subfigure}}{{3cm}}\\caption{{Two.}}\\label{{b}}\
             \\end{{subfigure}}\n\\caption{{Both: one, and two.}}\\label{{both}}\n\\end{{figure}}\n\
             \\begin{{table}}\\label{{early}}\\caption{{Early\\label{{inside}}}}\\end{{table}}\n\
             \\begin{{center}}\\captionof{{table}}{{Loose}}\\label{{loose}}\\end{{center}}\n\
             \\begin{{figure}}{PICTURE}\\label{{bare}}\\end{{figure}}\\label{{after}}"
        ));
        let float = |l: &str| {
            let f = found.get(l).unwrap().float;
            f.map(|f| (f.kind, f.caption, f.shown, f.drawing.map(|(n, _)| n)))
        };
        let of = |kind, caption: &str, shown, drawing| Some((kind, caption.to_string(), shown, drawing));
        assert_eq!(float("a"), of("Figure", "One.", Some(0), Some(0)));
        assert_eq!(float("b"), of("Figure", "Two.", Some(0), Some(0)));
        assert_eq!(float("both"), of("Figure", "Both: one, and two.", Some(0), Some(0)));
        assert_eq!(float("early"), of("Table", "Early", Some(1), None));
        assert_eq!(float("inside"), of("Table", "Early", Some(1), None));
        assert_eq!(float("loose"), of("Table", "Loose", None, None));
        for outside in ["sec:here", "bare", "after"] {
            assert_eq!(float(outside), None, "{outside}");
            assert_eq!(found.get(outside).unwrap().words(), "“The Section”");
        }
        assert_eq!(found.get("no"), None);
    }

    #[test]
    fn the_toolchain_sets_labels_of_its_own() {
        let found = labels(
            "\\includereqstereotypes\n\\localreqdiagram{d:two}{ABC-X-01; ABC-Y-01}{Two of them}\n\
             \\localreqdiagrams*[0.5\\textwidth]{d:one}{ABC-X-01}{9}{One of them}\n\
             \\reqdomaindiagram[\\linewidth]{STORE}{Where things are kept}\\reqdomaindiagram{FIND}{}",
        );
        assert_eq!(found.get("tab:sysml-requirement-stereotypes").unwrap().words(), "“Artifact types and their stereotypes”");
        assert_eq!(found.get("d:two").unwrap().words(), "“Two of them”");
        assert_eq!(found.get("d:one").unwrap().words(), "“One of them”");
        assert_eq!(found.get("domain-STORE").unwrap().words(), "“Where things are kept”");
        assert_eq!(found.get("domain-FIND").unwrap().words(), "“The domain FIND”");
    }

    #[test]
    fn captions_name_what_they_refer_to() {
        let mut found = labels(
            "\\begin{figure}\\caption{A purge, driven by the proxy.}\\label{a}\\end{figure}\
             \\begin{figure}\\caption{Detail of Figure~\\ref{a}}\\label{b}\\end{figure}\
             \\begin{figure}\\caption{Round \\ref{c}}\\label{c}\\end{figure}",
        );
        let id = Ident::parse("ABC-X-02").unwrap();
        found.add_artifact(
            "\\begin{figure}\\caption{\\reqid{} has Section~\\ref{none}}\\label{d}\\end{figure}\\label{e}",
            &id,
            "Thing",
        );
        assert_eq!(found.get("b").unwrap().name, "Detail of Figure “A purge, driven by the proxy”");
        assert_eq!(opening("What “a: b, c” says of the whole of this, at some length"), "What “a: b, c” says of the whole of this");
        assert_eq!(found.get("c").unwrap().name, "Round “Round c”");
        assert_eq!(found.get("d").unwrap().name, "ABC-X-02 has Section none");
        // A label that stands at no float is for the artifact, as is the one
        // that the package sets.
        for label in ["e", "req:ABC-X-02"] {
            let at = found.get(label).unwrap();
            assert_eq!((at.words(), at.home), ("ABC-X-02".to_string(), Home::Artifact(id.key.clone())));
        }
    }

    #[test]
    fn an_address_holds_any_label() {
        for label in ["fig:cache-miss_seq.1", "my figure (a)", "é|]\"%"] {
            assert_eq!(addressed(&address(label)).as_deref(), Some(label));
        }
        assert_eq!(address("fig:a b"), "#label/fig:a%20b");
        assert_eq!(addressed("#section-x"), None);
        assert_eq!(addressed("#label/a%2"), None);
    }
}

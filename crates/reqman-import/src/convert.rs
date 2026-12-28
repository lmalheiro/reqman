//! LaTeX to Markdown, with the mapping of the predecessor's post-processor,
//! extended to tables (FDS-INTEROP.READ-01). What the mapping cannot
//! express is kept in a fenced block marked as LaTeX, and reported
//! (FRE-INTEROP.LOSSLOCATE-02, FRE-INTEROP.LOSSORIGINAL-02).

// IMP-IMPORT.FORMULA-01: satisfy FDS-VIEW.FORMULA-01 partial: step 1, each formula between dollars, and the text around formulas

use crate::latex::{self, JOIN};
use crate::source;
use std::collections::BTreeSet;
use std::ops::Range;

/// A construct that the import could not express, and kept as LaTeX.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    /// The artifact's identifier, or `section NAME`.
    pub place: String,
    pub file: String,
    pub line: u32,
    pub construct: String,
    pub kept: String,
}

/// Environments and macros that only TeX can draw, kept as LaTeX. A macro
/// comes with the number of its arguments in braces.
pub const LOSS_ENVS: &[&str] = &[
    "tikzpicture", "sequencediagram", "sdblock", "pgfpicture", "tikzcd", "circuitikz", "forest", "picture",
];
const LOSS_MACROS: &[(&str, usize)] = &[
    ("includereqstereotypes", 0),
    ("reqoverviewdiagram", 0),
    ("includetracingreport", 0),
    ("reqdiagram", 2),
    ("localreqdiagram", 3),
    ("localreqdiagrams", 4),
    ("reqdomaindiagram", 2),
    ("includegraphics", 1),
];

/// The macro that shows the domains and what joins them. The toolchain makes
/// that picture of the whole specification, so whoever has LaTeX draw it gives
/// it along.
pub const OVERVIEW: &str = "reqoverviewdiagram";

/// The macro that shows the artifacts of one domain and what joins them,
/// which the toolchain draws from the whole specification as well.
pub const DOMAIN: &str = "reqdomaindiagram";

/// The macro that shows some artifacts, or what lies around them, which the
/// toolchain lays out from the whole specification too.
pub const LOCAL: &str = "localreqdiagram";

/// The macros that show one picture, which LaTeX can draw.
const PICTURES: &[&str] = &["includegraphics", OVERVIEW, DOMAIN, LOCAL];

/// Macros dropped with no argument.
const DROP_BARE: &[&str] = &[
    "noindent", "centering", "raggedright", "raggedleft", "small", "footnotesize", "scriptsize",
    "tiny", "large", "Large", "LARGE", "huge", "normalsize", "bfseries", "itshape", "ttfamily",
    "rmfamily", "sffamily", "normalfont", "hline", "toprule", "midrule", "bottomrule",
    "arraybackslash", "newline", "linebreak", "allowbreak", "smallskip", "medskip", "bigskip",
    "protect", "relax", "nobreak", "clearpage", "newpage", "endhead", "endfirsthead", "endfoot",
    "endlastfoot", "strut", "leavevmode", "maketitle", "appendix", "par", "hfill", "vfill",
    "quad", "qquad", "displaystyle", "sloppy", "fussy", "begingroup", "endgroup",
];

/// Macros dropped with one argument.
const DROP_ONE: &[&str] = &[
    "label", "vspace", "hspace", "phantom", "addvspace", "cline", "pagenumbering", "thispagestyle", "pagestyle", "thanks",
];

/// Macros dropped with several arguments, and how many they take in braces.
const DROP_SEVERAL: &[(&str, usize)] = &[
    ("newcommand", 2),
    ("renewcommand", 2),
    ("providecommand", 2),
    ("setlength", 2),
    ("addtolength", 2),
    ("setcounter", 2),
    ("reqdiaglink", 2),
];

/// The content of a float without its own captions.
fn without_captions(inner: &str) -> String {
    let mut out = inner.to_string();
    for c in captions(inner).0.iter().rev() {
        out.replace_range(c.span.clone(), "");
    }
    out
}

/// The floats, which a drawing often stands in.
pub const FLOATS: &[&str] = &["figure", "figure*", "table", "table*"];

/// Macros that draw an artifact among its neighbours. In an artifact they are
/// dropped, as the predecessor's post-processor does: reqman draws that
/// diagram itself. A Markdown that keeps the labels, the editor's, keeps the
/// one that LaTeX draws there (FDS-EDIT.INSERT-01).
const DROP_IN_ARTIFACT: &[&str] = &["localreqdiagram", "localreqdiagrams"];

/// The macros that `reqman.sty` reads as relationships and obligations.
pub const MODEL_MACROS: &[(&str, usize)] = &[
    ("deriveReqt", 1),
    ("refine", 1),
    ("satisfy", 1),
    ("verify", 1),
    ("trace", 1),
    ("copies", 1),
    ("conflictsWith", 1),
    ("reqcover", 2),
    ("reqexpect", 3),
];

/// What stands in a text for a reference to a label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// Where it leads: a path in the specification, or an address, which
    /// starts with `#`.
    pub target: String,
    pub words: String,
    /// What `\autoref` puts before the words.
    pub kind: &'static str,
}

/// Where the word that opens a caption leads, in a Markdown that keeps the
/// labels: no text but a caption has such a link.
pub const CAPTION: &str = "#caption";

pub struct Converter<'a> {
    /// The path of the file being written, relative to the specification.
    pub from: String,
    /// The path of an artifact's file, by its identifier.
    pub artifact_path: &'a dyn Fn(&str) -> Option<String>,
    /// How a reference to a label reads. One to a label that is none of the
    /// specification's reads as the label does.
    pub label: &'a dyn Fn(&str) -> Option<Reference>,
    /// Whether captions are marked as such, with a link to `CAPTION`.
    pub mark_captions: bool,
    /// Whether the text is the words of a link, which holds no other.
    pub linked: bool,
    /// The identifier and title for `\reqid` and `\reqdesc`.
    pub reqid: Option<(String, String)>,
    pub place: String,
    pub file: String,
    pub base_line: u32,
    pub losses: Vec<Loss>,
    pub unknown: BTreeSet<String>,
}

fn relative(from: &str, to: &str) -> String {
    reqman_core::format::relative_link(from, to)
}

fn unescape_code(text: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    let bytes = text.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            if let Some((name, after)) = latex::macro_at(text, i) {
                match name {
                    "_" | "#" | "%" | "&" | "$" | "{" | "}" | "~" | "^" => out.push_str(name),
                    "textbackslash" => out.push('\\'),
                    "textasciitilde" => out.push('~'),
                    "textasciicircum" => out.push('^'),
                    "textless" => out.push('<'),
                    "textgreater" => out.push('>'),
                    "textbar" => out.push('|'),
                    "dots" | "ldots" | "textellipsis" => out.push('…'),
                    "allowbreak" | "-" | "/" | "," => {}
                    "\\" => out.push(' '),
                    other => {
                        out.push('\\');
                        out.push_str(other);
                    }
                }
                i = after;
                if text[i..].starts_with("{}") {
                    i += 2;
                }
                continue;
            }
        }
        if bytes[i] == b'{' || bytes[i] == b'}' || bytes[i] == JOIN as u8 {
            i += 1;
            continue;
        }
        let c = text[i..].chars().next().expect("char");
        out.push(if c == '~' { ' ' } else { c });
        i += c.len_utf8();
    }
    out
}

/// Plain text as Markdown. What is between grave accents is code in both.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut code = false;
    for c in text.chars() {
        code ^= c == '`';
        if !code && "\\*_[]<>~$".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn code_span(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut fence = "`".to_string();
    while text.contains(&fence) {
        fence.push('`');
    }
    let pad = if text.starts_with('`') || text.ends_with('`') { " " } else { "" };
    format!("{fence}{pad}{text}{pad}{fence}")
}

/// Joins the lines of a paragraph, as TeX reads them.
pub fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut pending_space = false;
    while let Some(c) = chars.next() {
        if c == JOIN {
            while chars.peek().is_some_and(|c| c.is_whitespace()) {
                chars.next();
            }
            continue;
        }
        if c.is_whitespace() || c == latex::BREAK {
            pending_space = true;
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(' ');
        }
        pending_space = false;
        out.push(c);
    }
    out
}

/// Escapes what would start a block at the start of a paragraph.
fn guard_start(par: String) -> String {
    let bytes = par.as_bytes();
    let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && matches!(bytes.get(digits), Some(b'.') | Some(b')')) {
        return format!("{}\\{}", &par[..digits], &par[digits..]);
    }
    match (bytes.first(), bytes.get(1)) {
        (Some(b'-' | b'+' | b'*'), Some(b' ')) | (Some(b'#' | b'>'), _) => format!("\\{par}"),
        _ => par,
    }
}

/// The arguments in braces of a macro that takes `n` of them, after a star and
/// each with the optional ones before it, and the position after them. The
/// macro's name ends at `i`.
pub fn arguments_at(text: &str, i: usize, n: usize) -> (Vec<&str>, usize) {
    let mut end = i + usize::from(text[i..].starts_with('*'));
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        while let Some((_, e)) = latex::opt_arg(text, end) {
            end = e;
        }
        if let Some((a, e)) = latex::arg(text, end) {
            out.push(a);
            end = e;
        }
    }
    (out, end)
}

/// The position after the arguments of a macro whose name ends at `i`.
pub fn after_arguments(text: &str, i: usize, n: usize) -> usize {
    arguments_at(text, i, n).1
}

/// How many arguments a macro takes, if `table` holds it.
fn arguments(table: &[(&str, usize)], name: &str) -> Option<usize> {
    table.iter().find(|(m, _)| *m == name).map(|(_, n)| *n)
}

/// What is kept of a construct: its LaTeX without the comments, the
/// indentation of the text around it and the spaces at the ends of its lines,
/// none of which says anything. Each line stays in its place.
fn kept_source(stripped: &str) -> String {
    let text = stripped.replace(JOIN, "%");
    let mut lines = text.trim().split('\n').map(str::trim_end);
    let mut out = lines.next().unwrap_or_default().to_string();
    let indent = |l: &str| l.len() - l.trim_start_matches([' ', '\t']).len();
    let common = lines.clone().filter(|l| !l.trim().is_empty()).map(indent).min().unwrap_or(0);
    for l in lines {
        out.push('\n');
        out.push_str(l.get(common..).unwrap_or_default());
    }
    out
}

/// Whether LaTeX holds a macro.
pub fn holds(source: &str, name: &str) -> bool {
    let ends = |(p, _)| !source[p + 1 + name.len()..].starts_with(|c: char| c.is_ascii_alphabetic());
    source.match_indices(&format!("\\{name}")).any(ends)
}

/// The domains whose diagrams LaTeX asks for, each once, in its order. A name
/// is that of a domain, letters and digits alone, or none.
pub fn domains(text: &str) -> Vec<String> {
    let masked = source::mask_comments(text);
    let mut out: Vec<String> = Vec::new();
    for (at, _) in masked.match_indices(&format!("\\{DOMAIN}")) {
        let after = at + 1 + DOMAIN.len();
        if masked[after..].starts_with(|c: char| c.is_ascii_alphabetic()) {
            continue;
        }
        let name = arguments_at(&masked, after, 1).0.first().map(|n| n.trim().to_string()).unwrap_or_default();
        let fits = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric());
        if fits && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// A local diagram that LaTeX asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    /// Which names its files, and its figure.
    pub label: String,
    /// The artifacts that it shows, or that it shows what lies around.
    pub ids: Vec<String>,
    /// Whether it shows what lies around them.
    pub star: bool,
}

/// The local diagrams that LaTeX asks for, each label once, in its order. A
/// label is letters, digits, hyphens and dots, since it names files.
pub fn locals(text: &str) -> Vec<Local> {
    let masked = source::mask_comments(text);
    let mut out: Vec<Local> = Vec::new();
    for (at, _) in masked.match_indices(&format!("\\{LOCAL}")) {
        let after = at + 1 + LOCAL.len();
        if masked[after..].starts_with(|c: char| c.is_ascii_alphabetic()) {
            continue;
        }
        let star = masked[after..].starts_with('*');
        let (args, _) = arguments_at(&masked, after, 2);
        let [label, ids] = args.as_slice() else { continue };
        let label = label.trim().to_string();
        let fits = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_');
        let ids: Vec<String> = ids.split([',', ';']).map(|i| i.trim().to_string()).filter(|i| !i.is_empty()).collect();
        if !label.is_empty() && label.chars().all(fits) && !ids.is_empty() && !out.iter().any(|l| l.label == label) {
            out.push(Local { label, ids, star });
        }
    }
    out
}

/// Whether LaTeX can draw this much of the sources by itself, or given the
/// domain overview and the domains' diagrams. What the toolchain's other
/// macros show comes from the rest of the document.
pub fn drawable(source: &str) -> bool {
    let (pictures, reports): (Vec<_>, Vec<_>) = LOSS_MACROS.iter().partition(|(m, _)| PICTURES.contains(m));
    let drawn = LOSS_ENVS.iter().any(|e| source.contains(&format!("\\begin{{{e}}}")));
    (drawn || pictures.iter().any(|(m, _)| holds(source, m))) && !reports.iter().any(|(m, _)| holds(source, m))
}

/// A drawing in a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawing {
    pub span: Range<usize>,
    /// Its LaTeX as the Markdown keeps it. A line of it is the same line of
    /// the span.
    pub source: String,
}

/// The drawings of a text, in the order in which its Markdown keeps them.
pub fn drawings(text: &str) -> Vec<Drawing> {
    // At the same length, so that each place is the text's own.
    let masked = source::mask_comments(text);
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(at) = masked[i..].find('\\').map(|p| p + i) {
        let Some((name, after)) = latex::macro_at(&masked, at) else { break };
        i = after;
        let end = if name == "begin" {
            let holds = |env: &str| env == "verbatim" || LOSS_ENVS.contains(&env) || FLOATS.contains(&env);
            let env = latex::arg(&masked, after).map(|(env, _)| env).filter(|env| holds(env));
            let end = env.and_then(|env| latex::environment(&masked, at, env)).map(|(_, _, end)| end);
            if let (Some("verbatim"), Some(end)) = (env, end) {
                i = end;
                continue;
            }
            end
        } else {
            let alone = arguments(LOSS_MACROS, name).filter(|_| PICTURES.contains(&name));
            alone.map(|n| after_arguments(&masked, after, n))
        };
        if let Some(end) = end.filter(|&end| drawable(&masked[at..end])) {
            let source = kept_source(&latex::strip_comments(&text[at..end]));
            out.push(Drawing { span: at..end, source });
            i = end;
        }
    }
    out
}

/// A figure or a table in a text, or a long table that has a caption.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Float {
    pub span: Range<usize>,
    /// Where its own captions stand, as the Markdown shows them.
    pub captions: Vec<Range<usize>>,
    /// Its parts with captions of their own, such as a `subfigure`.
    pub parts: Vec<Range<usize>>,
}

/// A caption: the macro with its arguments, and its words.
struct Caption {
    span: Range<usize>,
    words: Range<usize>,
}

impl Caption {
    fn says(&self, text: &str) -> bool {
        !normalize(&text[self.words.clone()]).is_empty()
    }
}

/// Tables that run over pages, which take a caption themselves.
const LONG_TABLES: &[&str] = &["longtable", "xltabular"];

/// The captions in the content of a float that are its own, and its parts
/// that have theirs.
fn captions(text: &str) -> (Vec<Caption>, Vec<Range<usize>>) {
    let (mut own, mut parts) = (Vec::new(), Vec::new());
    let mut i = 0;
    while let Some(at) = text[i..].find('\\').map(|p| p + i) {
        let Some((name, after)) = latex::macro_at(text, at) else { break };
        i = after;
        match name {
            "begin" => {
                let part = latex::arg(text, after).filter(|(env, _)| env.starts_with("sub"));
                if let Some((.., end)) = part.and_then(|(env, _)| latex::environment(text, at, env)) {
                    parts.push(at..end);
                    i = end;
                }
            }
            "caption" => {
                let start = after + usize::from(text[after..].starts_with('*'));
                let start = latex::opt_arg(text, start).map_or(start, |(_, e)| e);
                if let Some((words, end)) = latex::arg(text, start) {
                    own.push(Caption { span: at..end, words: end - 1 - words.len()..end - 1 });
                    i = end;
                }
            }
            _ => {}
        }
    }
    (own, parts)
}

/// The floats of a text, in the order in which its Markdown has them.
pub fn floats(text: &str) -> Vec<Float> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(at) = text[i..].find("\\begin").map(|p| p + i) {
        i = at + "\\begin".len();
        let holds = |env: &str| env == "verbatim" || FLOATS.contains(&env) || LONG_TABLES.contains(&env);
        let Some((env, _)) = latex::arg(text, i).filter(|(env, _)| holds(env)) else { continue };
        let Some((start, close, end)) = latex::environment(text, at, env) else { continue };
        i = end;
        if env != "verbatim" {
            let (own, parts) = captions(&text[start..close]);
            let in_text = |r: &Range<usize>| start + r.start..start + r.end;
            let says = |c: &&Caption| c.says(&text[start..close]);
            out.push(Float {
                span: at..end,
                captions: own.iter().filter(says).map(|c| in_text(&c.span)).collect(),
                parts: parts.iter().map(in_text).collect(),
            });
        }
    }
    out
}

/// The paragraph of an artifact's body that its readers see first.
pub fn first_paragraph(body: &str) -> Range<usize> {
    let mut at = 0;
    for paragraph in body.split("\n\n") {
        let text = paragraph.trim();
        let seen = match latex::macro_at(text, 0) {
            Some((name, after)) if DROP_IN_ARTIFACT.contains(&name) => {
                after_arguments(text, after, arguments(LOSS_MACROS, name).unwrap_or(0)) < text.len()
            }
            _ => !text.is_empty(),
        };
        if seen {
            return at..at + paragraph.len();
        }
        at += paragraph.len() + 2;
    }
    0..body.len()
}

impl<'a> Converter<'a> {
    /// One for the file at `from`, whose text is no artifact's.
    pub fn new(
        from: String,
        artifact_path: &'a dyn Fn(&str) -> Option<String>,
        label: &'a dyn Fn(&str) -> Option<Reference>,
    ) -> Converter<'a> {
        Converter {
            from,
            artifact_path,
            label,
            mark_captions: false,
            linked: false,
            reqid: None,
            place: String::new(),
            file: String::new(),
            base_line: 1,
            losses: Vec::new(),
            unknown: BTreeSet::new(),
        }
    }

    /// How many arguments a macro takes, if it is kept as LaTeX here.
    fn kept(&self, name: &str) -> Option<usize> {
        let drops = DROP_IN_ARTIFACT.contains(&name) && !(self.mark_captions && name == LOCAL);
        arguments(LOSS_MACROS, name).filter(|_| self.reqid.is_none() || !drops)
    }

    fn loss(&mut self, offset_line: u32, construct: &str, original: &str) -> String {
        self.losses.push(Loss {
            place: self.place.clone(),
            file: self.file.clone(),
            line: offset_line,
            construct: construct.to_string(),
            kept: "the LaTeX source, without its comments, in a fenced block marked as LaTeX".to_string(),
        });
        format!("```latex\n{}\n```", kept_source(original))
    }

    /// Converts block-level LaTeX: paragraphs, lists, tables, floats.
    pub fn blocks(&mut self, text: &str, base_line: u32) -> String {
        let mut out: Vec<String> = Vec::new();
        let mut buf = String::new();
        let bytes = text.as_bytes();
        let mut i = 0;
        let flush = |me: &mut Self, buf: &mut String, out: &mut Vec<String>| {
            let par = normalize(&me.inline(buf, false));
            if !par.is_empty() {
                out.push(guard_start(par));
            }
            buf.clear();
        };
        while i < bytes.len() {
            let c = bytes[i];
            if c == b'\n' {
                // A blank line ends a paragraph.
                let rest = &text[i + 1..];
                let next_line = rest.split('\n').next().unwrap_or("");
                if next_line.chars().all(char::is_whitespace) {
                    flush(self, &mut buf, &mut out);
                    i += 1 + next_line.len();
                    continue;
                }
                buf.push('\n');
                i += 1;
                continue;
            }
            if c == b'\\' {
                let Some((name, after)) = latex::macro_at(text, i) else {
                    i += 1;
                    continue;
                };
                let line = latex::line_at(text, i, base_line);
                if name == "begin" {
                    if let Some((env, _)) = latex::arg(text, after) {
                        let env = env.to_string();
                        {
                            if let Some((cs, ce, end)) = latex::environment(text, i, &env) {
                                flush(self, &mut buf, &mut out);
                                let block = self.environment(&env, &text[i..end], &text[cs..ce], line);
                                if !block.trim().is_empty() {
                                    out.push(block);
                                }
                                i = end;
                                continue;
                            }
                        }
                    }
                }
                if let Some(n) = self.kept(name) {
                    flush(self, &mut buf, &mut out);
                    let end = after_arguments(text, after, n);
                    out.push(self.loss(line, &format!("\\{name}"), &text[i..end]));
                    i = end;
                    continue;
                }
                if name == "paragraph" {
                    flush(self, &mut buf, &mut out);
                    if let Some((title, end)) = latex::arg(text, after) {
                        buf.push_str(&format!("\\textbf{{{title}}} "));
                        i = end;
                        continue;
                    }
                }
                if name == "par" {
                    flush(self, &mut buf, &mut out);
                    i = after;
                    continue;
                }
                if name == "[" {
                    if let Some(close) = text[after..].find("\\]") {
                        flush(self, &mut buf, &mut out);
                        out.push(format!("$$\n{}\n$$", text[after..after + close].trim()));
                        i = after + close + 2;
                        continue;
                    }
                }
                buf.push_str(&text[i..after]);
                i = after;
                continue;
            }
            let ch = text[i..].chars().next().expect("char");
            buf.push(ch);
            i += ch.len_utf8();
        }
        flush(self, &mut buf, &mut out);
        out.join("\n\n")
    }

    fn environment(&mut self, env: &str, whole: &str, inner: &str, line: u32) -> String {
        // The placement of a float, as in \begin{table}[tb].
        let inner = match (env, latex::opt_arg(inner, 0)) {
            (float, Some((_, e))) if FLOATS.contains(&float) => &inner[e..],
            _ => inner,
        };
        match env {
            "itemize" | "enumerate" | "description" => self.list(env, inner, line),
            _ if LONG_TABLES.contains(&env) => {
                let table = self.table(env, &without_captions(inner));
                self.captioned(table, "Table", inner)
            }
            "tabular" | "tabular*" | "tabularx" => self.table(env, inner),
            _ if FLOATS.contains(&env) => self.float(env, whole, inner, line),
            _ if LOSS_ENVS.contains(&env) => self.loss(line, &format!("{env} environment"), whole),
            "verbatim" => format!("```\n{}\n```", inner.trim_matches('\n')),
            "equation" | "equation*" | "align" | "align*" | "displaymath" | "gather" | "gather*" | "multline"
            | "multline*" | "flalign" | "flalign*" => format!("$$\n{}\n$$", inner.trim()),
            // The number of columns comes first.
            "alignat" | "alignat*" => {
                let inner = latex::arg(inner, 0).map_or(inner, |(_, e)| &inner[e..]);
                format!("$$\n{}\n$$", inner.trim())
            }
            "quote" | "quotation" => self
                .blocks(inner, line)
                .lines()
                .map(|l| if l.is_empty() { ">".to_string() } else { format!("> {l}") })
                .collect::<Vec<_>>()
                .join("\n"),
            "center" | "flushleft" | "flushright" | "minipage" => {
                let inner = match env {
                    "minipage" => latex::arg(inner, 0).map(|(_, e)| &inner[e..]).unwrap_or(inner),
                    _ => inner,
                };
                self.blocks(inner, line)
            }
            other => {
                self.unknown.insert(format!("environment {other}"));
                self.blocks(inner, line)
            }
        }
    }

    fn float(&mut self, env: &str, whole: &str, inner: &str, line: u32) -> String {
        let drawn = LOSS_ENVS.iter().any(|e| inner.contains(&format!("\\begin{{{e}}}")))
            || LOSS_MACROS.iter().any(|(m, _)| inner.contains(&format!("\\{m}")));
        let body = if drawn {
            self.loss(line, &format!("{env} drawn by TeX"), whole)
        } else {
            self.blocks(&without_captions(inner), line)
        };
        self.captioned(body, if env.starts_with("figure") { "Figure" } else { "Table" }, inner)
    }

    /// A figure or a table with its captions below it.
    fn captioned(&mut self, body: String, kind: &str, inner: &str) -> String {
        let opens = if self.mark_captions { format!("[{kind}]({CAPTION})") } else { kind.to_string() };
        let mut out = vec![body];
        for c in captions(inner).0.iter().filter(|c| c.says(inner)) {
            out.push(format!("*{opens}: {}*", normalize(&self.inline(&inner[c.words.clone()], false))));
        }
        out.join("\n\n")
    }

    fn list(&mut self, env: &str, inner: &str, line: u32) -> String {
        // The positions of the items at the top level of the list.
        let mut starts = Vec::new();
        let bytes = inner.as_bytes();
        let mut i = 0;
        let mut depth = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'\\' {
                if let Some((name, after)) = latex::macro_at(inner, i) {
                    match name {
                        "begin" => depth += 1,
                        "end" => depth = depth.saturating_sub(1),
                        "item" if depth == 0 => starts.push((i, after)),
                        _ => {}
                    }
                    i = after;
                    continue;
                }
            }
            i += 1;
        }
        let mut items = Vec::new();
        for (n, &(_, after)) in starts.iter().enumerate() {
            let end = starts.get(n + 1).map(|&(s, _)| s).unwrap_or(inner.len());
            let (label, content_start) = match latex::opt_arg(inner, after) {
                Some((l, e)) => (Some(l.to_string()), e),
                None => (None, after),
            };
            let content = &inner[content_start..end];
            let item_line = latex::line_at(inner, content_start, line);
            let mut md = self.blocks(content, item_line);
            if let Some(l) = label {
                let l = normalize(&self.inline(&l, false));
                md = format!("**{l}** {md}");
            }
            let marker = match env {
                "enumerate" => format!("{}. ", n + 1),
                _ => "- ".to_string(),
            };
            let pad = " ".repeat(marker.len());
            let mut lines = md.lines();
            let mut text = format!("{marker}{}", lines.next().unwrap_or(""));
            for l in lines {
                text.push('\n');
                if !l.is_empty() {
                    text.push_str(&pad);
                    text.push_str(l);
                }
            }
            items.push(text);
        }
        items.join("\n")
    }

    fn table(&mut self, env: &str, inner: &str) -> String {
        // Skip the width of tabularx and xltabular, then the column spec.
        let mut pos = 0;
        if matches!(env, "tabularx" | "xltabular" | "tabular*") {
            if let Some((_, e)) = latex::arg(inner, pos) {
                pos = e;
            }
        }
        if let Some((_, e)) = latex::opt_arg(inner, pos) {
            pos = e;
        }
        if let Some((_, e)) = latex::arg(inner, pos) {
            pos = e;
        }
        let body = &inner[pos..];
        let mut rows: Vec<Vec<String>> = Vec::new();
        for raw in latex::split_top(body, "\\\\") {
            let mut row = raw.clone();
            for m in [
                "\\hline", "\\toprule", "\\midrule", "\\bottomrule", "\\endhead", "\\endfirsthead",
                "\\endfoot", "\\endlastfoot",
            ] {
                row = row.replace(m, "");
            }
            // A leading [length] after a row break.
            let trimmed = row.trim_start_matches(|c: char| c.is_whitespace() || c == JOIN);
            let row = if trimmed.starts_with('[') {
                match latex::opt_arg(trimmed, 0) {
                    Some((_, e)) => trimmed[e..].to_string(),
                    None => trimmed.to_string(),
                }
            } else {
                trimmed.to_string()
            };
            if normalize(&row).is_empty() {
                continue;
            }
            let mut cells = Vec::new();
            for cell in latex::split_top(&row, "&") {
                let mut cell = cell.trim().to_string();
                let mut span = 1;
                if let Some(rest) = cell.strip_prefix("\\multicolumn") {
                    if let Some((n, e)) = latex::arg(rest, 0) {
                        span = n.trim().parse().unwrap_or(1);
                        let e = latex::arg(rest, e).map(|(_, e)| e).unwrap_or(e);
                        cell = latex::arg(rest, e).map(|(t, _)| t.to_string()).unwrap_or_default();
                    }
                }
                let md = normalize(&self.inline(&cell, false)).replace('|', "\\|");
                cells.push(md);
                for _ in 1..span {
                    cells.push(String::new());
                }
            }
            // Such as one that held the caption and its label.
            if cells.iter().all(String::is_empty) {
                continue;
            }
            rows.push(cells);
        }
        if rows.is_empty() {
            return String::new();
        }
        let width = rows.iter().map(Vec::len).max().unwrap_or(1);
        for r in rows.iter_mut() {
            r.resize(width, String::new());
        }
        let line_of = |r: &Vec<String>| format!("| {} |", r.join(" | "));
        let mut out = vec![line_of(&rows[0])];
        out.push(format!("|{}", " --- |".repeat(width)));
        for r in &rows[1..] {
            out.push(line_of(r));
        }
        out.join("\n")
    }

    /// Converts inline LaTeX. In plain mode, links become their words and
    /// emphasis is dropped, for titles and notes.
    pub fn inline(&mut self, text: &str, plain: bool) -> String {
        let mut out = String::with_capacity(text.len());
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let c = bytes[i];
            match c {
                b'\\' => {
                    let Some((name, after)) = latex::macro_at(text, i) else {
                        i += 1;
                        continue;
                    };
                    i = self.macro_(name, text, after, &mut out, plain);
                }
                b'$' => {
                    let display = text[i + 1..].starts_with('$');
                    let open = if display { 2 } else { 1 };
                    let close = text[i + open..]
                        .find(if display { "$$" } else { "$" })
                        .map(|p| p + i + open);
                    match close {
                        Some(cl) => {
                            self.formula(&mut out, &text[i + open..cl], display, plain);
                            i = cl + open;
                        }
                        None => {
                            out.push_str("\\$");
                            i += 1;
                        }
                    }
                }
                b'{' | b'}' => i += 1,
                b'~' => {
                    out.push(' ');
                    i += 1;
                }
                b'`' => {
                    if text[i + 1..].starts_with('`') {
                        out.push('“');
                        i += 2;
                    } else {
                        out.push('‘');
                        i += 1;
                    }
                }
                b'\'' if text[i + 1..].starts_with('\'') => {
                    out.push('”');
                    i += 2;
                }
                b'-' if text[i..].starts_with("---") => {
                    out.push('—');
                    i += 3;
                }
                b'-' if text[i..].starts_with("--") => {
                    out.push('–');
                    i += 2;
                }
                b'*' if !plain => {
                    out.push_str("\\*");
                    i += 1;
                }
                b'<' if !plain => {
                    out.push_str("\\<");
                    i += 1;
                }
                b'>' if !plain => {
                    out.push_str("\\>");
                    i += 1;
                }
                _ => {
                    let ch = text[i..].chars().next().expect("char");
                    out.push(ch);
                    i += ch.len_utf8();
                }
            }
        }
        out
    }

    /// A formula between dollars, as Markdown has it, without the spaces at
    /// its ends, which would keep Markdown from reading it as one. A symbol
    /// alone, such as `$\leq$`, is its character, and plain text holds a
    /// formula as a line of text (FDS-VIEW.FORMULA-01).
    fn formula(&mut self, out: &mut String, source: &str, display: bool, plain: bool) {
        let source = source.split_whitespace().collect::<Vec<_>>().join(" ");
        if let Some(c) = source::symbol(&format!("${source}$")) {
            out.push(c);
        } else if plain {
            out.push_str(&reqman_core::math::text(&source));
        } else if !source.is_empty() {
            let fence = if display { "$$" } else { "$" };
            out.push_str(&format!("{fence}{source}{fence}"));
        }
    }

    /// A link, or its words alone where none can be.
    fn link(&self, words: &str, target: &str, plain: bool) -> String {
        match target {
            _ if plain || self.linked => words.to_string(),
            address if address.starts_with('#') => format!("[{words}]({address})"),
            path => format!("[{words}]({})", relative(&self.from, path)),
        }
    }

    /// Converts one macro, and returns the position after it and its
    /// arguments.
    fn macro_(&mut self, name: &str, text: &str, after: usize, out: &mut String, plain: bool) -> usize {
        let one = |i: usize| latex::arg(text, i).map(|(a, e)| (a.to_string(), e));
        let wrap = |me: &mut Self, out: &mut String, left: &str, right: &str, i: usize| -> usize {
            match latex::arg(text, i) {
                Some((a, e)) => {
                    let inner = me.inline(a, plain);
                    if plain {
                        out.push_str(&inner);
                    } else {
                        out.push_str(left);
                        out.push_str(inner.trim());
                        out.push_str(right);
                    }
                    e
                }
                None => i,
            }
        };
        match name {
            "%" | "&" | "#" | "{" | "}" => {
                out.push_str(name);
                after
            }
            "_" => {
                out.push_str(if plain { "_" } else { "\\_" });
                after
            }
            "$" => {
                out.push_str(if plain { "$" } else { "\\$" });
                after
            }
            "\\" => {
                // A line break, with an optional length: a space that a
                // comment's join does not swallow.
                out.push(latex::BREAK);
                latex::opt_arg(text, after).map(|(_, e)| e).unwrap_or(after)
            }
            "," | ";" | ":" | " " | "!" | "\n" => {
                out.push(' ');
                after
            }
            "-" | "/" | "@" => after,
            "textbf" => wrap(self, out, "**", "**", after),
            "emph" | "textit" | "textsl" => wrap(self, out, "*", "*", after),
            "texttt" | "path" => match one(after) {
                Some((a, e)) => {
                    out.push_str(&code_span(&unescape_code(&a)));
                    e
                }
                None => after,
            },
            "textsuperscript" | "textsubscript" => match one(after) {
                Some((a, e)) => {
                    let inner = self.inline(&a, plain);
                    let inner = inner.trim();
                    let sup = name == "textsuperscript";
                    let marked = reqman_core::math::marks_script(out.chars().last(), inner, sup);
                    out.push_str(&match (plain, sup) {
                        (true, _) if !marked => inner.to_string(),
                        (true, true) => format!("^{inner}"),
                        (true, false) => format!("_{inner}"),
                        (false, true) => format!("<sup>{inner}</sup>"),
                        (false, false) => format!("<sub>{inner}</sub>"),
                    });
                    e
                }
                None => after,
            },
            "(" | "[" => {
                let close = if name == "(" { "\\)" } else { "\\]" };
                match text[after..].find(close) {
                    Some(at) => {
                        self.formula(out, &text[after..after + at], name == "[", plain);
                        after + at + close.len()
                    }
                    None => {
                        self.unknown.insert(format!("\\{name} without its {close}"));
                        after
                    }
                }
            }
            "ensuremath" => match one(after) {
                Some((a, e)) => {
                    self.formula(out, &a, false, plain);
                    e
                }
                None => after,
            },
            _ if ACCENTS.iter().any(|(n, ..)| *n == name) => self.accent(name, text, after, out, plain),
            "i" => symbol(out, "ı", text, after),
            "j" => symbol(out, "ȷ", text, after),
            "textsc" | "textsf" | "textrm" | "textup" | "textnormal" | "mbox" | "text" | "underline"
            | "hbox" => match one(after) {
                Some((a, e)) => {
                    let inner = self.inline(&a, plain);
                    out.push_str(&inner);
                    e
                }
                None => after,
            },
            "reqref" => {
                let (display, i) = match latex::opt_arg(text, after) {
                    Some((d, e)) => (Some(d.to_string()), e),
                    None => (None, after),
                };
                match one(i) {
                    Some((id, e)) => {
                        let id = id.trim().to_string();
                        let words = display.unwrap_or_else(|| id.clone());
                        match (plain || self.linked, (self.artifact_path)(&id)) {
                            (false, Some(path)) if words == id => {
                                out.push_str(&format!("[{id}]({})", relative(&self.from, &path)));
                            }
                            _ => out.push_str(&words),
                        }
                        e
                    }
                    None => i,
                }
            }
            "reqid" => {
                if let Some((id, _)) = &self.reqid {
                    out.push_str(id);
                }
                after
            }
            "reqdesc" => {
                if let Some((_, title)) = &self.reqid {
                    out.push_str(title);
                }
                after
            }
            "hyperref" => {
                let (label, i) = match latex::opt_arg(text, after) {
                    Some((l, e)) => (Some(l.to_string()), e),
                    None => (None, after),
                };
                match one(i) {
                    Some((words, e)) => {
                        let outer = std::mem::replace(&mut self.linked, true);
                        let words = normalize(&self.inline(&words, plain));
                        self.linked = outer;
                        match label.as_deref().and_then(|l| (self.label)(l.trim())) {
                            Some(r) => out.push_str(&self.link(&words, &r.target, plain)),
                            None => out.push_str(&words),
                        }
                        e
                    }
                    None => i,
                }
            }
            "ref" | "pageref" | "autoref" | "cref" | "Cref" | "nameref" => {
                // With a star, LaTeX makes no link of it.
                match one(after + usize::from(text[after..].starts_with('*'))) {
                    Some((label, e)) => {
                        let label = label.trim();
                        let r = (self.label)(label);
                        if let Some(r) = r.as_ref().filter(|r| !r.kind.is_empty()) {
                            match name {
                                "autoref" | "Cref" => out.push_str(&format!("{} ", r.kind)),
                                "cref" => out.push_str(&format!("{} ", r.kind.to_lowercase())),
                                _ => {}
                            }
                        }
                        match r {
                            Some(r) => out.push_str(&self.link(&r.words, &r.target, plain)),
                            None => out.push_str(label),
                        }
                        e
                    }
                    None => after,
                }
            }
            "cite" => match one(after) {
                Some((k, e)) => {
                    out.push_str(&format!("[{k}]"));
                    e
                }
                None => after,
            },
            "href" => match one(after) {
                Some((url, e)) => match one(e) {
                    Some((words, e2)) => {
                        let words = normalize(&self.inline(&words, plain));
                        let url = unescape_code(&url);
                        if plain {
                            out.push_str(&words);
                        } else {
                            out.push_str(&format!("[{words}]({url})"));
                        }
                        e2
                    }
                    None => e,
                },
                None => after,
            },
            "url" => match one(after) {
                Some((u, e)) => {
                    out.push_str(&format!("<{}>", unescape_code(&u)));
                    e
                }
                None => after,
            },
            "srcref" | "pgsrc" => {
                let mut args = Vec::new();
                let mut e = after;
                for _ in 0..3 {
                    if let Some((a, n)) = one(e) {
                        args.push(a);
                        e = n;
                    }
                }
                if args.len() == 3 {
                    let display = normalize(&self.inline(&args[2], plain));
                    out.push_str(&format!("{display} ({}:{})", args[0].trim(), args[1].trim()));
                }
                e
            }
            "rfcsec" => {
                // \rfcsec{number}{section}[gloss]: a section on the RFC Editor's site.
                let Some((rfc, section, end)) = one(after).and_then(|(r, e)| one(e).map(|(s, e)| (r, s, e))) else {
                    return after;
                };
                let (rfc, section) = (rfc.trim(), section.trim());
                let words = format!("RFC {rfc} Section {section}");
                if plain {
                    out.push_str(&words);
                } else {
                    out.push_str(&format!(
                        "[{words}](https://www.rfc-editor.org/rfc/rfc{rfc}.html#section-{section})"
                    ));
                }
                match latex::opt_arg(text, end) {
                    Some((gloss, e)) => {
                        let gloss = normalize(&self.inline(gloss, plain));
                        out.push_str(&format!(" ({gloss})"));
                        e
                    }
                    None => end,
                }
            }
            "footnote" => match one(after) {
                Some((a, e)) => {
                    let inner = normalize(&self.inline(&a, plain));
                    out.push_str(&format!(" [Note: {inner}]"));
                    e
                }
                None => after,
            },
            "caption" => wrap(self, out, "*", "*", after),
            "captionof" => {
                let Some((kind, e)) = one(after + usize::from(text[after..].starts_with('*'))) else { return after };
                let e = latex::opt_arg(text, e).map_or(e, |(_, e)| e);
                let kind = if kind.contains("table") { "Table" } else { "Figure" };
                match one(e) {
                    Some((words, e)) => {
                        let words = normalize(&self.inline(&words, plain));
                        out.push_str(&if plain { words } else { format!("*{kind}: {words}*") });
                        e
                    }
                    None => e,
                }
            }
            "textregistered" => symbol(out, "®", text, after),
            "texttrademark" => symbol(out, "™", text, after),
            "textcopyright" | "copyright" => symbol(out, "©", text, after),
            "S" => symbol(out, "§", text, after),
            "ldots" | "dots" | "textellipsis" => symbol(out, "…", text, after),
            "LaTeX" => symbol(out, "LaTeX", text, after),
            "TeX" => symbol(out, "TeX", text, after),
            "textbackslash" => symbol(out, if plain { "\\" } else { "\\\\" }, text, after),
            "textasciitilde" => symbol(out, if plain { "~" } else { "\\~" }, text, after),
            "textasciicircum" => symbol(out, "^", text, after),
            "texttimes" => symbol(out, "×", text, after),
            "textdiv" => symbol(out, "÷", text, after),
            "textpm" => symbol(out, "±", text, after),
            "textminus" => symbol(out, "−", text, after),
            "textdegree" => symbol(out, "°", text, after),
            "textmu" => symbol(out, "µ", text, after),
            "textperthousand" => symbol(out, "‰", text, after),
            "texteuro" | "euro" => symbol(out, "€", text, after),
            "textless" => symbol(out, if plain { "<" } else { "\\<" }, text, after),
            "textgreater" => symbol(out, if plain { ">" } else { "\\>" }, text, after),
            "textbar" => symbol(out, "|", text, after),
            "textendash" => symbol(out, "–", text, after),
            "textemdash" => symbol(out, "—", text, after),
            "textquoteright" => symbol(out, "’", text, after),
            "textquoteleft" => symbol(out, "‘", text, after),
            "slash" => symbol(out, "/", text, after),
            "textcolor" | "colorbox" => {
                let e = one(after).map(|(_, e)| e).unwrap_or(after);
                match one(e) {
                    Some((a, e2)) => {
                        let inner = self.inline(&a, plain);
                        out.push_str(&inner);
                        e2
                    }
                    None => e,
                }
            }
            "adjustbox" | "resizebox" | "scalebox" => {
                let mut e = after;
                if name == "resizebox" {
                    e = one(e).map(|(_, x)| x).unwrap_or(e);
                }
                e = one(e).map(|(_, x)| x).unwrap_or(e);
                match one(e) {
                    Some((a, e2)) => {
                        let inner = self.inline(&a, plain);
                        out.push_str(&inner);
                        e2
                    }
                    None => e,
                }
            }
            "begin" => {
                // An environment inside inline text: its content, inline.
                match one(after) {
                    Some((env, e)) => {
                        let start = after - "begin".len() - 1;
                        match latex::environment(text, start, &env) {
                            Some((cs, ce, end)) => {
                                let inner = self.inline(&text[cs..ce], plain);
                                out.push_str(&inner);
                                end
                            }
                            None => e,
                        }
                    }
                    None => after,
                }
            }
            "end" => one(after).map(|(_, e)| e).unwrap_or(after),
            "item" => {
                out.push_str("- ");
                after
            }
            _ if DROP_BARE.contains(&name) => {
                if text[after..].starts_with("{}") {
                    after + 2
                } else {
                    after
                }
            }
            "reqmanlabel" => {
                let e = one(after).map(|(_, e)| e).unwrap_or(after);
                one(e).map(|(_, e)| e).unwrap_or(e)
            }
            _ if DROP_ONE.contains(&name) => {
                let e = latex::opt_arg(text, after).map(|(_, e)| e).unwrap_or(after);
                one(e).map(|(_, e)| e).unwrap_or(e)
            }
            _ if arguments(MODEL_MACROS, name).or(arguments(DROP_SEVERAL, name)).is_some() => {
                let n = arguments(MODEL_MACROS, name).or(arguments(DROP_SEVERAL, name)).unwrap_or(0);
                after_arguments(text, after, n)
            }
            "reqterminal" => latex::opt_arg(text, after).map(|(_, e)| e).unwrap_or(after),
            _ if self.kept(name).is_some() => {
                let line = self.base_line;
                let end = after_arguments(text, after, self.kept(name).unwrap_or(0));
                let start = after - name.len() - 1;
                let kept = self.loss(line, &format!("\\{name}"), &text[start..end]);
                out.push_str(&format!("\n\n{kept}\n\n"));
                end
            }
            _ if DROP_IN_ARTIFACT.contains(&name) => {
                after_arguments(text, after, arguments(LOSS_MACROS, name).unwrap_or(0))
            }
            other => {
                self.unknown.insert(format!("\\{other}"));
                match one(after) {
                    Some((a, e)) => {
                        let inner = self.inline(&a, plain);
                        out.push_str(&inner);
                        e
                    }
                    None => after,
                }
            }
        }
    }
}

/// The accents of text, the combining character that each puts over or under
/// a letter, and the character that it stands for alone, as in `\^{}`.
const ACCENTS: [(&str, char, char); 15] = [
    ("'", '\u{301}', '´'),
    ("`", '\u{300}', '`'),
    ("^", '\u{302}', '^'),
    ("\"", '\u{308}', '¨'),
    ("~", '\u{303}', '~'),
    ("=", '\u{304}', '¯'),
    (".", '\u{307}', '˙'),
    ("c", '\u{327}', '¸'),
    ("u", '\u{306}', '˘'),
    ("v", '\u{30c}', 'ˇ'),
    ("H", '\u{30b}', '˝'),
    ("r", '\u{30a}', '˚'),
    ("k", '\u{328}', '˛'),
    ("d", '\u{323}', '.'),
    ("b", '\u{331}', '_'),
];

impl Converter<'_> {
    /// An accent over or under the letter that follows, as LaTeX sets it:
    /// `10\^38` is a 3 with a circumflex, between 10 and 8.
    fn accent(&mut self, name: &str, text: &str, after: usize, out: &mut String, plain: bool) -> usize {
        let Some(&(_, mark, alone)) = ACCENTS.iter().find(|(n, ..)| *n == name) else { return after };
        let start = after + text[after..].len() - text[after..].trim_start_matches([' ', '\t']).len();
        let (base, end) = match text[start..].chars().next() {
            Some('{') => match latex::arg(text, start) {
                Some((a, e)) => (self.inline(a, plain), e),
                None => (String::new(), after),
            },
            Some('\\') => match latex::macro_at(text, start) {
                Some((_, e)) => (self.inline(&text[start..e], plain), e),
                None => (String::new(), after),
            },
            Some(c) if c.is_alphanumeric() => (c.to_string(), start + c.len_utf8()),
            _ => (String::new(), after),
        };
        let mut chars = base.trim().chars();
        match chars.next() {
            Some(first) => {
                out.push(first);
                out.push(mark);
                out.push_str(chars.as_str());
            }
            None if plain => out.push(alone),
            None => out.push_str(&escape(&alone.to_string()).replace('`', "\\`")),
        }
        end
    }
}

fn symbol(out: &mut String, s: &str, text: &str, after: usize) -> usize {
    out.push_str(s);
    if text[after..].starts_with("{}") {
        after + 2
    } else {
        after
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conv(text: &str) -> String {
        conv_in(text, None).0
    }

    fn path(id: &str) -> Option<String> {
        let k = reqman_core::Ident::parse(id).ok()?.key;
        Some(reqman_core::format::artifact_path(&k))
    }

    fn label(l: &str) -> Option<Reference> {
        let (target, words, kind) = match l {
            "sec:x" => ("sections/x.md", "“X”", "Section"),
            "fig:a" => ("#label/fig:a", "fig:a", "Figure"),
            _ => return None,
        };
        Some(Reference { target: target.to_string(), words: words.to_string(), kind })
    }

    /// The Markdown, what was lost on the way, and the macros unknown.
    fn conv_in(text: &str, artifact: Option<(&str, &str)>) -> (String, Vec<Loss>, BTreeSet<String>) {
        let mut c = Converter {
            reqid: artifact.map(|(id, title)| (id.to_string(), title.to_string())),
            ..Converter::new("sections/intro.md".into(), &path, &label)
        };
        (c.blocks(&latex::strip_comments(text), 1), c.losses, c.unknown)
    }

    #[test]
    fn the_diagrams_of_an_artifact_are_left_to_reqman() {
        let body = "\\localreqdiagram*[0.5\\textwidth]{d1}{\\reqid}{\\reqdesc}\n\n  The thing shall {work} \
                    [always].\n\n  \\reqdiaglink{overview}{\\textit{View the overview.}}";
        let (md, losses, unknown) = conv_in(body, Some(("ABC-X-01", "Thing")));
        assert_eq!(md, "The thing shall work [always].");
        assert!(losses.is_empty() && unknown.is_empty(), "{losses:?} {unknown:?}");
        // The editor's Markdown keeps the one that LaTeX draws.
        let mut c = Converter {
            reqid: Some(("ABC-X-01".into(), "Thing".into())),
            mark_captions: true,
            ..Converter::new("sections/intro.md".into(), &path, &label)
        };
        let md = c.blocks(&latex::strip_comments(body), 1);
        assert!(md.starts_with("```latex\n\\localreqdiagram*[0.5\\textwidth]{d1}{\\reqid}{\\reqdesc}\n```\n\nThe"), "{md}");
        assert_eq!(fenced(&md), drawings(body).into_iter().map(|d| d.source).collect::<Vec<_>>());
        // In a section, only its author knows what one shows.
        let (md, losses, _) = conv_in("See:\n\n\\localreqdiagram{d2}{ABC-X-01; ABC-Y-01}{Two}\n\n{Done}.", None);
        assert_eq!(md, "See:\n\n```latex\n\\localreqdiagram{d2}{ABC-X-01; ABC-Y-01}{Two}\n```\n\nDone.");
        assert_eq!(losses.len(), 1);
    }

    #[test]
    fn the_first_paragraph_is_the_first_that_shows() {
        let first = |body: &str| body[first_paragraph(body)].to_string();
        assert_eq!(first("It shall.\n\nMore."), "It shall.");
        assert_eq!(first("\\localreqdiagram*{d}{\\reqid}{Two\nlines}\n\nIt shall.\n\nMore."), "It shall.");
        assert_eq!(first("\\localreqdiagram*{d}{\\reqid}{One} It shall."), "\\localreqdiagram*{d}{\\reqid}{One} It shall.");
        assert_eq!(first(""), "");
    }

    #[test]
    fn a_section_of_an_rfc_is_a_link() {
        assert_eq!(
            conv("By \\rfcsec{9111}{4.3.4}[freshening] and \\rfcsec{9110}{5.2}."),
            "By [RFC 9111 Section 4.3.4](https://www.rfc-editor.org/rfc/rfc9111.html#section-4.3.4) (freshening) \
             and [RFC 9110 Section 5.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-5.2)."
        );
        assert_eq!(conv("\\renewcommand{\\arraystretch}{1.3}\\newcommand{\\x}[1][a]{\\emph{#1}}Text."), "Text.");
    }

    #[test]
    fn paragraphs_and_inline_macros() {
        let md = conv("A \\textbf{bold} and \\emph{it} with \\texttt{log\\_entries}, see\n\\reqref{ABC-X.Y-01} and \\hyperref[sec:x]{that}.\n\nNext --- para.");
        assert_eq!(
            md,
            "A **bold** and *it* with `log_entries`, see [ABC-X.Y-01](../artifacts/ABC/X.Y.md) and [that](x.md).\n\nNext — para."
        );
    }

    #[test]
    fn formulas_scripts_and_accents_read_as_latex_sets_them() {
        assert_eq!(conv("Up to $ 1.7 \\times 10^{38} $, or \\(10^{20}\\)."), "Up to $1.7 \\times 10^{38}$, or $10^{20}$.");
        assert_eq!(conv("At most $\\leq$ 5 and \\ensuremath{x_1}."), "At most ≤ 5 and $x_1$.");
        assert_eq!(conv("10\\textsuperscript{38} and H\\textsubscript{2}O"), "10<sup>38</sup> and H<sub>2</sub>O");
        assert_eq!(
            conv("It is 1.7 \\texttimes{} 10\\^38, caf\\'e, \\c{c}a, \\^{}, x\\~{}y \\textasciitilde{}5"),
            "It is 1.7 × 103\u{302}8, cafe\u{301}, c\u{327}a, ^, x\\~y \\~5"
        );
        assert_eq!(conv("\\begin{gather}a \\\\ b\\end{gather}"), "$$\na \\\\ b\n$$");
        assert_eq!(conv("\\begin{alignat}{2} x &= 1 \\end{alignat}"), "$$\nx &= 1\n$$");
        let (_, _, unknown) = conv_in("$x$ \\(y\\) \\ensuremath{z} \\'e \\textsuperscript{2}", None);
        assert!(unknown.is_empty(), "{unknown:?}");
        let mut c = Converter::new("sections/intro.md".into(), &path, &label);
        let plain = c.inline("Up to $1.7 \\times 10^{38}$ and 10\\textsuperscript{20}, \\(x_1\\), the 1\\textsuperscript{st}", true);
        assert_eq!(plain, "Up to 1.7 × 10^38 and 10^20, x_1, the 1st");
    }

    #[test]
    fn lists_and_tables() {
        let md = conv("\\begin{itemize}\n  \\item one\n  \\item two\n\\end{itemize}");
        assert_eq!(md, "- one\n- two");
        let md = conv("\\begin{enumerate}\\item a\\item b\\end{enumerate}");
        assert_eq!(md, "1. a\n2. b");
        let md = conv("\\begin{tabular}{ll}\n\\hline\nA & B \\\\\n\\hline\nx & y \\& z \\\\\n\\hline\n\\end{tabular}");
        assert_eq!(md, "| A | B |\n| --- | --- |\n| x | y & z |");
    }

    #[test]
    fn tables_hold_letters_with_accents() {
        for (env, spec) in [("tabular", "{ll}"), ("tabularx", "{\\linewidth}{lX}"), ("xltabular", "{\\linewidth}{lX}")] {
            let md = conv(&format!(
                "\\begin{{{env}}}{spec}\n\\hline\nPágina & Função \\\\\n\\hline\nInício & \\textbf{{São}} João, à noite \\\\\n\\end{{{env}}}"
            ));
            assert_eq!(md, "| Página | Função |\n| --- | --- |\n| Início | **São** João, à noite |", "{env}");
        }
        let md = conv("\\begin{tabular}{ll}\\multicolumn{2}{c}{Ação} \\\\ S\\~ao & é\\end{tabular}");
        assert_eq!(md, "| Ação |  |\n| --- | --- |\n| Sa\u{303}o | é |");
    }

    /// A letter of several bytes may stand anywhere: no reader of the sources
    /// may cut one in two.
    #[test]
    fn a_letter_of_several_bytes_may_stand_anywhere() {
        let text = "\\section*{A} ``a'' --- \\emph{b}~\\'e $x_1^{2}$ \\[y\\] \\ref{fig:a} % c\n\
                    \\begin{table}\\caption[s]{t}\\begin{tabular}{l|l}\\hline a & \\multicolumn{1}{c}{b} \\\\[2pt] c \\& d & {e}\\\\\\end{tabular}\\end{table}\n\
                    \\begin{itemize}\\item[x] one\\item two\\end{itemize}\\begin{verbatim}v\\end{verbatim}\\verb|w| \\srcref{p}{1}{q}\n\
                    \\begin{figure}\\begin{tikzpicture}\\node{n};\\end{tikzpicture}\\end{figure}\\localreqdiagram{ABC-X-01}";
        for (at, _) in text.char_indices().chain([(text.len(), ' ')]) {
            for letter in ["ã", "日", "e\u{301}", "😀"] {
                let text = format!("{}{letter}{}", &text[..at], &text[at..]);
                conv(&text);
                Converter::new(String::new(), &path, &label).inline(&text, true);
                let _ = (drawings(&text), floats(&text), locals(&text), domains(&text), first_paragraph(&text));
                let _ = (crate::source::lint(&text), crate::source::references(&text), latex::packages(&text));
                crate::source::unescape(&text);
            }
        }
    }

    #[test]
    fn a_reference_says_what_the_label_stands_at() {
        assert_eq!(conv("Section~\\ref{sec:x}, \\autoref{sec:x}, \\cref{sec:x}."), "Section [“X”](x.md), Section [“X”](x.md), section [“X”](x.md).");
        assert_eq!(conv("Figures~\\ref*{ fig:a } and~\\pageref{fig:a}"), "Figures [fig:a](#label/fig:a) and [fig:a](#label/fig:a)");
        // Labels that nothing sets stay what they are.
        assert_eq!(conv("\\ref{fig:no} or \\Cref{fig:no} or \\hyperref[fig:no]{there}"), "fig:no or fig:no or there");
        // A link holds no other.
        assert_eq!(
            conv("\\hyperref[fig:a]{Figure~\\ref{sec:x} of \\emph{\\reqref{ABC-X-01}}}"),
            "[Figure “X” of *ABC-X-01*](#label/fig:a)"
        );
        assert_eq!(Converter::new(String::new(), &path, &label).inline("See~\\autoref{fig:a}", true), "See Figure fig:a");
    }

    #[test]
    fn captions_stand_below_what_they_are_for() {
        let mut c = Converter { mark_captions: true, ..Converter::new("sections/x.md".into(), &path, &label) };
        let picture = "\\begin{tikzpicture}\\end{tikzpicture}";
        let mut marked = |text: &str| c.blocks(text, 1);
        // Each part of a figure has its own, which is none of the figure's.
        let md = marked(&format!(
            "\\begin{{figure}}\\captionsetup{{width=3cm}}\\begin{{subfigure}}{{3cm}}{picture}\\caption{{One}}\\end{{subfigure}}\
             \\caption[Two]{{Both \\emph{{of}}\nthem}}\\end{{figure}}"
        ));
        assert!(md.ends_with("\n```\n\n*[Figure](#caption): Both *of* them*"), "{md}");
        assert_eq!(
            marked("\\begin{table}\\caption*{A}\\caption{}\\begin{tabular}{l}x\\end{tabular}\\caption{B}\\end{table}"),
            "| x |\n| --- |\n\n*[Table](#caption): A*\n\n*[Table](#caption): B*"
        );
        // A table that runs over pages has its caption in a row.
        let long = "\\begin{xltabular}{\\textwidth}{ll}\n\\caption{Long}\\label{t}\\\\\n\\hline A & B \\\\ \\endfirsthead\nx & y\\\\\n\\end{xltabular}";
        assert_eq!(marked(long), "| A | B |\n| --- | --- |\n| x | y |\n\n*[Table](#caption): Long*");
        assert_eq!(conv("\\begin{center}\\captionof{table}[S]{Loose}\\end{center}"), "*Table: Loose*");
        let found = floats(&format!("{long} \\begin{{verbatim}}{long}\\end{{verbatim}}\\begin{{figure}}\\end{{figure}}"));
        assert_eq!(found.iter().map(|f| f.captions.len()).collect::<Vec<_>>(), [1, 0]);
    }

    #[test]
    fn drawings_are_kept_and_reported() {
        let mut c = Converter::new("sections/x.md".into(), &path, &label);
        let md = c.blocks("Text.\n\n\\begin{figure}\n\\begin{tikzpicture}\\draw (0,0);\\end{tikzpicture}\n\\caption{A drawing}\n\\end{figure}", 1);
        assert!(md.contains("```latex"), "{md}");
        assert!(md.contains("*Figure: A drawing*"), "{md}");
        assert_eq!(c.losses.len(), 1);
        assert_eq!(c.losses[0].line, 3);
    }

    #[test]
    fn a_drawing_is_the_same_wherever_it_is_read() {
        let figure = "\\begin{figure}[H] % here\n  \\centering\n  % \\begin{tikzpicture}\n  \\begin{tikzpicture}\n    \
                      \\node {50\\,\\%}; % half\n\n    \\draw (0,0);\n  \\end{tikzpicture}\n  \\caption{Half}\n\\end{figure}";
        let kept = "\\begin{figure}[H] %\n  \\centering\n  %\n  \\begin{tikzpicture}\n    \\node {50\\,\\%}; %\n\n    \
                    \\draw (0,0);\n  \\end{tikzpicture}\n  \\caption{Half}\n\\end{figure}";
        assert_eq!(drawings(figure), [Drawing { span: 0..figure.len(), source: kept.to_string() }]);
        // Neither where a file has it, nor the spaces that end its lines, make
        // another drawing of it.
        let indented = format!("It shall.\n\n    {}\n", figure.replace('\n', "  \n    "));
        let found = drawings(&format!("{indented}\nMore."));
        assert_eq!(found.iter().map(|d| d.source.as_str()).collect::<Vec<_>>(), [kept]);
        assert_eq!(latex::line_at(&indented, found[0].span.start, 1), 3);
        assert_eq!(kept.lines().count(), indented[found[0].span.clone()].lines().count());
    }

    /// The LaTeX that a Markdown text keeps, without what indents it there.
    fn fenced(md: &str) -> Vec<String> {
        let mut out: Vec<Vec<&str>> = vec![];
        let mut inside = None;
        for line in md.lines() {
            match inside {
                None => {
                    inside = line.find("```latex");
                    out.extend(inside.map(|_| vec![]));
                }
                Some(_) if line.trim() == "```" => inside = None,
                Some(indent) => out.last_mut().unwrap().push(line.get(indent..).unwrap_or_default()),
            }
        }
        out.iter().map(|lines| lines.join("\n")).collect()
    }

    #[test]
    fn the_drawings_are_those_that_the_markdown_keeps() {
        let picture = "\\begin{tikzpicture}\n\\node {a};\n\\end{tikzpicture}";
        let table = "\\begin{table}\n\\begin{tabular}{l}a\\end{tabular}\n\\end{table}";
        let body = format!(
            "One: {picture}\n\n\\begin{{itemize}}\n\\item {picture}\n\\end{{itemize}}\n\n{table}\n\n\
             \\begin{{figure}}\\includegraphics[width=3cm]{{b}}\\end{{figure}}\n\n% {picture}\n\n\
             \\begin{{figure}}\\localreqdiagram{{d}}{{ABC-X-01}}{{X}}\\end{{figure}}\n\n\\includegraphics*[scale=2][a]{{c}}.\n\n\
             \\reqoverviewdiagram\n\n\\begin{{figure}}\\makebox[2cm]{{\\reqoverviewdiagram}}\\end{{figure}}"
        );
        let (md, ..) = conv_in(&body, None);
        let kept: Vec<String> = fenced(&md).into_iter().filter(|s| drawable(s)).collect();
        let found = drawings(&body);
        assert_eq!(found.iter().map(|d| d.source.as_str()).collect::<Vec<_>>(), kept);
        assert_eq!(kept.len(), 7, "{md}");
        for d in found {
            assert_eq!(body[d.span.clone()], d.source);
        }
    }

    #[test]
    fn latex_draws_what_names_no_other_part_of_the_document_but_the_overview() {
        assert!(drawable("\\begin{sequencediagram}\\end{sequencediagram}"));
        assert!(drawable("\\begin{figure}\\includegraphics{a}\\end{figure}"));
        assert!(!drawable("\\includegraphicsof{a}"));
        assert!(drawable("\\reqoverviewdiagram") && !drawable("\\reqoverviewdiagrams"));
        assert!(drawable("\\reqdomaindiagram[\\linewidth]{STORE}{}"));
        assert!(!drawable("\\includereqstereotypes") && !drawable("\\reqoverviewdiagram\\includetracingreport"));
        assert!(drawable("\\begin{figure}\\includegraphics{a}\\localreqdiagram{d}{\\reqid}{A}\\end{figure}"));
        assert!(!drawable("\\localreqdiagrams{d}{\\reqid}{3}{A}"));
        assert!(!drawable("\\begin{table}\\begin{tabular}{l}a\\end{tabular}\\end{table}"));
    }

    #[test]
    fn the_domains_drawn_are_named_once_and_by_letters_and_digits() {
        let text = "\\reqdomaindiagram[1.3\\linewidth]{STORE}{The store}\n%\\reqdomaindiagram{OLD}{}\n\
                    \\reqdomaindiagram{ FIND }{}\\reqdomaindiagram{STORE}{Again}\n\
                    \\reqdomaindiagram{../x}{}\\reqdomaindiagrams{X}";
        assert_eq!(domains(text), ["STORE", "FIND"]);
        let found = drawings(text);
        assert_eq!(found.len(), 4, "{found:?}");
        assert_eq!(found[0].source, "\\reqdomaindiagram[1.3\\linewidth]{STORE}{The store}");
    }

    #[test]
    fn the_local_diagrams_drawn_are_named_once_with_their_artifacts() {
        let text = "\\localreqdiagram*{abc-x-around}{ABC-X.Y-01}{Around}\n%\\localreqdiagram{old}{ABC-Z.Z-01}{}\n\
                    \\localreqdiagram[0.8\\linewidth]{both}{ABC-X.Y-01; DES-X.Z-01}{Both}\\localreqdiagram{both}{ABC-Q.Q-01}{}\n\
                    \\localreqdiagram{fig:x}{ABC-X.Y-01}{}\\localreqdiagrams{x}{ABC-X.Y-01}{3}{}";
        let local = |label: &str, ids: &[&str], star| Local {
            label: label.to_string(),
            ids: ids.iter().map(|i| i.to_string()).collect(),
            star,
        };
        assert_eq!(
            locals(text),
            [local("abc-x-around", &["ABC-X.Y-01"], true), local("both", &["ABC-X.Y-01", "DES-X.Z-01"], false)]
        );
        let found = drawings(text);
        assert_eq!(found.len(), 4, "{found:?}");
        assert_eq!(found[0].source, "\\localreqdiagram*{abc-x-around}{ABC-X.Y-01}{Around}");
    }
}

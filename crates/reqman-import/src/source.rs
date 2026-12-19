//! The LaTeX sources as they are written: where each artifact stands in its
//! file, what each of its parts says, and a rewriting that touches only the
//! parts that differ.
//!
//! While the LaTeX is a specification's master copy, an editor has to write
//! there. Every byte that an edit does not concern stays as it was, so that a
//! difference shows the edit and nothing else (FRE-INTEROP.STABLE-01).

// IMP-IMPORT.SOURCE-01: trace FRE-INTEROP.STABLE-01 the same rule, kept for the LaTeX master: an edit rewrites only the parts it changes

use crate::latex;
use reqman_core::ident::{Ident, find_idents};
use std::collections::{BTreeMap, HashSet};
use std::ops::Range;

/// `text` with each comment blanked out, at the same length, so that what is
/// found in it lies at the same place in `text`.
pub fn mask_comments(text: &str) -> String {
    let mut out: Vec<u8> = text.as_bytes().to_vec();
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i += 2,
                b'%' => {
                    let end = line.trim_end_matches(['\n', '\r']).len();
                    out[start + i..start + end].fill(b' ');
                    break;
                }
                _ => i += 1,
            }
        }
        start += line.len();
    }
    // Whole characters are blanked, from a `%` to the end of its line.
    String::from_utf8(out).expect("a masked text stays UTF-8")
}

/// One entry of the block that ends a requirement: a relationship, a
/// coverage obligation, or the terminal marker. Its texts are LaTeX.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Statement {
    Relationship { kind: String, target: String },
    Cover { kind: String, prefix: String },
    Expect { kind: String, target: String, note: String },
    Terminal { reason: String },
}

/// The relationship macros of `reqman.sty`.
const RELATIONSHIPS: [&str; 7] = ["deriveReqt", "refine", "satisfy", "verify", "trace", "copies", "conflictsWith"];

impl Statement {
    pub fn latex(&self) -> String {
        match self {
            Statement::Relationship { kind, target } => format!("\\{kind}{{{target}}}"),
            Statement::Cover { kind, prefix } => format!("\\reqcover{{{kind}}}{{{prefix}}}"),
            Statement::Expect { kind, target, note } => {
                format!("\\reqexpect{{{kind}}}{{{target}}}{{{note}}}")
            }
            Statement::Terminal { reason } if reason.is_empty() => "\\reqterminal".to_string(),
            Statement::Terminal { reason } if reason.contains(['[', ']']) => {
                format!("\\reqterminal[{{{reason}}}]")
            }
            Statement::Terminal { reason } => format!("\\reqterminal[{reason}]"),
        }
    }

    /// The statement that the macro at `at` writes, and the position after it.
    fn read(text: &str, at: usize) -> Option<(Statement, usize)> {
        let (name, after) = latex::macro_at(text, at)?;
        let arg = |i: usize| latex::arg(text, i).map(|(a, e)| (a.trim().to_string(), e));
        match name {
            "reqterminal" => Some(match latex::opt_arg(text, after) {
                Some((r, e)) => {
                    let r = r.trim();
                    let inner = r
                        .strip_prefix('{')
                        .and_then(|x| x.strip_suffix('}'))
                        .filter(|_| latex::matching_brace(r, 0) == Some(r.len() - 1))
                        .unwrap_or(r);
                    (Statement::Terminal { reason: inner.to_string() }, e)
                }
                None => (Statement::Terminal { reason: String::new() }, after),
            }),
            "reqcover" => {
                let (kind, e) = arg(after)?;
                let (prefix, e) = arg(e)?;
                Some((Statement::Cover { kind, prefix }, e))
            }
            "reqexpect" => {
                let (kind, e) = arg(after)?;
                let (target, e) = arg(e)?;
                let (note, e) = arg(e)?;
                Some((Statement::Expect { kind, target, note }, e))
            }
            rel if RELATIONSHIPS.contains(&rel) => {
                let (target, e) = arg(after)?;
                Some((Statement::Relationship { kind: rel.to_string(), target }, e))
            }
            _ => None,
        }
    }
}

/// What a requirement environment says, part by part, as LaTeX.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub id: String,
    /// Empty when the environment gives none.
    pub status: String,
    /// Empty when the environment gives none.
    pub stereotype: String,
    pub title: String,
    /// The body without the statements that end it.
    pub body: String,
    pub statements: Vec<Statement>,
}

impl Parts {
    /// A whole environment, as this specification's sources lay it out.
    pub fn latex(&self) -> String {
        let mut out = format!("\\begin{{requirement}}{{{}}}", self.id);
        if !self.status.is_empty() || !self.stereotype.is_empty() {
            let status = if self.status.is_empty() { "draft" } else { &self.status };
            out.push_str(&format!("[{status}]"));
        }
        if !self.stereotype.is_empty() {
            out.push_str(&format!("[{}]", self.stereotype));
        }
        out.push_str(&format!("{{{}}}\n", self.title));
        if !self.body.trim().is_empty() {
            out.push_str(self.body.trim());
            out.push('\n');
        }
        if !self.statements.is_empty() {
            out.push('\n');
            for s in &self.statements {
                out.push_str(&s.latex());
                out.push('\n');
            }
        }
        out.push_str("\\end{requirement}");
        out
    }
}

/// A requirement environment in a file, with the place of each of its parts.
#[derive(Clone, Debug)]
pub struct Found {
    pub parts: Parts,
    pub line: u32,
    /// The whole environment.
    pub span: Range<usize>,
    id: Range<usize>,
    status: Option<Range<usize>>,
    stereotype: Option<Range<usize>>,
    title: Range<usize>,
    body: Range<usize>,
    /// Each statement of the block that ends the body, with the comments
    /// written above it.
    statements: Vec<(Range<usize>, Statement)>,
    /// Statements written before the end of the body, which stay in it.
    pub scattered: bool,
}

/// The place of an argument's content, from the position after the argument.
fn content(text: &str, inner: &str, end: usize) -> Range<usize> {
    let start = end - 1 - inner.len();
    debug_assert_eq!(&text[start..end - 1], inner);
    start..end - 1
}

/// Shrinks a range to what lies between its first and last characters that
/// are not spaces.
fn trimmed(text: &str, r: Range<usize>) -> Range<usize> {
    let part = &text[r.clone()];
    let lead = part.len() - part.trim_start().len();
    let len = part.trim().len();
    if len == 0 { r.start..r.start } else { r.start + lead..r.start + lead + len }
}

/// The requirement environments of a file, in their order.
pub fn find(text: &str) -> Result<Vec<Found>, String> {
    const BEGIN: &str = "\\begin{requirement}";
    let masked = mask_comments(text);
    let mut out = Vec::new();
    let mut from = 0;
    let (mut line, mut counted) = (1, 0);
    while let Some(p) = masked[from..].find(BEGIN) {
        let start = from + p;
        line = latex::line_at(&text[counted..], start - counted, line);
        counted = start;
        let (inner, inner_end, end) = latex::environment(&masked, start, "requirement")
            .ok_or_else(|| format!("line {line}: a requirement that does not end"))?;
        let (id, after_id) =
            latex::arg(&masked, inner).ok_or_else(|| format!("line {line}: a requirement without an identifier"))?;
        let id = content(&masked, id, after_id);
        let mut pos = after_id;
        let mut optional = Vec::new();
        while let Some((o, e)) = latex::opt_arg(&masked, pos) {
            optional.push(content(&masked, o, e));
            pos = e;
        }
        let (title, header_end) =
            latex::arg(&masked, pos).ok_or_else(|| format!("line {line}: {} has no title", &text[id.clone()]))?;
        let title = content(&masked, title, header_end);

        // The statements, wherever they stand, then those of the block that
        // ends the body: after the first of them comes nothing else.
        let mut all = Vec::new();
        let mut i = header_end;
        while i < inner_end {
            if masked.as_bytes()[i] != b'\\' {
                i += 1;
                continue;
            }
            if let Some((s, e)) = Statement::read(&masked[..inner_end], i) {
                all.push((i..e, s));
                i = e;
            } else {
                i = latex::macro_at(&masked, i).map(|(_, e)| e).unwrap_or(i + 1).max(i + 1);
            }
        }
        let mut first = all.len();
        let mut next = inner_end;
        while first > 0 && masked[all[first - 1].0.end..next].trim().is_empty() {
            first -= 1;
            next = all[first].0.start;
        }
        let mut statements: Vec<(Range<usize>, Statement)> = all.split_off(first);
        // The comments above a statement belong to it, except above the first,
        // where they may close the body.
        for k in 1..statements.len() {
            let gap = statements[k - 1].0.end..statements[k].0.start;
            statements[k].0.start = trimmed(text, gap.start..statements[k].0.end).start;
        }
        let block = statements.first().map(|(r, _)| r.start).unwrap_or(inner_end);
        let body = trimmed(text, header_end..block);
        let of = |r: &Range<usize>| text[r.clone()].trim().to_string();
        out.push(Found {
            parts: Parts {
                id: of(&id),
                status: optional.first().map(of).unwrap_or_default(),
                stereotype: optional.get(1).map(of).unwrap_or_default(),
                title: of(&title),
                body: text[body.clone()].to_string(),
                statements: statements.iter().map(|(_, s)| s.clone()).collect(),
            },
            line,
            span: start..end,
            id,
            status: optional.first().cloned(),
            stereotype: optional.get(1).cloned(),
            title,
            body,
            statements,
            scattered: first > 0,
        });
        from = end;
    }
    Ok(out)
}

/// The file's text with one environment saying `parts`. A part that says what
/// it said keeps its bytes, and so does each statement.
pub fn rewrite(text: &str, found: &Found, parts: &Parts) -> String {
    let old = &found.parts;
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();
    if parts.id != old.id {
        edits.push((found.id.clone(), parts.id.clone()));
    }
    if parts.status != old.status {
        match &found.status {
            Some(r) => edits.push((r.clone(), parts.status.clone())),
            None => edits.push((found.id.end + 1..found.id.end + 1, format!("[{}]", parts.status))),
        }
    }
    if parts.stereotype != old.stereotype {
        match (&found.stereotype, &found.status) {
            (Some(r), _) => edits.push((r.clone(), parts.stereotype.clone())),
            (None, Some(s)) => edits.push((s.end + 1..s.end + 1, format!("[{}]", parts.stereotype))),
            (None, None) => {
                let status = if parts.status == old.status { "[draft]" } else { "" };
                edits.push((found.id.end + 1..found.id.end + 1, format!("{status}[{}]", parts.stereotype)));
            }
        }
    }
    if parts.title != old.title {
        edits.push((found.title.clone(), parts.title.clone()));
    }
    let same_body = parts.body.trim() == old.body;
    if !same_body || parts.statements != old.statements {
        // The body and its statements are one piece, so that the space
        // between them is settled here.
        let header_end = found.title.end + 1;
        let block = found.statements.first().map(|(r, _)| r.start);
        let block_end = found.statements.last().map(|(r, _)| r.end);
        let body = if same_body { &text[found.body.clone()] } else { parts.body.trim() };
        let start = if found.body.is_empty() { header_end } else { found.body.start };
        let end = block_end.unwrap_or(if found.body.is_empty() { header_end } else { found.body.end });
        let mut piece = String::new();
        if start == header_end {
            piece.push('\n');
        }
        piece.push_str(body);
        let mut unused: Vec<&(Range<usize>, Statement)> = found.statements.iter().collect();
        let lines: Vec<String> = parts
            .statements
            .iter()
            .map(|s| match unused.iter().position(|(_, u)| u == s) {
                Some(i) => text[unused.remove(i).0.clone()].to_string(),
                None => s.latex(),
            })
            .collect();
        if !lines.is_empty() {
            match block {
                Some(b) if !found.body.is_empty() && !body.is_empty() => {
                    piece.push_str(&text[found.body.end..b]);
                }
                _ if body.is_empty() => {}
                _ => piece.push_str("\n\n"),
            }
            piece.push_str(&lines.join("\n"));
        }
        edits.push((start..end, piece));
    }
    let mut out = text.to_string();
    // From the end, so that earlier places hold. Edits at one place apply in
    // the reverse of the order that the result shows.
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    for (r, new) in edits.into_iter().rev() {
        out.replace_range(r, &new);
    }
    out
}

/// The file's text with a new environment after the position `at`, the end of
/// what it follows.
pub fn insert(text: &str, at: usize, parts: &Parts) -> String {
    let mut out = String::with_capacity(text.len() + 512);
    out.push_str(&text[..at]);
    out.push_str(if text[..at].ends_with("\n\n") || at == 0 { "" } else { "\n\n" });
    out.push_str(&parts.latex());
    if text[at..].is_empty() {
        out.push('\n');
    } else if !text[at..].starts_with('\n') {
        out.push_str("\n\n");
    }
    out.push_str(&text[at..]);
    out
}

/// The file's text without one environment.
pub fn remove(text: &str, found: &Found) -> String {
    let before = text[..found.span.start].trim_end();
    let after = text[found.span.end..].trim_start_matches(['\n', '\r', ' ', '\t']);
    match (before.is_empty(), after.is_empty()) {
        (_, true) => format!("{before}\n"),
        (true, false) => after.to_string(),
        (false, false) => format!("{before}\n\n{after}"),
    }
}

/// Where the text directly under each heading ends, by the heading's line: at
/// the last character before the next heading, or before the end of the
/// file. A section whose content is in another file is left out.
pub fn section_ends(text: &str) -> BTreeMap<u32, usize> {
    let masked = mask_comments(text);
    let mut out = BTreeMap::new();
    // The heading whose text this is, its line, and where its text starts.
    let mut open: Option<(u32, usize)> = None;
    let close = |open: Option<(u32, usize)>, at: usize, out: &mut BTreeMap<u32, usize>| {
        if let Some((line, from)) = open {
            out.insert(line, from + masked[from..at].trim_end().len());
        }
    };
    let (mut line, mut counted) = (1, 0);
    let mut i = 0;
    while let Some(p) = masked[i..].find('\\') {
        let at = i + p;
        let Some((name, after)) = latex::macro_at(&masked, at) else {
            break;
        };
        i = after.max(at + 1);
        match name {
            "chapter" | "section" | "subsection" | "subsubsection" => {
                close(open.take(), at, &mut out);
                line = latex::line_at(&text[counted..], at - counted, line);
                counted = at;
                open = Some((line, after));
            }
            "appendix" => close(open.take(), at, &mut out),
            "input" | "include" => open = None,
            "end" if latex::arg(&masked, after).is_some_and(|(e, _)| e.trim() == "document") => {
                close(open.take(), at, &mut out);
                return out;
            }
            _ => {}
        }
    }
    close(open, masked.len(), &mut out);
    out
}

/// The widest line that an edit leaves, as this specification's sources keep
/// theirs.
const WIDTH: usize = 78;

/// `new` with its long lines folded, except those that `old` holds as well.
/// To LaTeX, a line break is the space that it replaces.
pub fn fold(new: &str, old: &str) -> String {
    let held: HashSet<&str> = old.lines().collect();
    let lines = new.split('\n').map(|line| {
        // A comment goes on to the end of its line, so that line stays whole.
        if line.chars().count() <= WIDTH || held.contains(line) || mask_comments(line) != line {
            return line.to_string();
        }
        let text = line.trim_start();
        let mut lead = line[..line.len() - text.len()].to_string();
        let mut out = lead.clone();
        if text.starts_with("\\item") {
            lead.push_str("  ");
        }
        let (mut column, mut first, mut glued) = (out.chars().count(), true, false);
        for word in text.split(' ').filter(|w| !w.is_empty()) {
            let w = word.chars().count();
            if !first && !glued && column + 1 + w > WIDTH {
                out.push('\n');
                out.push_str(&lead);
                column = lead.chars().count();
            } else if !first {
                out.push(' ');
                column += 1;
            }
            out.push_str(word);
            column += w;
            first = false;
            // A space after a lone backslash is part of its macro.
            glued = (word.len() - word.trim_end_matches('\\').len()) % 2 == 1;
        }
        out
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// The text with each identifier that `successor` knows replaced by the one
/// it gives, and how many were.
pub fn rename(text: &str, successor: &dyn Fn(&Ident) -> Option<Ident>) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    let mut n = 0;
    for f in find_idents(text) {
        if let Some(to) = successor(&f.ident) {
            out.push_str(&text[last..f.start]);
            out.push_str(&to.to_string());
            last = f.end;
            n += 1;
        }
    }
    out.push_str(&text[last..]);
    (out, n)
}

/// The characters of plain text that LaTeX reads in another way, or lacks,
/// and how it writes them.
const ESCAPES: [(char, &str); 18] = [
    ('%', "\\%"),
    ('&', "\\&"),
    ('#', "\\#"),
    ('_', "\\_"),
    ('$', "\\$"),
    ('{', "\\{"),
    ('}', "\\}"),
    ('\\', "\\textbackslash{}"),
    ('~', "\\textasciitilde{}"),
    ('^', "\\textasciicircum{}"),
    ('≤', "$\\leq$"),
    ('≥', "$\\geq$"),
    ('≠', "$\\neq$"),
    ('≈', "$\\approx$"),
    ('−', "$-$"),
    ('∞', "$\\infty$"),
    ('⇒', "$\\Rightarrow$"),
    ('↔', "$\\leftrightarrow$"),
];

/// Plain text written as LaTeX.
pub fn escape(plain: &str) -> String {
    let mut out = String::with_capacity(plain.len());
    for c in plain.chars() {
        match ESCAPES.iter().find(|(e, _)| *e == c) {
            Some((_, latex)) => out.push_str(latex),
            None => out.push(c),
        }
    }
    out
}

/// LaTeX read as plain text, if writing that text gives the same LaTeX.
/// Otherwise the LaTeX holds more than plain text can say.
pub fn unescape(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let (c, len) = match ESCAPES.iter().find(|(_, latex)| rest.starts_with(latex)) {
            Some((c, latex)) => (*c, latex.len()),
            None => (first, first.len_utf8()),
        };
        out.push(c);
        rest = &rest[len..];
    }
    (escape(&out) == text).then_some(out)
}

/// The character that a formula stands for, if it is one symbol alone.
pub fn symbol(formula: &str) -> Option<char> {
    ESCAPES.iter().find(|(_, latex)| formula.starts_with('$') && *latex == formula).map(|(c, _)| *c)
}

/// Something in a body that would break the document, or that LaTeX reads in
/// another way than it looks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lint {
    /// The passage, in bytes of the body.
    pub span: Range<usize>,
    pub message: String,
    /// Whether the document would not build, or its structure would break.
    pub breaks: bool,
}

/// Macros whose argument is a name, in which an underscore stands for itself.
const NAMING: [&str; 12] =
    ["reqref", "hyperref", "ref", "pageref", "nameref", "label", "url", "href", "srcref", "begin", "end", "cite"];

/// Whether pdfLaTeX knows a character as `reqman.sty` sets it up: what the
/// `.dfu` files of the LaTeX kernel declare, with the T1 encoding.
fn typeset(c: char) -> bool {
    matches!(
        c,
        '\0'..='\u{7f}' | '\u{a0}'..='ĥ' | 'Ĩ'..='ķ' | 'Ĺ'..='ľ' | 'Ł'..='ň' | 'Ŋ'..='ť' | 'Ũ'..='ž' | 'ƒ'
            | 'Ǆ'..='ǔ' | 'Ǣ'..='ǣ' | 'Ǧ'..='ǫ' | 'ǰ' | 'Ǵ'..='ǵ' | 'Ș'..='ț' | 'Ȳ'..='ȳ' | 'ȷ' | 'ˆ'..='ˇ'
            | '˘'..='˙' | '˛'..='˝' | '\u{e3f}' | 'Ḃ'..='ḃ' | 'ḍ' | 'Ḟ'..='ḡ' | 'ḥ' | 'Ḱ'..='ḱ' | 'ḷ' | 'ṃ'
            | 'ṅ' | 'ṇ' | 'ṛ' | 'ṣ' | 'ṭ' | 'Ẏ'..='ẑ' | 'ẞ' | 'Ỳ'..='ỳ' | '\u{200c}' | '\u{2010}'..='\u{2016}'
            | '‘'..='‚' | '“'..='„' | '†'..='•' | '…' | '‰'..='‱' | '‹'..='※' | '‽' | '⁄' | '⁎' | '⁒' | '₡'
            | '₤' | '₦' | '₩' | '₫'..='€' | '₱' | '℃' | '№'..='℗' | '℞' | '℠' | '™' | 'Ω'..='℧' | '℮'
            | '←'..='↓' | '\u{2329}'..='\u{232a}' | '␢'..='␣' | '◦' | '◯' | '♪' | '⟨'..='⟩'
            | '\u{3008}'..='\u{3009}' | 'ﬀ'..='ﬆ' | '\u{feff}'
    )
}

/// What to write for a character that pdfLaTeX does not know.
fn instead(c: char) -> String {
    match (c, ESCAPES.iter().find(|(e, _)| *e == c)) {
        (_, Some((_, latex))) => format!(": write `{latex}`"),
        ('\u{300}'..='\u{36f}', _) => ": write the letter and its accent as one character".into(),
        (c, _) if c.is_whitespace() => ": write a space".into(),
        _ => String::new(),
    }
}

/// What in a body would break the document it is part of.
pub fn lint(body: &str) -> Vec<Lint> {
    let masked = mask_comments(body);
    let bytes = masked.as_bytes();
    let mut out = Vec::new();
    let mut add = |span: Range<usize>, breaks: bool, message: String| {
        out.push(Lint { span, message, breaks });
    };
    let mut braces: Vec<usize> = Vec::new();
    let mut envs: Vec<(String, Range<usize>)> = Vec::new();
    let mut math: Option<usize> = None;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                let Some((name, after)) = latex::macro_at(&masked, i) else {
                    add(i..i + 1, true, "a backslash at the end".into());
                    break;
                };
                let here = i..after;
                if name == "begin" || name == "end" {
                    let Some((env, e)) = latex::arg(&masked, after) else {
                        add(here, true, format!("`\\{name}` without the name of its environment"));
                        i = after;
                        continue;
                    };
                    let span = i..e;
                    if env == "requirement" {
                        add(span, true, "a requirement cannot hold another: add an artifact instead".into());
                    } else if env.starts_with("verbatim") || env == "lstlisting" {
                        add(span, true, "a requirement's body cannot hold verbatim text".into());
                    } else if name == "begin" {
                        envs.push((env.to_string(), span));
                    } else {
                        match envs.pop() {
                            Some((open, _)) if open == env => {}
                            Some((open, at)) => {
                                add(span, true, format!("`\\end{{{env}}}` where `{open}` is open"));
                                envs.push((open, at));
                            }
                            None => add(span, true, format!("`\\end{{{env}}}` without its `\\begin`")),
                        }
                    }
                    i = e;
                    continue;
                }
                if name == "verb" {
                    add(here, true, "a requirement's body cannot hold `\\verb`: write `\\texttt{…}`".into());
                } else if matches!(name, "chapter" | "section" | "subsection" | "subsubsection" | "input" | "include") {
                    add(here, true, format!("`\\{name}` belongs outside a requirement"));
                } else if RELATIONSHIPS.contains(&name) || matches!(name, "reqcover" | "reqexpect" | "reqterminal") {
                    add(here, true, format!("`\\{name}` belongs in the lists of relationships and obligations"));
                }
                i = after;
                if NAMING.contains(&name) {
                    while let Some((_, e)) = latex::opt_arg(&masked, i) {
                        i = e;
                    }
                    if name != "hyperref" {
                        if let Some((_, e)) = latex::arg(&masked, i) {
                            i = e;
                        }
                    }
                }
                continue;
            }
            b'{' => braces.push(i),
            b'}' if braces.pop().is_none() => add(i..i + 1, true, "a closing brace without its opening one".into()),
            b'$' => {
                let len = if masked[i..].starts_with("$$") { 2 } else { 1 };
                math = if math.is_some() { None } else { Some(i) };
                i += len;
                continue;
            }
            c @ (b'_' | b'^' | b'#') if math.is_none() => {
                let (c, write) = (c as char, escape(&(c as char).to_string()));
                add(i..i + 1, true, format!("write `{write}`: alone, `{c}` breaks the document"));
            }
            b'&' if math.is_none() && !envs.iter().any(|(e, _)| e.contains("tabular")) => {
                add(i..i + 1, true, "write `\\&`: alone, `&` breaks the document".into());
            }
            _ => {}
        }
        i += 1;
    }
    for at in braces {
        add(at..at + 1, true, "an opening brace without its closing one".into());
    }
    for (env, span) in envs {
        add(span, true, format!("`{env}` is not closed"));
    }
    if let Some(at) = math {
        add(at..at + 1, true, "mathematics that does not end: write `\\$` for a dollar sign".into());
    }
    // A project may declare more characters, so these are doubts.
    for (at, c) in masked.char_indices().filter(|(_, c)| !typeset(*c)) {
        let message = format!("LaTeX does not know “{c}” (U+{:04X}), and would stop there{}", c as u32, instead(c));
        add(at..at + c.len_utf8(), false, message);
    }
    if masked != body {
        let mut at = 0;
        for (line, blank) in body.split_inclusive('\n').zip(masked.split_inclusive('\n')) {
            if line != blank {
                let first = line.bytes().zip(blank.bytes()).position(|(a, b)| a != b).unwrap_or(0);
                let end = line.trim_end().len();
                add(
                    at + first..at + end.max(first + 1),
                    false,
                    "a comment, from `%` to the end of the line: write `\\%` for a percent sign".into(),
                );
            }
            at += line.len();
        }
    }
    out.sort_by_key(|l| (l.span.start, l.span.end));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "% A file \\begin{requirement}{ABC-NO-01}\n\
\\section{Things}\n\
\\begin{requirement}{ABC-X.ONE-01}[draft][requirement]{First thing}\n\
The thing shall hold 5\\,\\% % not \\end{requirement}\n\
of \\reqref{ABC-X.TWO-01}.\n\
\n\
\\deriveReqt{ABC-X.TWO-01}\n\
% Why two.\n\
\\reqexpect{refine}{ABC-NEW-01}{Show it\n  at work.}\n\
\\reqcover{verify}{TC}\n\
\\end{requirement}\n\
\n\
% ----\n\
\\section{More}\n\
\n\
\\begin{requirement}{ABC-X.TWO-01}{Second}\n\
Text.\n\
\\end{requirement}\n";

    fn changed(f: impl Fn(&mut Parts)) -> String {
        let found = find(FILE).unwrap();
        let mut parts = found[0].parts.clone();
        f(&mut parts);
        rewrite(FILE, &found[0], &parts)
    }

    #[test]
    fn environments_are_found_where_they_stand() {
        let found = find(FILE).unwrap();
        assert_eq!(found.len(), 2);
        let p = &found[0].parts;
        assert_eq!((p.id.as_str(), p.status.as_str(), p.stereotype.as_str()), ("ABC-X.ONE-01", "draft", "requirement"));
        assert_eq!(p.title, "First thing");
        assert!(p.body.starts_with("The thing shall") && p.body.ends_with("of \\reqref{ABC-X.TWO-01}."));
        assert_eq!(p.statements.len(), 3);
        assert_eq!(found[0].line, 3);
        assert_eq!(found[1].parts.status, "");
        assert!(found[1].parts.statements.is_empty());
    }

    #[test]
    fn what_stays_the_same_keeps_its_bytes() {
        assert_eq!(changed(|_| {}), FILE);
        assert_eq!(
            changed(|p| p.status = "accepted".into()),
            FILE.replace("{ABC-X.ONE-01}[draft]", "{ABC-X.ONE-01}[accepted]")
        );
        assert_eq!(changed(|p| p.title = "The thing".into()), FILE.replace("First thing", "The thing"));
        // A statement that goes takes the comment above it; the others stay.
        assert_eq!(
            changed(|p| {
                p.statements.remove(1);
            }),
            FILE.replace("% Why two.\n\\reqexpect{refine}{ABC-NEW-01}{Show it\n  at work.}\n", "")
        );
        assert_eq!(
            changed(|p| p
                .statements
                .insert(1, Statement::Relationship { kind: "trace".into(), target: "ABC-Y-01".into() })),
            FILE.replace("% Why two.", "\\trace{ABC-Y-01}\n% Why two.")
        );
        assert_eq!(
            changed(|p| p.body = "\nNew text.\n\n".into()),
            FILE.replace(
                "The thing shall hold 5\\,\\% % not \\end{requirement}\nof \\reqref{ABC-X.TWO-01}.",
                "New text."
            )
        );
    }

    #[test]
    fn missing_parts_are_added() {
        let found = find(FILE).unwrap();
        let mut parts = found[1].parts.clone();
        parts.status = "proposed".into();
        parts.stereotype = "requirement".into();
        parts.statements.push(Statement::Cover { kind: "verify".into(), prefix: "TC".into() });
        let text = rewrite(FILE, &found[1], &parts);
        assert!(
            text.ends_with("\\begin{requirement}{ABC-X.TWO-01}[proposed][requirement]{Second}\nText.\n\n\\reqcover{verify}{TC}\n\\end{requirement}\n"),
            "{text}"
        );
        let mut parts = found[1].parts.clone();
        parts.stereotype = "requirement".into();
        assert!(rewrite(FILE, &found[1], &parts).contains("{ABC-X.TWO-01}[draft][requirement]{Second}"));
    }

    #[test]
    fn environments_are_added_and_removed() {
        let parts = Parts {
            id: "ABC-Z-01".into(),
            status: "draft".into(),
            stereotype: "requirement".into(),
            title: "Third".into(),
            body: "Words.".into(),
            statements: vec![Statement::Terminal { reason: String::new() }],
        };
        let found = find(FILE).unwrap();
        let text = insert(FILE, found[0].span.end, &parts);
        let again = find(&text).unwrap();
        assert_eq!(again[1].parts, parts);
        assert_eq!(remove(&text, &again[1]), FILE);
        // Under the first heading, before the comment that announces the next.
        let ends = section_ends(FILE);
        assert_eq!(ends.keys().copied().collect::<Vec<_>>(), vec![2, 15]);
        assert_eq!(ends[&2], found[0].span.end);
        let text = insert(FILE, ends[&15], &parts);
        assert!(text.ends_with("\\end{requirement}\n"), "{text}");
        assert_eq!(remove(&text, &find(&text).unwrap()[2]), FILE);
        assert_eq!(
            section_ends("\\chapter{A}\n\\input{a}\n\\chapter{B}\nText.\n\n\\appendix\n"),
            BTreeMap::from([(3, 39)])
        );
    }

    #[test]
    fn long_lines_are_folded() {
        let long = "The thing shall keep every word of a line that goes on well past the width that the sources keep.";
        let two =
            ["The thing shall keep every word of a line that goes on well past the width", "that the sources keep."];
        assert_eq!(fold(long, ""), two.join("\n"));
        assert_eq!(fold(&format!("A.\n\n{long}\nB."), "A."), format!("A.\n\n{}\nB.", two.join("\n")));
        // What the file holds already stays, and so does a comment.
        assert_eq!(fold(long, &format!("A.\n{long}\n")), long);
        assert_eq!(fold(&format!("{long} % Not this."), ""), format!("{long} % Not this."));
        // The lines of an item stand under its text.
        assert_eq!(
            fold(&format!("  \\item {long}"), ""),
            "  \\item The thing shall keep every word of a line that goes on well past the\n    width that the sources keep."
        );
        // A space that belongs to a macro stays in its line, and a word that
        // is wider than the line stays whole.
        let word = "x".repeat(70);
        assert_eq!(fold(&format!("{word} is\\ this."), ""), format!("{word} is\\ this."));
        assert_eq!(fold(&format!("{word} so,\\ this is."), ""), format!("{word} so,\\ this\nis."));
        assert_eq!(fold(&format!("{word}{word} on"), ""), format!("{word}{word}\non"));
    }

    #[test]
    fn identifiers_are_renamed_everywhere() {
        let (text, n) = rename(FILE, &|id| (id.to_string() == "ABC-X.TWO-01").then(|| id.next()));
        assert_eq!(n, 3);
        assert_eq!(text, FILE.replace("ABC-X.TWO-01", "ABC-X.TWO-02"));
    }

    #[test]
    fn plain_text_goes_both_ways() {
        assert_eq!(escape("50 % of a_b & c"), "50 \\% of a\\_b \\& c");
        assert_eq!(unescape("50 \\% of a\\_b \\& c").as_deref(), Some("50 % of a_b & c"));
        assert_eq!(unescape("a \\emph{b}"), None);
        assert_eq!(unescape("a ~ b"), None);
        assert_eq!(unescape("a $x$"), None);
        for c in ESCAPES.map(|(c, _)| c) {
            let plain = format!("a{c} b");
            assert_eq!(unescape(&escape(&plain)), Some(plain));
        }
        assert_eq!(escape("x ≥ 5"), "x $\\geq$ 5");
        assert_eq!((symbol("$\\geq$"), symbol("$x$"), symbol("\\%")), (Some('≥'), None, None));
        assert_eq!(unescape("``quoted'' --- text").as_deref(), Some("``quoted'' --- text"));
    }

    #[test]
    fn a_body_that_would_break_the_document_is_found() {
        let first = |b: &str| lint(b).into_iter().map(|l| (b[l.span].to_string(), l.breaks)).next();
        assert_eq!(first("A \\texttt{log\\_x} of $a_1$ and \\reqref{ABC-X_Y-01}."), None);
        assert_eq!(first("\\begin{tabular}{ll} a & b \\end{tabular}"), None);
        assert_eq!(first("\\hyperref[sec:a_b]{words} \\begin{itemize}\\item a\\end{itemize}"), None);
        assert_eq!(first("a_b"), Some(("_".into(), true)));
        assert_eq!(first("a & b"), Some(("&".into(), true)));
        assert_eq!(first("\\textbf{a"), Some(("{".into(), true)));
        assert_eq!(first("a}"), Some(("}".into(), true)));
        assert_eq!(first("\\begin{itemize}\\item a"), Some(("\\begin{itemize}".into(), true)));
        assert_eq!(first("\\begin{itemize}\\end{enumerate}\\end{itemize}"), Some(("\\end{enumerate}".into(), true)));
        assert_eq!(first("costs $5"), Some(("$".into(), true)));
        assert_eq!(first("\\satisfy{ABC-X-01}"), Some(("\\satisfy".into(), true)));
        assert_eq!(first("50% of it\nand"), Some(("% of it".into(), false)));
        assert_eq!(first("\\end{requirement}"), Some(("\\end{requirement}".into(), true)));
    }

    #[test]
    fn a_character_that_latex_lacks_is_found() {
        assert!(lint("“São Paulo” – 50 €, 5 µs, a → b…").is_empty());
        assert_eq!(lint("a % ≤").len(), 1, "what a comment holds is not typeset");
        let found = lint("At most: x ≤ 5 🙂");
        let passages: Vec<(&str, bool)> =
            found.iter().map(|l| (&"At most: x ≤ 5 🙂"[l.span.clone()], l.breaks)).collect();
        assert_eq!(passages, vec![("≤", false), ("🙂", false)]);
        assert!(found[0].message.ends_with("(U+2264), and would stop there: write `$\\leq$`"), "{}", found[0].message);
        assert!(found[1].message.ends_with("(U+1F642), and would stop there"), "{}", found[1].message);
        assert!(lint("e\u{301}")[0].message.ends_with("as one character"));
    }
}

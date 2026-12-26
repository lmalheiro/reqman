//! The LaTeX sources as they are written: where each artifact stands in its
//! file, what each of its parts says, and a rewriting that touches only the
//! parts that differ.
//!
//! The LaTeX is a specification's only master copy, so an edit is written
//! there (ADR-EDIT.INPLACE-01). Every byte that an edit does not concern stays
//! as it was, so that a difference shows the edit and nothing else
//! (FRE-EDIT.INPLACE-01).

// IMP-IMPORT.SOURCE-01: satisfy FDS-EDIT.INPLACE-04 partial: steps 1 to 5 and the refusals: the passages of an artifact, the texts that replace them, and what would break the document; and the ends of the lines, of step 8
// IMP-IMPORT.ADVICE-01: satisfy FDS-VIEW.FORMULA-01 partial: the advice, in what would break the document or may
// IMP-IMPORT.RECORD-01: satisfy FDS-EDIT.RENAME-02 partial: steps 1 and 3, the record of former keys read and written in the LaTeX sources

use crate::convert::LOSS_ENVS;
use crate::latex;
use reqman_core::ident::{Ident, Key, find_idents};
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

/// Whether every line of a file ends in `\r\n`, as Git for Windows checks
/// texts out.
pub fn ends_as_on_windows(text: &str) -> bool {
    let ends = text.matches('\n').count();
    ends > 0 && ends == text.matches("\r\n").count()
}

/// A file's text as it is worked on: with `\n` alone at the end of each line.
/// One that mixes both kinds stays as it is, or its bytes would be lost.
pub fn unified(text: String) -> String {
    if ends_as_on_windows(&text) { text.replace("\r\n", "\n") } else { text }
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

/// What a statement is about. A requirement's source may hold the groups in
/// any order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    Relationships,
    Obligations,
    Terminal,
}

/// The relationship macros of `reqman.sty`.
const RELATIONSHIPS: [&str; 7] = ["deriveReqt", "refine", "satisfy", "verify", "trace", "copies", "conflictsWith"];

impl Statement {
    fn group(&self) -> Group {
        match self {
            Statement::Relationship { .. } => Group::Relationships,
            Statement::Cover { .. } | Statement::Expect { .. } => Group::Obligations,
            Statement::Terminal { .. } => Group::Terminal,
        }
    }

    fn relates(&self) -> bool {
        self.group() == Group::Relationships
    }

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
    /// The body without the statements that end it, and without the space
    /// that starts each of its lines.
    pub body: String,
    /// Their order counts among those of one group only: the source decides
    /// which group comes first.
    pub statements: Vec<Statement>,
    /// The keys that the artifact had before it was renamed, the earliest
    /// first, from the line of comment right under its header
    /// (FDS-EDIT.RENAME-02).
    pub formerly: Vec<String>,
}

/// The line of comment that keeps a renamed artifact's former keys.
pub fn record(formerly: &[String]) -> String {
    format!("% formerly {}", formerly.join(", "))
}

/// The former keys that a line keeps, if it is the record of them: a comment
/// that says `formerly`, then keys alone, apart by commas.
fn read_record(line: &str) -> Option<Vec<String>> {
    let keys = line.trim().strip_prefix('%')?.trim_start().strip_prefix("formerly ")?;
    let keys: Vec<String> = keys.split(',').map(|k| k.trim().to_string()).collect();
    keys.iter().all(|k| Key::parse(k).is_ok()).then_some(keys)
}

impl Parts {
    /// A whole environment.
    pub fn latex(&self, layout: &Layout) -> String {
        let lead = &layout.indent;
        let mut out = format!("\\begin{{requirement}}{{{}}}", self.id);
        if !self.status.is_empty() || !self.stereotype.is_empty() {
            let status = if self.status.is_empty() { "draft" } else { &self.status };
            out.push_str(&format!("[{status}]"));
        }
        if !self.stereotype.is_empty() {
            out.push_str(&format!("[{}]", self.stereotype));
        }
        out.push_str(&format!("{{{}}}\n", self.title));
        if !self.formerly.is_empty() {
            out.push_str(&format!("{lead}{}\n", record(&self.formerly)));
        }
        if !self.body.trim().is_empty() {
            out.push_str(&format!("{lead}{}\n", indented(self.body.trim(), lead)));
        }
        if !self.statements.is_empty() {
            out.push_str(&format!("\n{lead}{}\n", block("", &[], &self.statements, lead, layout)));
        }
        out.push_str("\\end{requirement}");
        out
    }
}

/// How a specification lays out its requirements, so that what an edit adds
/// looks like the rest. The default is how this specification does.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    /// The space that starts each line of an environment.
    pub indent: String,
    /// Whether the obligations come before the relationships.
    pub obligations_first: bool,
    /// Whether a blank line stands between the two.
    pub apart: bool,
    /// Whether a long statement takes several lines.
    pub folded: bool,
}

impl Layout {
    /// What most of the requirements do, each given with its file's text.
    pub fn of<'a>(all: impl IntoIterator<Item = (&'a str, &'a Found)>) -> Layout {
        let mut indents: BTreeMap<&str, usize> = BTreeMap::new();
        let (mut first, mut apart, mut folded) = (0, 0, 0);
        let vote = |yes: bool| if yes { 1 } else { -1 };
        for (text, f) in all {
            if let Some(i) = &f.indent {
                *indents.entry(i).or_default() += 1;
            }
            for s in f.statements.iter().filter(|s| s.statement.latex().chars().count() > WIDTH) {
                folded += vote(text[s.at.clone()].contains('\n'));
            }
            if let Some([a, b]) = f.statements.windows(2).find(|w| w[0].statement.relates() != w[1].statement.relates())
            {
                first += vote(b.statement.relates());
                apart += vote(text[a.span.end..b.span.start].matches('\n').count() > 1);
            }
        }
        Layout {
            indent: indents.into_iter().max_by_key(|(_, n)| *n).map(|(i, _)| i.to_string()).unwrap_or_default(),
            obligations_first: first > 0,
            apart: apart > 0,
            folded: folded > 0,
        }
    }

    /// The groups of statements, in their order.
    fn groups(&self) -> [Group; 3] {
        if self.obligations_first {
            [Group::Obligations, Group::Terminal, Group::Relationships]
        } else {
            [Group::Relationships, Group::Obligations, Group::Terminal]
        }
    }
}

/// A statement of the block that ends a body, with its place.
#[derive(Clone, Debug)]
struct Placed {
    /// With the comments above it, and the one that ends its line.
    span: Range<usize>,
    /// The macro alone.
    at: Range<usize>,
    statement: Statement,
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
    /// The record of the former keys, from the end of the header's line.
    record: Option<Range<usize>>,
    body: Range<usize>,
    statements: Vec<Placed>,
    /// The space that starts its lines. None if it has nothing but a header.
    indent: Option<String>,
    /// What `parts.body` leaves out at the start of each line after its
    /// first.
    lead: String,
    /// Statements written before the end of the body, which stay in it.
    pub scattered: bool,
}

/// A passage of a source at which LaTeX stops, as far as `lint_in` knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    /// Its line in the file.
    pub line: u32,
    pub words: String,
    pub message: String,
}

/// What LaTeX stops at in a range of a file.
pub(crate) fn stops(text: &str, at: Range<usize>, within: Within) -> Vec<Stop> {
    let found = lint_in(&text[at.clone()], within).into_iter().filter(|l| l.breaks);
    let stop = |l: Lint| {
        let span = at.start + l.span.start..at.start + l.span.end;
        Stop { line: latex::line_at(text, span.start, 1), words: text[span].to_string(), message: l.message }
    };
    found.map(stop).collect()
}

impl Found {
    /// Where its identifier stands in the file.
    pub fn id(&self) -> Range<usize> {
        self.id.clone()
    }

    /// What LaTeX stops at in its title and its body. A note or a reason is set
    /// by the post-processor of the toolchain, which writes a sign such as `_`
    /// as LaTeX takes it.
    pub fn stops(&self, text: &str) -> Vec<Stop> {
        let texts = [self.title.clone(), self.body.clone()];
        texts.into_iter().flat_map(|at| stops(text, at, Within::Requirement)).collect()
    }
}

/// The place of an argument's content, from the position after the argument.
pub(crate) fn content(text: &str, inner: &str, end: usize) -> Range<usize> {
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

/// The space before `at` in its line, if nothing else stands there.
pub(crate) fn line_start(text: &str, at: usize) -> Option<&str> {
    let line = &text[text[..at].rfind('\n').map_or(0, |p| p + 1)..at];
    line.trim().is_empty().then_some(line)
}

/// A text with `lead` before each of its lines but the first and the blank
/// ones.
fn indented(text: &str, lead: &str) -> String {
    let lines = text.split('\n').enumerate();
    let lines = lines.map(|(i, l)| if i == 0 || l.trim().is_empty() { l.to_string() } else { format!("{lead}{l}") });
    lines.collect::<Vec<_>>().join("\n")
}

/// The text that `indented` makes into this one, if there is one.
fn unindented(text: &str, lead: &str) -> Option<String> {
    let lines = text.split('\n').enumerate();
    let lines = lines.map(|(i, l)| if i == 0 || l.trim().is_empty() { Some(l) } else { l.strip_prefix(lead) });
    Some(lines.collect::<Option<Vec<_>>>()?.join("\n"))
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
        // The record of former keys is the line right under the header.
        let record = text[header_end..].split_once('\n').and_then(|(rest, next)| {
            let line = next.split('\n').next().unwrap_or(next).trim_end_matches('\r');
            let keys = rest.trim().is_empty().then(|| read_record(line))??;
            let end = header_end + rest.len() + 1 + line.len();
            Some((header_end..end, keys))
        });
        let head_end = record.as_ref().map_or(header_end, |(r, _)| r.end);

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
        // The comment that ends a statement's line belongs to it, and so do
        // those above it, except above the first, where they may close the
        // body.
        let mut statements: Vec<Placed> = Vec::new();
        for (at, statement) in all.split_off(first) {
            let start = statements.last().map_or(at.start, |s: &Placed| trimmed(text, s.span.end..at.end).start);
            let rest = text[at.end..].split('\n').next().unwrap_or("");
            let end = at.end + if rest.trim_start().starts_with('%') { rest.trim_end().len() } else { 0 };
            statements.push(Placed { span: start..end, at, statement });
        }
        let block = statements.first().map_or(inner_end, |s| s.span.start);
        let body = trimmed(text, head_end..block);
        let indent = line_start(text, statements.first().map_or(body.start, |s| s.span.start)).map(str::to_string);
        let lead = line_start(text, body.start).unwrap_or("");
        let (plain, lead) = match unindented(&text[body.clone()], lead) {
            Some(plain) => (plain, lead.to_string()),
            None => (text[body.clone()].to_string(), String::new()),
        };
        let of = |r: &Range<usize>| text[r.clone()].trim().to_string();
        out.push(Found {
            parts: Parts {
                id: of(&id),
                status: optional.first().map(of).unwrap_or_default(),
                stereotype: optional.get(1).map(of).unwrap_or_default(),
                title: of(&title),
                body: plain,
                statements: statements.iter().map(|s| s.statement.clone()).collect(),
                formerly: record.as_ref().map(|(_, keys)| keys.clone()).unwrap_or_default(),
            },
            line,
            span: start..end,
            id,
            status: optional.first().cloned(),
            stereotype: optional.get(1).cloned(),
            title,
            record: record.map(|(r, _)| r),
            body,
            statements,
            indent,
            lead,
            scattered: first > 0,
        });
        from = end;
    }
    Ok(out)
}

/// For each of `new`, the one of `old` that it is, or whose place it takes.
fn align(old: &[&Statement], new: &[&Statement]) -> Vec<Option<usize>> {
    // How many can stay, from each place on.
    let mut stay = vec![vec![0; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            stay[i][j] = if old[i] == new[j] { stay[i + 1][j + 1] + 1 } else { stay[i + 1][j].max(stay[i][j + 1]) };
        }
    }
    let mut out = vec![None; new.len()];
    let (mut i, mut j) = (0, 0);
    while i < old.len() && j < new.len() {
        if old[i] == new[j] || stay[i + 1][j + 1] == stay[i][j] {
            out[j] = Some(i);
            (i, j) = (i + 1, j + 1);
        } else if stay[i + 1][j] == stay[i][j] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// The statements in the order of the source, each with the place of the one
/// that it is, or that it replaces. One that is added follows those of its
/// group.
fn arrange<'a>(old: &[Placed], new: &'a [Statement], layout: &Layout) -> Vec<(Option<usize>, &'a Statement)> {
    let groups = layout.groups();
    let rank = |s: &Statement| groups.iter().position(|g| *g == s.group()).unwrap_or(0);
    let mut out = Vec::new();
    for group in 0..groups.len() {
        let places: Vec<usize> = (0..old.len()).filter(|&i| rank(&old[i].statement) == group).collect();
        let held: Vec<&Statement> = places.iter().map(|&i| &old[i].statement).collect();
        let wanted: Vec<&Statement> = new.iter().filter(|s| rank(s) == group).collect();
        // The old ones stand at the odd numbers. One that is added stands with
        // the one that it follows or, where its group has none before it, ahead
        // of the group's first or behind the groups that come earlier.
        let mut at = match places.first() {
            Some(first) => 2 * first,
            None => old.iter().rposition(|s| rank(&s.statement) < group).map_or(0, |last| 2 * last + 1),
        };
        for (n, (s, kept)) in wanted.iter().zip(align(&held, &wanted)).enumerate() {
            let place = kept.map(|k| places[k]);
            at = place.map_or(at, |p| 2 * p + 1);
            out.push(((at, group, n), place, *s));
        }
    }
    out.sort_by_key(|(order, ..)| *order);
    out.into_iter().map(|(_, place, s)| (place, s)).collect()
}

/// The block of statements that says `new` where `text` says `old`. Those that
/// stay keep their bytes, and those that change the comments and the space
/// around them.
fn block(text: &str, old: &[Placed], new: &[Statement], lead: &str, layout: &Layout) -> String {
    let written = |s: &Statement| match s.latex() {
        // A note that comes from the source has its lines already.
        l if layout.folded && !l.contains('\n') => indented(&fold(&l, "", lead), lead),
        l => l,
    };
    let mut out = String::new();
    let mut before: Option<&Statement> = None;
    // The first of the old ones whose space above is not written yet.
    let mut next = 1;
    for (place, s) in arrange(old, new, layout) {
        if let Some(before) = before {
            // Where others went, the widest space that they leave.
            let spaces = (next..place.map_or(next, |p| p + 1)).map(|i| &text[old[i - 1].span.end..old[i].span.start]);
            match spaces.max_by_key(|s| s.matches('\n').count()) {
                Some(space) => out.push_str(space),
                None if layout.apart && before.relates() != s.relates() => out.push_str(&format!("\n\n{lead}")),
                None => out.push_str(&format!("\n{lead}")),
            }
        }
        match place.map(|p| &old[p]) {
            Some(o) if o.statement == *s => out.push_str(&text[o.span.clone()]),
            Some(o) => {
                out.push_str(&text[o.span.start..o.at.start]);
                out.push_str(&written(s));
                out.push_str(&text[o.at.end..o.span.end]);
            }
            None => out.push_str(&written(s)),
        }
        next = place.map_or(next, |p| p + 1);
        before = Some(s);
    }
    out
}

/// The file's text with one environment saying `parts`. A part that says what
/// it said keeps its bytes, and so does each statement.
pub fn rewrite(text: &str, found: &Found, parts: &Parts, layout: &Layout) -> String {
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
    let lead = found.indent.as_ref().unwrap_or(&layout.indent);
    // The record goes before a body that starts at the same place.
    let head_end = found.record.as_ref().map_or(found.title.end + 1, |r| r.end);
    if parts.formerly != old.formerly {
        // What stands after the title on its line goes under the record.
        let rest = text[head_end..].split('\n').next().unwrap_or_default();
        let line = match &found.record {
            _ if parts.formerly.is_empty() => String::new(),
            None if !rest.trim().is_empty() => format!("\n{lead}{}\n{lead}", record(&parts.formerly)),
            _ => format!("\n{lead}{}", record(&parts.formerly)),
        };
        edits.push((found.record.clone().unwrap_or(head_end..head_end), line));
    }
    // The body and its statements are one piece, so that the space between
    // them is settled here.
    let bare = found.body.is_empty();
    let body = match parts.body.trim() {
        b if b == old.body => text[found.body.clone()].to_string(),
        b if bare => indented(&fold(b, "", lead), lead),
        b => indented(&fold(b, &old.body, &found.lead), &found.lead),
    };
    let statements = block(text, &found.statements, &parts.statements, lead, layout);
    let body_at = if bare { head_end..head_end } else { found.body.clone() };
    let mut piece = String::new();
    if bare && !body.is_empty() {
        piece.push_str(&format!("\n{lead}"));
    }
    piece.push_str(&body);
    if !statements.is_empty() {
        match found.statements.first() {
            Some(first) if bare == body.is_empty() => piece.push_str(&text[body_at.end..first.span.start]),
            _ if !body.is_empty() => piece.push_str(&format!("\n\n{lead}")),
            _ if bare => piece.push_str(&format!("\n{lead}")),
            // The space above the body that goes is theirs.
            _ => {}
        }
        piece.push_str(&statements);
    }
    edits.push((body_at.start..found.statements.last().map_or(body_at.end, |s| s.span.end), piece));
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
pub fn insert(text: &str, at: usize, parts: &Parts, layout: &Layout) -> String {
    let parts = Parts { body: fold(&parts.body, "", &layout.indent), ..parts.clone() };
    put(text, at, &parts.latex(layout))
}

/// The file's text without one environment.
pub fn remove(text: &str, found: &Found) -> String {
    cut(text, &found.span)
}

/// The file's text with an environment put after the position `at`, and a
/// blank line on both of its sides.
pub(crate) fn put(text: &str, at: usize, environment: &str) -> String {
    let (before, after) = text.split_at(at);
    let mut out = String::with_capacity(text.len() + environment.len() + 4);
    out.push_str(before);
    out.push_str(if before.is_empty() || before.ends_with("\n\n") { "" } else { "\n\n" });
    out.push_str(environment);
    let blank = |line: &str| line.trim().is_empty();
    out.push_str(match after.split_once('\n') {
        _ if after.is_empty() => "\n",
        Some((rest, next)) if blank(rest) && next.split('\n').next().is_some_and(blank) => "",
        Some((rest, _)) if blank(rest) => "\n",
        _ => "\n\n",
    });
    out.push_str(after);
    out
}

/// The file's text without what lies in a range, and one blank line there.
pub(crate) fn cut(text: &str, range: &Range<usize>) -> String {
    let before = text[..range.start].trim_end();
    let after = text[range.end..].trim_start_matches(['\n', '\r', ' ', '\t']);
    match (before.is_empty(), after.is_empty()) {
        (_, true) => format!("{before}\n"),
        (true, false) => after.to_string(),
        (false, false) => format!("{before}\n\n{after}"),
    }
}

/// The widest line that an edit leaves, as this specification's sources keep
/// theirs.
const WIDTH: usize = 78;

/// `new` with its long lines folded, except those that `old` holds as well.
/// Each line is to stand after `lead`. To LaTeX, a line break is the space
/// that it replaces.
pub(crate) fn fold(new: &str, old: &str, lead: &str) -> String {
    let width = WIDTH.saturating_sub(lead.chars().count());
    let held: HashSet<&str> = old.lines().collect();
    let lines = new.split('\n').map(|line| {
        // A comment goes on to the end of its line, so that line stays whole.
        if line.chars().count() <= width || held.contains(line) || mask_comments(line) != line {
            return line.to_string();
        }
        let text = line.trim_start();
        let mut margin = line[..line.len() - text.len()].to_string();
        let mut out = margin.clone();
        if text.starts_with("\\item") {
            margin.push_str("  ");
        }
        let (mut column, mut first, mut glued) = (out.chars().count(), true, false);
        for word in text.split(' ').filter(|w| !w.is_empty()) {
            let w = word.chars().count();
            if !first && !glued && column + 1 + w > width {
                out.push('\n');
                out.push_str(&margin);
                column = margin.chars().count();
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

/// Macros that name artifacts, besides the relationships, and how many
/// arguments come before the one that does.
const REFERRING: [(&str, usize); 4] =
    [("reqref", 0), ("reqexpect", 1), ("localreqdiagram", 1), ("localreqdiagrams", 1)];

/// The identifiers by which a text refers to artifacts, each with its place:
/// in its relationships and obligations, in `\reqref`, and in the diagrams of
/// artifacts. Any other, such as one that a sentence or a comment only
/// mentions, is none.
pub fn references(text: &str) -> Vec<(Range<usize>, Ident)> {
    let masked = mask_comments(text);
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(p) = masked[at..].find('\\') {
        let start = at + p;
        let Some((name, after)) = latex::macro_at(&masked, start) else {
            at = start + 1;
            continue;
        };
        at = after.max(start + 1);
        let before = match REFERRING.iter().find(|(m, _)| *m == name) {
            Some((_, n)) => *n,
            None if RELATIONSHIPS.contains(&name) => 0,
            None => continue,
        };
        let mut next = after + usize::from(masked[after..].starts_with('*'));
        while let Some((_, end)) = latex::opt_arg(&masked, next) {
            next = end;
        }
        let skipped = (0..before).try_fold(next, |i, _| latex::arg(&masked, i).map(|(_, end)| end));
        let Some((names, end)) = skipped.and_then(|i| latex::arg(&masked, i)) else { continue };
        let from = content(&masked, names, end).start;
        out.extend(find_idents(names).into_iter().map(|f| (from + f.start..from + f.end, f.ident)));
    }
    out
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

/// Macros that take names, in which an underscore stands for itself, and how
/// many come before their text.
const NAMING: [(&str, usize); 24] = [
    ("reqref", 1),
    ("hyperref", 0),
    ("ref", 1),
    ("pageref", 1),
    ("nameref", 1),
    ("autoref", 1),
    ("cref", 1),
    ("Cref", 1),
    ("label", 1),
    ("cite", 1),
    ("url", 1),
    ("path", 1),
    ("href", 1),
    ("srcref", 2),
    ("pgsrc", 2),
    ("rfcsec", 2),
    ("reqdiaglink", 1),
    ("localreqdiagram", 2),
    ("localreqdiagrams", 2),
    ("includegraphics", 1),
    ("textcolor", 1),
    ("colorbox", 1),
    ("multicolumn", 2),
    ("ensuremath", 1),
];

/// Macros that print all that they take. What others do with it, only LaTeX
/// knows.
const PRINTING: [&str; 17] = [
    "textbf",
    "emph",
    "textit",
    "textsl",
    "texttt",
    "textsc",
    "textsf",
    "textrm",
    "textup",
    "textnormal",
    "textsuperscript",
    "mbox",
    "underline",
    "footnote",
    "caption",
    "paragraph",
    "item",
];

/// The environments that hold text, and those that hold mathematics, without
/// their stars.
const TEXT_ENVS: [&str; 15] = [
    "itemize",
    "enumerate",
    "description",
    "tabular",
    "tabularx",
    "xltabular",
    "longtable",
    "table",
    "figure",
    "quote",
    "quotation",
    "center",
    "flushleft",
    "flushright",
    "minipage",
];
const MATH_ENVS: [&str; 10] =
    ["equation", "align", "alignat", "flalign", "gather", "multline", "eqnarray", "displaymath", "math", "array"];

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
        ('\u{2070}'..='\u{209f}', _) => ": write a power or an index as a formula, such as `$10^{38}$`".into(),
        (c, _) if c.is_whitespace() => ": write a space".into(),
        _ => String::new(),
    }
}

/// A power as a formula, of the base that ends at `base` and the exponent
/// that starts at `exponent`: `$10^{38}$` for `10^38`.
fn power(text: &str, base: usize, exponent: usize) -> String {
    let start = text[..base].trim_end_matches(|c: char| c.is_alphanumeric() || c == '.').len();
    let base = text[start..base].trim_start_matches('.');
    let after = &text[exponent..];
    let exponent = match after.strip_prefix('{') {
        Some(rest) => rest.find('}').map_or("", |e| &rest[..e]),
        None => {
            let sign = usize::from(after.starts_with('-'));
            let len = after[sign..].find(|c: char| !c.is_alphanumeric()).unwrap_or(after.len() - sign);
            &after[..sign + len]
        }
    };
    let base = if base.is_empty() { "x" } else { base };
    let exponent = if exponent.trim().is_empty() { "n" } else { exponent.trim() };
    format!("${base}^{{{exponent}}}$")
}

/// What a text is part of, which says what it may not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Within {
    Requirement,
    /// A section, whose heading, artifacts and inputs frame its text.
    Section,
}

/// What in a body would break the document it is part of, or may.
pub fn lint(body: &str) -> Vec<Lint> {
    lint_in(body, Within::Requirement)
}

/// What in a text would break the document, or the part of it that holds the
/// text, or may.
pub fn lint_in(body: &str, within: Within) -> Vec<Lint> {
    let section = within == Within::Section;
    let masked = mask_comments(body);
    let bytes = masked.as_bytes();
    let mut out = Vec::new();
    let mut add = |span: Range<usize>, breaks: bool, message: String| {
        out.push(Lint { span, message, breaks });
    };
    let mut braces: Vec<usize> = Vec::new();
    let mut envs: Vec<(String, Range<usize>)> = Vec::new();
    // What the macros take that this function does not know.
    let mut taken: Vec<(Range<usize>, &str)> = Vec::new();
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
                    if env == "requirement" && section {
                        add(span, true, "an artifact is no part of a section's own text: add it with its form".into());
                    } else if env == "document" {
                        add(span, true, format!("`\\{name}{{document}}` belongs in the main file alone"));
                    } else if section && name == "begin" && crate::narrative::verbatim(env) {
                        // What shows as it is written means nothing to LaTeX.
                        let close = format!("\\end{{{env}}}");
                        match masked[e..].find(&close) {
                            Some(p) => i = e + p + close.len(),
                            None => {
                                add(span, true, format!("`{env}` is not closed"));
                                i = masked.len();
                            }
                        }
                        continue;
                    } else if env == "requirement" {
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
                if name == "verb" && section {
                    let sign = masked[after..].trim_start_matches('*').chars().next();
                    let from = after + usize::from(masked[after..].starts_with('*')) + sign.map_or(0, char::len_utf8);
                    match sign.and_then(|s| masked[from..].split('\n').next()?.find(s).map(|p| from + p + s.len_utf8())) {
                        Some(end) => i = end,
                        None => {
                            add(here, true, "`\\verb` does not end on its line".into());
                            i = after;
                        }
                    }
                    continue;
                }
                if name == "verb" {
                    add(here, true, "a requirement's body cannot hold `\\verb`: write `\\texttt{…}`".into());
                } else if section && matches!(name, "input" | "include" | "appendix") {
                    add(here, true, format!("`\\{name}` frames the text of a section: write it in the file"));
                } else if section && matches!(name, "chapter" | "section" | "subsection" | "subsubsection") {
                    add(here, true, format!("`\\{name}` starts another section: write it in the file"));
                } else if matches!(name, "chapter" | "section" | "subsection" | "subsubsection" | "input" | "include") {
                    add(here, true, format!("`\\{name}` belongs outside a requirement"));
                } else if RELATIONSHIPS.contains(&name) || matches!(name, "reqcover" | "reqexpect" | "reqterminal") {
                    let home = if section { "an artifact" } else { "the lists of relationships and obligations" };
                    add(here, true, format!("`\\{name}` belongs in {home}"));
                }
                match name {
                    "[" | "(" => math = Some(i),
                    "]" | ")" => math = None,
                    // An accent, which a power written so often is not.
                    "^" if math.is_none() => {
                        let next = masked[after..].trim_start_matches('{').chars().next();
                        if let Some(d) = next.filter(char::is_ascii_digit) {
                            let instead = power(&masked, i, after);
                            let message = format!("`\\^` sets a circumflex over the {d}: for a power, write `{instead}`");
                            add(i..after, false, message);
                        }
                    }
                    _ => {}
                }
                i = after;
                if let Some((_, names)) = NAMING.iter().find(|(m, _)| *m == name) {
                    i += usize::from(masked[i..].starts_with('*'));
                    while let Some((_, e)) = latex::opt_arg(&masked, i) {
                        i = e;
                    }
                    for _ in 0..*names {
                        i = latex::arg(&masked, i).map_or(i, |(_, e)| e);
                    }
                } else if name.starts_with(|c: char| c.is_ascii_alphabetic()) && !PRINTING.contains(&name) {
                    let mut e = after;
                    while let Some((inner, end)) = latex::opt_arg(&masked, e).or_else(|| latex::arg(&masked, e)) {
                        taken.push((content(&masked, inner, end), name));
                        e = end;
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
            c @ (b'_' | b'^' | b'#' | b'&') => {
                let (c, write) = (c as char, escape(&(c as char).to_string()));
                let within = |known: &[&str]| envs.iter().any(|(e, _)| known.contains(&e.trim_end_matches('*')));
                let cell = c == '&' && within(&["tabular", "tabularx", "xltabular", "longtable"]);
                let own = taken.iter().rfind(|(r, _)| r.contains(&i));
                // A word alone is likely a name, such as a path or a key.
                let name = own.is_some_and(|(r, _)| !masked[r.clone()].contains(char::is_whitespace));
                if !(math.is_some() || within(&MATH_ENVS) || within(LOSS_ENVS) || cell || name) {
                    let env = envs.iter().rfind(|(e, _)| !TEXT_ENVS.contains(&e.trim_end_matches('*')));
                    let reader = own.map(|(_, m)| format!("`\\{m}`")).or(env.map(|(e, _)| format!("`{e}`")));
                    match reader {
                        Some(r) => {
                            add(i..i + 1, false, format!("write `{write}`, unless {r} reads `{c}` in its own way"))
                        }
                        None if c == '^' => {
                            let instead = power(&masked, i, i + 1);
                            let message = format!(
                                "for a power, write `{instead}`, and `{write}` for the sign itself: alone, `^` breaks the document"
                            );
                            add(i..i + 1, true, message)
                        }
                        None => add(i..i + 1, true, format!("write `{write}`: alone, `{c}` breaks the document")),
                    }
                }
                // In a formula, a script takes one character: `10^38` raises
                // the 3 alone, as LaTeX sets it.
                let digits = masked[i + 1..].bytes().take_while(u8::is_ascii_digit).count();
                if matches!(c, '^' | '_') && digits > 1 && (math.is_some() || within(&MATH_ENVS)) {
                    let start = masked[..i].trim_end_matches(|c: char| c.is_alphanumeric() || c == '.').len();
                    let start = start - usize::from(masked[..start].ends_with('\\'));
                    let (base, number) = (masked[start..i].trim_start_matches('.'), &masked[i + 1..i + 1 + digits]);
                    let (does, what) = if c == '^' { ("raises", "power") } else { ("lowers", "index") };
                    let message = format!(
                        "`{base}{c}{number}` {does} the {} alone, as LaTeX sets it: \
                         for the {what} {number}, write `{base}{c}{{{number}}}`",
                        &number[..1]
                    );
                    add(i..i + 1 + digits, false, message);
                }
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
        let dollar = if masked[at..].starts_with('$') { ": write `\\$` for a dollar sign" } else { "" };
        add(at..at + 1, true, format!("mathematics that does not end{dollar}"));
    }
    // A project may declare more characters, so these are doubts.
    for (at, c) in masked.char_indices().filter(|(_, c)| !typeset(*c)) {
        let message = format!("LaTeX does not know “{c}” (U+{:04X}), and would stop there{}", c as u32, instead(c));
        add(at..at + c.len_utf8(), false, message);
    }
    // An author may keep a comment in a section, as in any other text of a
    // document; a requirement says what it says.
    if masked != body && !section {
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

    // IMP-TEST.ADVICE-01: satisfy TC-VIEW.FORMULA-01 partial: the note of step 1, and step 6, on texts alone
    // IMP-TEST.RECORDLINES-01: satisfy TC-EDIT.RENAMES-02 partial: the record of step 1, written, read back, changed and taken away, on texts alone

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
        rewrite(FILE, &found[0], &parts, &Layout::default())
    }

    #[test]
    fn what_latex_stops_at_has_its_line() {
        let text = "Words.\n\\begin{requirement}{ABC-X-01}[draft][t]{A title & more}\n  The file a\\_b, and\n  \\emph{the} \
                    file c_d.\n\n  \\reqexpect{verify}{DES-Y-01}{of e_f}\n  \\reqcover{refine}{USE}\n\\end{requirement}\n";
        let found = find(text).unwrap();
        let stops: Vec<(u32, String)> = found[0].stops(text).into_iter().map(|s| (s.line, s.words)).collect();
        assert_eq!(stops, [(2, "&".to_string()), (4, "_".to_string())], "and none in the note");
        assert_eq!(&text[found[0].id()], "ABC-X-01");
    }

    #[test]
    fn a_text_refers_to_the_artifacts_that_its_macros_name() {
        let text = "ABC-A-01 and \\texttt{ABC-B-01} are words, \\reqref{ABC-C-01} is not, nor\\\\\\reqref [the fourth]{ ABC-D-01 }.\n\
% \\reqref{ABC-E-01}\n\
\\localreqdiagram*[8cm]{fig:x-01}{ABC-F-01, ABC-G-02}{Of ABC-H-01.}\n\
\\deriveReqt{ABC-I-01} \\reqexpect{refine}{ABC-J-01}{As ABC-K-01.}\n\
\\reqcover{verify}{TC} \\reqref{ABC-L} \\reqref \\satisfy";
        let found = references(text);
        let named: Vec<&str> = found.iter().map(|(at, _)| &text[at.clone()]).collect();
        assert_eq!(named, ["ABC-C-01", "ABC-D-01", "ABC-F-01", "ABC-G-02", "ABC-I-01", "ABC-J-01"]);
        assert!(found.iter().all(|(at, id)| text[at.clone()] == id.to_string()));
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
    fn one_kind_of_line_ends_is_worked_on() {
        let plain = "One\n\nTwo\n";
        let windows = "One\r\n\r\nTwo\r\n";
        assert!(ends_as_on_windows(windows) && !ends_as_on_windows(plain) && !ends_as_on_windows("One"));
        assert_eq!(unified(windows.into()), plain);
        assert_eq!(unified(plain.into()), plain);
        // Which lines end how would be lost.
        let mixed = "One\r\nTwo\n";
        assert!(!ends_as_on_windows(mixed));
        assert_eq!(unified(mixed.into()), mixed);
    }

    #[test]
    fn missing_parts_are_added() {
        let found = find(FILE).unwrap();
        let mut parts = found[1].parts.clone();
        parts.status = "proposed".into();
        parts.stereotype = "requirement".into();
        parts.statements.push(Statement::Cover { kind: "verify".into(), prefix: "TC".into() });
        let text = rewrite(FILE, &found[1], &parts, &Layout::default());
        assert!(
            text.ends_with("\\begin{requirement}{ABC-X.TWO-01}[proposed][requirement]{Second}\nText.\n\n\\reqcover{verify}{TC}\n\\end{requirement}\n"),
            "{text}"
        );
        let mut parts = found[1].parts.clone();
        parts.stereotype = "requirement".into();
        assert!(
            rewrite(FILE, &found[1], &parts, &Layout::default()).contains("{ABC-X.TWO-01}[draft][requirement]{Second}")
        );
    }

    #[test]
    fn the_former_keys_stand_right_under_the_header() {
        // Added, read back, changed and taken away; nothing else moves.
        let renamed = changed(|p| p.formerly = vec!["ABC-X.FIRST".into()]);
        assert_eq!(renamed, FILE.replace("{First thing}\n", "{First thing}\n% formerly ABC-X.FIRST\n"));
        let found = find(&renamed).unwrap();
        let before = find(FILE).unwrap();
        assert_eq!(found[0].parts.formerly, ["ABC-X.FIRST"]);
        assert_eq!((&found[0].parts.body, found[0].line), (&before[0].parts.body, before[0].line));
        let again = |f: &dyn Fn(&mut Parts)| {
            let mut parts = found[0].parts.clone();
            f(&mut parts);
            rewrite(&renamed, &found[0], &parts, &Layout::default())
        };
        assert_eq!(again(&|_| {}), renamed);
        assert_eq!(
            again(&|p| p.formerly.push("ABC-Y.ONE".into())),
            FILE.replace("{First thing}\n", "{First thing}\n% formerly ABC-X.FIRST, ABC-Y.ONE\n")
        );
        assert_eq!(again(&|p| p.formerly.clear()), FILE);
        assert_eq!(
            again(&|p| {
                p.formerly.clear();
                p.body = "Other text.".into();
            }),
            FILE.replace("The thing shall hold 5\\,\\% % not \\end{requirement}\nof \\reqref{ABC-X.TWO-01}.", "Other text.")
        );

        // At the indentation of the lines, and before a body that it lacked.
        let text = other(1, |p| p.formerly = vec!["ABC-X.SECOND".into()]);
        assert!(text.contains("{Second}\n  % formerly ABC-X.SECOND\n\n  Text.\n"), "{text}");
        let bare = "\\begin{requirement}{ABC-X.TWO-01}{Second}\n\\end{requirement}\n";
        let found = find(bare).unwrap();
        let parts = Parts { formerly: vec!["ABC-X.B".into()], body: "Text.".into(), ..found[0].parts.clone() };
        let text = rewrite(bare, &found[0], &parts, &Layout::default());
        assert_eq!(text, "\\begin{requirement}{ABC-X.TWO-01}{Second}\n% formerly ABC-X.B\nText.\n\\end{requirement}\n");
        assert_eq!(find(&text).unwrap()[0].parts, parts);

        // What stood after the title on its line comes under the record.
        let label = FILE.replace("{First thing}\n", "{First thing}\\label{r:one}\n");
        let found = find(&label).unwrap();
        let parts = Parts { formerly: vec!["ABC-X.FIRST".into()], ..found[0].parts.clone() };
        let text = rewrite(&label, &found[0], &parts, &Layout::default());
        assert_eq!(text, FILE.replace("{First thing}\n", "{First thing}\n% formerly ABC-X.FIRST\n\\label{r:one}\n"));
        assert_eq!(find(&text).unwrap()[0].parts.formerly, ["ABC-X.FIRST"]);

        // Any other comment there is part of the body.
        for line in ["% formerly, it held 4 \\%.", "% formerly ABC X", "% Formerly ABC-X.A"] {
            let text = FILE.replace("{First thing}\n", &format!("{{First thing}}\n{line}\n"));
            let found = find(&text).unwrap();
            assert!(found[0].parts.formerly.is_empty() && found[0].parts.body.starts_with(line), "{line}");
        }
    }

    /// As another specification lays them out: indented, the obligations
    /// first, a blank line before the relationships, and long notes folded.
    const OTHER: &str = r"\begin{requirement}{ABC-X.ONE-01}[draft][requirement]{First thing}

  The thing shall hold,
  and this holds:
  \begin{itemize}
    \item one thing.
  \end{itemize}

  \reqexpect{refine}{ABC-NEW-01}{Show it at work, where everything else that was
  said to hold still holds.}
  % Not yet.
  \reqcover{verify}{TC} % See above.

  \refine{ABC-X.TWO-01}
  \trace{ABC-X.SIX-01}
\end{requirement}

\begin{requirement}{ABC-X.TWO-01}[draft][requirement]{Second}

  Text.
\end{requirement}
";

    /// Edits the requirement at a place in the other specification.
    fn other(i: usize, f: impl Fn(&mut Parts)) -> String {
        let found = find(OTHER).unwrap();
        let layout = Layout::of(found.iter().map(|f| (OTHER, f)));
        let mut parts = found[i].parts.clone();
        // A draft names the relationships first, whatever the source does.
        parts.statements.sort_by_key(|s| !s.relates());
        f(&mut parts);
        rewrite(OTHER, &found[i], &parts, &layout)
    }

    fn relationship(kind: &str, target: &str) -> Statement {
        Statement::Relationship { kind: kind.into(), target: target.into() }
    }

    #[test]
    fn a_specification_keeps_its_own_layout() {
        let found = find(OTHER).unwrap();
        let layout = Layout::of(found.iter().map(|f| (OTHER, f)));
        assert_eq!(layout, Layout { indent: "  ".into(), obligations_first: true, apart: true, folded: true });
        // The text stands at the margin, and goes back where it was.
        assert_eq!(
            found[0].parts.body,
            "The thing shall hold,\nand this holds:\n\\begin{itemize}\n  \\item one thing.\n\\end{itemize}"
        );
        assert_eq!(other(0, |_| {}), OTHER);
        assert_eq!(other(0, |p| p.title = "The thing".into()), OTHER.replace("First thing", "The thing"));
        assert_eq!(
            other(0, |p| p.body = p.body.replace("\n\\end{", "\n  \\item another.\n\\end{")),
            OTHER.replace("one thing.\n", "one thing.\n    \\item another.\n")
        );
        let more = "One more paragraph, which is long enough to take two lines with the space before it.";
        assert_eq!(
            other(1, |p| p.body.push_str(&format!("\n\n{more}"))),
            OTHER.replace("  Text.\n", &format!("  Text.\n\n  {}\n", more.replace("space before", "space\n  before")))
        );
    }

    #[test]
    fn a_statement_goes_where_the_source_would_have_it() {
        // Added: after those of its group.
        assert_eq!(
            other(0, |p| p.statements.insert(2, relationship("satisfy", "ABC-Y-01"))),
            OTHER.replace("\\trace{ABC-X.SIX-01}\n", "\\trace{ABC-X.SIX-01}\n  \\satisfy{ABC-Y-01}\n")
        );
        let cover = |kind: &str| Statement::Cover { kind: kind.into(), prefix: "TC".into() };
        assert_eq!(
            other(0, |p| p.statements.push(cover("satisfy"))),
            OTHER.replace("% See above.\n", "% See above.\n  \\reqcover{satisfy}{TC}\n")
        );
        // Changed: in its place, with its comments, and folded like the others.
        assert_eq!(
            other(0, |p| p.statements[3] = cover("satisfy")),
            OTHER.replace("\\reqcover{verify}", "\\reqcover{satisfy}")
        );
        let change =
            |note: &str| Statement::Expect { kind: "refine".into(), target: "ABC-NEW-01".into(), note: note.into() };
        assert_eq!(
            other(0, |p| p.statements[2] = change("Show it at work, and then show that all of it still holds.")),
            OTHER.replace(
                "where everything else that was\n  said to hold still holds.",
                "and then show that all of it\n  still holds."
            )
        );
        // Removed: with its comments, and the groups stay apart.
        assert_eq!(
            other(0, |p| {
                p.statements.remove(3);
            }),
            OTHER.replace("  % Not yet.\n  \\reqcover{verify}{TC} % See above.\n", "")
        );
        assert_eq!(
            other(0, |p| {
                p.statements.remove(0);
            }),
            OTHER.replace("  \\refine{ABC-X.TWO-01}\n", "")
        );
        // The first of a group, and the first of all.
        let both = "  Text.\n\n  \\reqcover{verify}{TC}\n\n  \\refine{ABC-X.ONE-01}\n";
        let text = other(1, |p| p.statements = vec![relationship("refine", "ABC-X.ONE-01"), cover("verify")]);
        assert_eq!(text, OTHER.replace("  Text.\n", both));
        let text = other(0, |p| p.statements.retain(Statement::relates));
        let found = find(&text).unwrap();
        let layout = Layout { indent: "  ".into(), obligations_first: true, apart: true, folded: true };
        let mut parts = found[0].parts.clone();
        parts.statements.push(Statement::Terminal { reason: String::new() });
        assert!(
            rewrite(&text, &found[0], &parts, &layout).contains("\n\n  \\reqterminal\n\n  \\refine{ABC-X.TWO-01}\n"),
            "{text}"
        );
    }

    #[test]
    fn the_space_around_what_goes_and_comes_is_settled() {
        let whole = "\\begin{requirement}{ABC-Z-01}{Third}\n  Words.\n\n  \\refine{ABC-X-01}\n\\end{requirement}\n";
        let edit = |text: &str, body: &str, statements: &[Statement]| {
            let found = find(text).unwrap();
            let parts = Parts { body: body.into(), statements: statements.to_vec(), ..found[0].parts.clone() };
            rewrite(text, &found[0], &parts, &Layout { indent: "  ".into(), ..Layout::default() })
        };
        let refine = [relationship("refine", "ABC-X-01")];
        let bare = "\\begin{requirement}{ABC-Z-01}{Third}\n\\end{requirement}\n";
        let without_body = whole.replace("  Words.\n\n", "");
        let without_statements = whole.replace("\n  \\refine{ABC-X-01}\n", "");
        for (from, body, statements, to) in [
            (whole, "", &refine[..], without_body.as_str()),
            (whole, "Words.", &[][..], without_statements.as_str()),
            (bare, "Words.", &refine[..], whole),
            (bare, "", &refine[..], without_body.as_str()),
            (bare, "Words.", &[][..], without_statements.as_str()),
            (without_body.as_str(), "Words.", &refine[..], whole),
            (without_statements.as_str(), "Words.", &refine[..], whole),
            (without_body.as_str(), "", &[][..], bare),
        ] {
            assert_eq!(edit(from, body, statements), to, "from {from}");
        }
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
            formerly: Vec::new(),
        };
        let found = find(FILE).unwrap();
        let text = insert(FILE, found[0].span.end, &parts, &Layout::default());
        let again = find(&text).unwrap();
        assert_eq!(again[1].parts, parts);
        assert_eq!(remove(&text, &again[1]), FILE);
        let renamed = Parts { formerly: vec!["ABC-Y".into()], ..parts.clone() };
        let text = insert(FILE, found[0].span.end, &renamed, &Layout::default());
        assert!(text.contains("{Third}\n% formerly ABC-Y\nWords.\n"), "{text}");
        assert_eq!(find(&text).unwrap()[1].parts, renamed);
        // Lines that stand close to what follows get a blank line on both sides.
        let close = "\\begin{requirement}{ABC-A-01}{A}\nA.\n\\end{requirement}\n\\section{B}\n";
        let text = insert(close, find(close).unwrap()[0].span.end, &parts, &Layout::default());
        assert!(text.contains("\\end{requirement}\n\n\\begin{requirement}{ABC-Z-01}"), "{text}");
        assert!(text.ends_with("\\end{requirement}\n\n\\section{B}\n"), "{text}");
    }

    #[test]
    fn long_lines_are_folded() {
        let long = "The thing shall keep every word of a line that goes on well past the width that the sources keep.";
        let two =
            ["The thing shall keep every word of a line that goes on well past the width", "that the sources keep."];
        assert_eq!(fold(long, "", ""), two.join("\n"));
        assert_eq!(fold(&format!("A.\n\n{long}\nB."), "A.", ""), format!("A.\n\n{}\nB.", two.join("\n")));
        // What the file holds already stays, and so does a comment.
        assert_eq!(fold(long, &format!("A.\n{long}\n"), ""), long);
        assert_eq!(fold(&format!("{long} % Not this."), "", ""), format!("{long} % Not this."));
        // The lines of an item stand under its text.
        assert_eq!(
            fold(&format!("  \\item {long}"), "", ""),
            "  \\item The thing shall keep every word of a line that goes on well past the\n    width that the sources keep."
        );
        // A space that belongs to a macro stays in its line, and a word that
        // is wider than the line stays whole.
        let word = "x".repeat(70);
        assert_eq!(fold(&format!("{word} is\\ this."), "", ""), format!("{word} is\\ this."));
        assert_eq!(fold(&format!("{word} so,\\ this is."), "", ""), format!("{word} so,\\ this\nis."));
        assert_eq!(fold(&format!("{word}{word} on"), "", ""), format!("{word}{word}\non"));
        // The space that each line starts with takes its part of the width.
        assert_eq!(fold(&format!("{word} and so"), "", ""), format!("{word} and so"));
        assert_eq!(fold(&format!("{word} and so"), "", "  "), format!("{word} and\nso"));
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
        assert_eq!(first("\\[ a_1"), Some(("\\".into(), true)));
        assert_eq!(first("\\srcref{a_b.rs}{4}{a_b}"), Some(("_".into(), true)));
        assert_eq!(first("\\begin{center} a & b \\end{center}"), Some(("&".into(), true)));
    }

    #[test]
    fn what_only_latex_can_tell_is_no_error() {
        let none = [
            "\\pgsrc{src/a_b.rs}{4}{\\texttt{a\\_b}} and \\gls{a_b}, \\foo[w_1]{x}{c_d}",
            "\\begin{align*} a_1 &= b^2 \\end{align*} and \\[ a_1 \\] and \\(b_1\\)",
            "\\begin{longtable}{ll} a & b \\end{longtable}",
            "\\begin{figure}\\begin{tikzpicture}\\node (a_b) {x}; & ^\\end{tikzpicture}\\end{figure}",
            "\\begin{tikzcd} a & b \\end{tikzcd}",
        ];
        for body in none {
            assert_eq!(lint(body), vec![], "{body}");
        }
        let doubts = |b: &str| lint(b).into_iter().map(|l| (l.message, l.breaks)).collect::<Vec<_>>();
        assert_eq!(
            doubts("\\citep{a_b, c}"),
            [("write `\\_`, unless `\\citep` reads `_` in its own way".to_string(), false)]
        );
        assert_eq!(
            doubts("\\begin{bytefield}{8} a & b \\end{bytefield}"),
            [("write `\\&`, unless `bytefield` reads `&` in its own way".to_string(), false)]
        );
    }

    #[test]
    fn a_power_outside_a_formula_is_written_as_one() {
        let found = |b: &str| lint(b).into_iter().map(|l| (b[l.span].to_string(), l.message, l.breaks)).collect::<Vec<_>>();
        let caret = |power: &str| {
            format!("for a power, write `{power}`, and `\\textasciicircum{{}}` for the sign itself: alone, `^` breaks the document")
        };
        assert_eq!(found("is 1.7 × 10^38."), [("^".to_string(), caret("$10^{38}$"), true)]);
        assert_eq!(found("e^{-x}, x^-2 and ^"), [
            ("^".to_string(), caret("$e^{-x}$"), true),
            ("^".to_string(), caret("$x^{-2}$"), true),
            ("^".to_string(), caret("$x^{n}$"), true),
        ]);
        let accent = "`\\^` sets a circumflex over the 3: for a power, write `$10^{38}$`".to_string();
        assert_eq!(found("is 10\\^38"), [("\\^".to_string(), accent.clone(), false)]);
        assert_eq!(found("is 10\\^{38}"), [("\\^".to_string(), accent, false)]);
        assert!(lint("caf\\'e, x\\^{}y, \\^o, $10^{38}$, \\(10^{38}\\), 10\\textsuperscript{38}").is_empty());
        let found = lint("10³⁸");
        assert_eq!(found.len(), 1);
        assert!(found[0].message.ends_with("as a formula, such as `$10^{38}$`"), "{}", found[0].message);
    }

    #[test]
    fn a_script_of_two_digits_in_a_formula_is_noted() {
        let found = |b: &str| lint(b).into_iter().map(|l| (b[l.span].to_string(), l.message, l.breaks)).collect::<Vec<_>>();
        let power = "`10^28` raises the 2 alone, as LaTeX sets it: for the power 28, write `10^{28}`".to_string();
        assert_eq!(found("up to $7.92 * 10^28$."), [("^28".to_string(), power.clone(), false)]);
        assert_eq!(found("\\(10^28\\)"), [("^28".to_string(), power.clone(), false)]);
        assert_eq!(found("\\begin{equation} 10^28 \\end{equation}"), [("^28".to_string(), power, false)]);
        let index = "`\\alpha_12` lowers the 1 alone, as LaTeX sets it: for the index 12, write `\\alpha_{12}`";
        assert_eq!(found("$$\\alpha_12$$"), [("_12".to_string(), index.to_string(), false)]);
        assert_eq!(found("($> 2^53-1$)")[0].1, "`2^53` raises the 5 alone, as LaTeX sets it: for the power 53, write `2^{53}`");
        assert!(lint("$10^{28}$, $10^2$, $x_1 y$, $10^2 8$, x\\_12").is_empty());
    }

    // IMP-TEST.FRAME-01: satisfy TC-EDIT.NARRATIVE-01 partial: the refusals of step 3, on texts alone
    #[test]
    fn a_passage_holds_no_line_that_frames_its_section() {
        let breaks = |text: &str| {
            let found = lint_in(text, Within::Section).into_iter().filter(|l| l.breaks);
            found.map(|l| (text[l.span].to_string(), l.message)).collect::<Vec<_>>()
        };
        for (text, at) in [
            ("One.\n\\section{Two}", "\\section"),
            ("\\subsubsection*{Two}", "\\subsubsection"),
            ("\\input{x}", "\\input"),
            ("\\appendix", "\\appendix"),
            ("\\begin{requirement}{ABC-A-01}{A}", "\\begin{requirement}"),
            ("\\end{document}", "\\end{document}"),
            ("\\trace{ABC-A-01}", "\\trace"),
            ("\\reqcover{verify}{ABC}", "\\reqcover"),
            ("An {open brace", "{"),
            ("\\begin{itemize}\\item One", "\\begin{itemize}"),
            ("\\begin{lstlisting}\nfn {", "\\begin{lstlisting}"),
            ("\\verb|x", "\\verb"),
            ("a_b", "_"),
        ] {
            let found = breaks(text);
            assert!(found.len() == 1 && found[0].0 == at, "{text}: {found:?}");
        }
        let fine = "Words. % a comment\n\\begin{lstlisting}\n// a_b & {\n\\end{lstlisting}\n\\verb|{_| \\verb*+}+ and \
                    \\begin{verbatim}\n\\section{x}\n\\end{verbatim}\\clearpage \\label{fig:a_b}";
        assert_eq!(lint_in(fine, Within::Section), vec![]);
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

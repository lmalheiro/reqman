//! Rendering: the Markdown that agents read (FDS-AGENT.CONTEXT-02,
//! ADR-AGENT.CONTEXT-02), and Markdown to HTML for documents.

// IMP-CORE.CONTEXT-01: satisfy FDS-AGENT.CONTEXT-02 steps 2 to 5: expectations, the walk up, down or both, the rendering of each artifact, and pages within a size with a cursor
// IMP-CORE.VIEWDATA-01: trace FRE-AGENT.VIEWDATA-01 the neighbourhood of an artifact as structured text, for agents
// IMP-CORE.EXTERNALVIEW-01: satisfy FDS-INTEROP.EXTERNALS-01 partial: step 4, the rows in what the commands and the agents' server show of an artifact
// IMP-CORE.FORMULA-01: satisfy FDS-VIEW.FORMULA-01 partial: steps 4 and 5, each formula in its place in the HTML and as a line in the plain text; math.rs sets it

use crate::check::obligation_met;
use crate::cite::{CiteKind, Citation};
use crate::format::{self, FileKind};
use crate::ident::{Ident, Key};
use crate::marks::Mark;
use crate::math;
use crate::model::{Artifact, ObTarget, RelKind};
use crate::state::State;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Replaces each link to an artifact by its identifier, and each link to a
/// section by its words, in a text written in the file at `from`.
pub fn plain_links(md: &str, from: &str) -> String {
    let links = format::find_links(md);
    let mut out = md.to_string();
    for l in links.iter().rev() {
        let Some(path) = format::resolve_link(from, &l.target) else {
            continue;
        };
        match format::classify(&path) {
            FileKind::Artifact(_) | FileKind::Section(_) => {
                out.replace_range(l.start..l.end, &l.text);
            }
            _ => {}
        }
    }
    out
}

/// Which related artifacts a request asks for (FRE-AGENT.DIRECTION-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Towards what the artifact derives from, refines, satisfies, verifies.
    Up,
    /// Towards the artifacts that depend on it.
    Down,
    Both,
}

impl Direction {
    pub fn parse(text: &str) -> Option<Direction> {
        match text {
            "up" => Some(Direction::Up),
            "down" => Some(Direction::Down),
            "both" => Some(Direction::Both),
            _ => None,
        }
    }
}

/// An agent's request for an artifact and its neighbourhood.
#[derive(Clone, Debug)]
pub struct ContextRequest {
    /// An identifier, or a key without its version.
    pub id: String,
    pub depth: u32,
    pub direction: Direction,
    /// The most bytes a page may hold.
    pub max_bytes: Option<usize>,
    /// The position of the first artifact of the page.
    pub start: usize,
}

/// A page of an agent's context.
#[derive(Clone, Debug, Serialize)]
pub struct ContextPage {
    pub markdown: String,
    /// Where the next page starts, if there is one.
    pub next: Option<usize>,
    /// The size of the next artifact, when the page could not hold it whole.
    pub next_size: Option<usize>,
}

/// The key of an identifier or a key that a user gives: an artifact's
/// current one, also for a key that it had before a rename.
fn find_key(state: &State, id: &str) -> Option<Key> {
    let key = match Ident::parse(id) {
        Ok(ident) => ident.key,
        Err(_) => Key::parse(id).ok().filter(|k| state.holder(k).is_some())?,
    };
    Some(state.current(&key))
}

fn walk(state: &State, start: &Key, depth: u32, direction: Direction) -> Vec<(u32, Key)> {
    let mut seen: BTreeSet<Key> = BTreeSet::from([start.clone()]);
    let mut out = vec![(0, start.clone())];
    let mut frontier = vec![start.clone()];
    for d in 1..=depth {
        let mut next: BTreeSet<Key> = BTreeSet::new();
        for k in &frontier {
            if matches!(direction, Direction::Up | Direction::Both) {
                for (t, _) in state.dependencies(k) {
                    if state.get(&t).is_some() && !seen.contains(&t) {
                        next.insert(t);
                    }
                }
            }
            if matches!(direction, Direction::Down | Direction::Both) {
                for (s, _) in state.dependents(k) {
                    if !seen.contains(&s) {
                        next.insert(s);
                    }
                }
            }
        }
        for k in &next {
            seen.insert(k.clone());
            out.push((d, k.clone()));
        }
        frontier = next.into_iter().collect();
    }
    out
}

fn markers_by_key(citations: &[Citation]) -> HashMap<Key, Vec<&Citation>> {
    let mut m: HashMap<Key, Vec<&Citation>> = HashMap::new();
    for c in citations {
        if c.marker.is_some() {
            m.entry(c.cited.key.clone()).or_default().push(c);
        }
    }
    m
}

fn titled(state: &State, id: &Ident) -> String {
    match state.get(&id.key) {
        Some(a) => format!("{id} ({})", a.title),
        None => id.to_string(),
    }
}

/// An artifact as an agent reads it: a header, the body as written with each
/// link to an artifact replaced by its identifier, its relationships and
/// obligations as lists, its marks and its citations in code.
pub fn artifact_markdown(
    state: &State,
    a: &Artifact,
    citations: &[Citation],
    marks: &[Mark],
) -> String {
    let path = format::artifact_path(a.key());
    let ty = state.project.type_of(&a.id.key.prefix);
    let mut out = format!("## {} — {}\n", a.id, a.title);
    out.push_str(&format!(
        "*{}, {}* — status: {}\n\n",
        ty.map(|t| t.prefix.as_str()).unwrap_or("undeclared type"),
        state.stereotype_of(a),
        a.status
    ));
    let body = plain_links(&a.body, &path);
    if !body.trim().is_empty() {
        out.push_str(body.trim_end());
        out.push_str("\n\n");
    }
    let mut groups: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for r in &a.relationships {
        groups
            .entry(r.kind.outgoing_label())
            .or_default()
            .push(titled(state, &r.target));
    }
    for inc in state.incoming(a.key()) {
        let label = if inc.kind == RelKind::ConflictsWith {
            inc.kind.outgoing_label()
        } else {
            inc.kind.incoming_label()
        };
        groups.entry(label).or_default().push(titled(state, &inc.source));
    }
    for c in citations.iter().filter(|c| c.cited.key == *a.key()) {
        let what = match (&c.kind, &c.marker) {
            (CiteKind::Marker, Some(m)) => format!("{} {} at {}:{}", m.id, m.rel.incoming_label().replace(" by", ""), c.file, c.line),
            (CiteKind::TestName, _) => format!("test at {}:{}", c.file, c.line),
            _ => format!("{}:{}", c.file, c.line),
        };
        let label = match c.kind {
            CiteKind::Marker => "implemented in code",
            CiteKind::TestName => "verified by tests",
            CiteKind::Mention => "mentioned in code",
        };
        groups.entry(label).or_default().push(what);
    }
    // The rows of the file of external links (FRE-VIEW.EXTERNAL-01): only the
    // address of a web page or a mail address becomes a link.
    for (row, into) in state.externals_of(a.key()) {
        let kind = match RelKind::parse(row.kind.trim()) {
            Some(k) if into => k.incoming_label().to_string(),
            Some(k) => k.outgoing_label().to_string(),
            None => row.kind.trim().to_string(),
        };
        let address = row.address.trim();
        let web = ["https://", "http://", "mailto:"].iter().any(|w| address.to_ascii_lowercase().starts_with(w));
        let other =
            if web { format!("[{}]({address})", row.other_end(into)) } else { row.other_end(into).to_string() };
        groups.entry("outside the repository").or_default().push(format!("{kind} {other}"));
    }
    for (label, items) in groups {
        let mut label = label.to_string();
        if let Some(first) = label.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        out.push_str(&format!("**{label}:** {}\n", items.join(", ")));
    }
    if !a.obligations.is_empty() {
        let markers = markers_by_key(citations);
        let items: Vec<String> = a
            .obligations
            .iter()
            .map(|o| {
                let met = obligation_met(state, &markers, a, o);
                let mark = if met { "[x]" } else { "[ ]" };
                match (&o.target, &o.note) {
                    (ObTarget::Artifact(id), Some(note)) => {
                        format!("{mark} {} by {id} — {note}", o.kind)
                    }
                    _ => format!("{mark} {} by {}", o.kind, o.target),
                }
            })
            .collect();
        out.push_str(&format!("**Required coverage:** {}\n", items.join("; ")));
    }
    if let Some(reason) = &a.terminal {
        out.push_str(&format!("**Terminal:** {reason}\n"));
    }
    let suspect: Vec<String> = marks
        .iter()
        .filter(|m| m.dependent == *a.key())
        .map(Mark::alteration_label)
        .collect();
    if !suspect.is_empty() {
        out.push_str(&format!("**Suspect since:** {}\n", suspect.join("; ")));
    }
    out.push('\n');
    out
}

/// An agent's context: the requested artifact, the obligations of other
/// artifacts that name it, and its neighbourhood, a page at a time
/// (FDS-AGENT.CONTEXT-02).
pub fn context(
    state: &State,
    citations: &[Citation],
    marks: &[Mark],
    req: &ContextRequest,
) -> Result<ContextPage, String> {
    let key = find_key(state, &req.id).ok_or_else(|| format!("{} is no identifier", req.id))?;
    let mut parts: Vec<String> = Vec::new();
    let mut head = String::new();
    let wanted = &key;
    let expected: Vec<String> = state
        .artifacts
        .values()
        .flat_map(|a| {
            a.obligations.iter().filter_map(move |o| match &o.target {
                ObTarget::Artifact(id) if id.key == *wanted => Some(match &o.note {
                    Some(n) => format!("- {} expects `{} {}`: {n}", a.id, o.kind, id),
                    None => format!("- {} expects `{} {}`", a.id, o.kind, id),
                }),
                _ => None,
            })
        })
        .collect();
    match state.get(&key) {
        Some(a) => {
            if let Ok(asked) = Ident::parse(&req.id) {
                if asked.key != a.id.key {
                    head.push_str(&format!("> {asked} was renamed: the specification holds {}.\n\n", a.id));
                } else if asked.version != a.id.version {
                    head.push_str(&format!(
                        "> {} is not the current version: the specification holds {}.\n\n",
                        asked, a.id
                    ));
                }
            }
        }
        None => head.push_str(&format!(
            "> The specification does not hold {} yet.\n\n",
            req.id
        )),
    }
    if !expected.is_empty() {
        head.push_str(&format!("### Expected of {}\n{}\n\n", key, expected.join("\n")));
    }
    if !head.is_empty() {
        parts.push(head);
    }
    if state.get(&key).is_some() {
        for (_, k) in walk(state, &key, req.depth, req.direction) {
            if let Some(a) = state.get(&k) {
                parts.push(artifact_markdown(state, a, citations, marks));
            }
        }
    }
    let mut markdown = String::new();
    let mut i = req.start;
    while i < parts.len() {
        if let Some(max) = req.max_bytes {
            if markdown.len() + parts[i].len() > max {
                let next_size = if markdown.is_empty() { Some(parts[i].len()) } else { None };
                return Ok(ContextPage {
                    markdown,
                    next: Some(i),
                    next_size,
                });
            }
        }
        markdown.push_str(&parts[i]);
        i += 1;
    }
    Ok(ContextPage {
        markdown,
        next: None,
        next_size: None,
    })
}

/// Text as it stands in HTML, in an element or in a quoted attribute.
pub fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

// IMP-CORE.ELSEWHERE-01: satisfy FDS-INTEROP.ELSEWHERE-01 partial: step 6, in the editor and in a published document
/// Whether a text may lead to an address: to a page, to a mail address, or to
/// a place near its own. Others, such as `javascript:`, do something to whoever
/// follows them. One that starts with two slashes leads to another machine:
/// in a document on the disk, a browser takes it for a file there.
pub fn leads(address: &str) -> bool {
    // A browser reads an address without its control characters, and takes a
    // backslash for a slash.
    let plain = |c: char| if c == '\\' { '/' } else { c };
    let address: String = address.chars().filter(|c| !c.is_ascii_control()).map(plain).collect();
    let address = address.trim_start();
    if address.starts_with("//") {
        return false;
    }
    let Some((scheme, _)) = address.split_once(':') else {
        return true;
    };
    let is_scheme = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c));
    !is_scheme || ["http", "https", "mailto"].iter().any(|s| scheme.eq_ignore_ascii_case(s))
}

/// What the Markdown of a body may hold besides CommonMark: tables, `~~`
/// for words struck out, and `$` and `$$` around formulas.
fn options() -> pulldown_cmark::Options {
    use pulldown_cmark::Options;
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_MATH
}

/// The HTML that a text may hold: the superscripts and subscripts of
/// `\textsuperscript` and `\textsubscript`, as bare tags. A browser closes
/// one that is left open at the end of its paragraph.
const SCRIPTS: [&str; 4] = ["<sup>", "</sup>", "<sub>", "</sub>"];

/// Markdown written in the file at `from`, as HTML. A link to an artifact's
/// file becomes a link to `#KEY`, with the artifact's title as its tip, and
/// one to a section's file a link to `#section-NAME`. A link that no text may
/// hold keeps its words alone. A formula is set as MathML, or else shown as it
/// is written (FDS-VIEW.FORMULA-01). What looks like HTML is shown as it is
/// written: whoever writes a text adds nothing to the page around it.
pub fn markdown_to_html(md: &str, from: &str, state: &State) -> String {
    use pulldown_cmark::{CowStr, Event, Parser, Tag};
    let parser = Parser::new_ext(md, options()).map(|event| match event {
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => match format::resolve_link(from, &dest_url).map(|p| format::classify(&p)) {
            // The end of the link closes the element that this opens.
            Some(FileKind::Artifact(key)) => Event::InlineHtml(CowStr::from(match state.get(&key) {
                Some(a) => format!("<a class=\"artifact\" href=\"#{key}\" title=\"{}\">", escape_html(&a.title)),
                None => format!("<a class=\"artifact missing\" href=\"#{key}\" title=\"No such artifact\">"),
            })),
            Some(FileKind::Section(name)) => Event::Start(Tag::Link {
                link_type,
                dest_url: CowStr::from(format!("#section-{name}")),
                title,
                id,
            }),
            _ if !leads(&dest_url) => {
                Event::InlineHtml(CowStr::from(format!("<a title=\"Not followed: {}\">", escape_html(&dest_url))))
            }
            _ => Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }),
        },
        // A browser loads a picture unasked. The words of this one show in its
        // place.
        Event::Start(Tag::Image { dest_url, .. }) if !leads(&dest_url) => Event::Text(CowStr::Borrowed("")),
        Event::InlineHtml(tag) if SCRIPTS.contains(&tag.as_ref()) => Event::InlineHtml(tag),
        Event::Html(text) | Event::InlineHtml(text) => Event::Text(text),
        Event::InlineMath(source) => Event::InlineHtml(CowStr::from(math::html(&source, false))),
        Event::DisplayMath(source) => Event::InlineHtml(CowStr::from(math::html(&source, true))),
        other => other,
    });
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, parser);
    html
}

/// Markdown as plain text: a line for each paragraph, item and heading, and
/// a blank line between blocks. A formula reads as a line of text, such as
/// `1.7 × 10^38`.
pub fn markdown_to_text(md: &str) -> String {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};
    let mut out = String::with_capacity(md.len());
    let end_line = |out: &mut String, blank: bool| {
        while out.ends_with(' ') {
            out.pop();
        }
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        if blank && !out.is_empty() && !out.ends_with("\n\n") {
            out.push('\n');
        }
    };
    let mut lists: Vec<Option<u64>> = Vec::new();
    // Where the script that is open starts, after its `^` or `_`.
    let mut script: Option<usize> = None;
    for event in Parser::new_ext(md, options()) {
        match event {
            Event::Text(t) | Event::Code(t) => out.push_str(&t),
            Event::InlineMath(source) | Event::DisplayMath(source) => out.push_str(&math::text(&source)),
            Event::InlineHtml(tag) if [SCRIPTS[0], SCRIPTS[2]].contains(&tag.as_ref()) => {
                out.push(if tag.as_ref() == SCRIPTS[0] { '^' } else { '_' });
                script = Some(out.len());
            }
            Event::InlineHtml(tag) if [SCRIPTS[1], SCRIPTS[3]].contains(&tag.as_ref()) => {
                if let Some(start) = script.take() {
                    let before = out[..start - 1].chars().last();
                    if !math::marks_script(before, &out[start..], tag.as_ref() == SCRIPTS[1]) {
                        out.remove(start - 1);
                    }
                }
            }
            Event::SoftBreak => out.push(' '),
            Event::HardBreak => out.push('\n'),
            Event::Start(Tag::List(first)) => {
                end_line(&mut out, false);
                lists.push(first);
            }
            Event::End(TagEnd::List(_)) => {
                lists.pop();
                end_line(&mut out, lists.is_empty());
            }
            Event::Start(Tag::Item) => {
                end_line(&mut out, false);
                out.push_str(&"  ".repeat(lists.len().saturating_sub(1)));
                match lists.last_mut() {
                    Some(Some(n)) => {
                        out.push_str(&format!("{n}. "));
                        *n += 1;
                    }
                    _ => out.push_str("• "),
                }
            }
            Event::End(TagEnd::Item) => end_line(&mut out, false),
            Event::End(TagEnd::TableCell) => out.push(' '),
            Event::End(TagEnd::TableHead | TagEnd::TableRow) => end_line(&mut out, false),
            Event::End(TagEnd::Paragraph) => end_line(&mut out, lists.is_empty()),
            Event::End(TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::Table) => end_line(&mut out, true),
            _ => {}
        }
    }
    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn html(md: &str) -> String {
        let project = format::parse_project("").unwrap();
        let state = State::new(project, Default::default(), Default::default(), Vec::new());
        markdown_to_html(md, "a/b.md", &state)
    }

    #[test]
    fn a_letter_of_several_bytes_may_stand_anywhere() {
        let text = "# A [b](c.md) `d` ``e`` <https://example.org> <sup>2</sup> $x_1^{2}$ $$\\frac{a}{b}$$\n\n\
                    | a | b \\| c |\n| --- | --- |\n| $y$ | *d* **e** |\n\n- one\n- two\n\n```latex\nf\n```\n\n[^1] \\$ ![i](j)";
        for (at, _) in text.char_indices().chain([(text.len(), ' ')]) {
            for letter in ["ã", "日", "e\u{301}", "😀"] {
                let text = format!("{}{letter}{}", &text[..at], &text[at..]);
                let _ = (html(&text), markdown_to_text(&text), plain_links(&text, "a/b.md"));
                let _ = (format::find_links(&text), format::find_references(&text, "a/b.md"), format::yaml_scalar(&text));
            }
        }
    }

    #[test]
    fn a_link_leads_to_a_page_or_nowhere() {
        for good in [
            "https://example.org/a?b=c#d",
            "HTTP://example.org",
            "mailto:someone@example.org",
            "file.pdf",
            "notes/a:b.txt",
            "#place",
        ] {
            let html = html(&format!("[here](<{good}>)"));
            assert!(html.contains("href="), "{good}: {html}");
        }
        for bad in [
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            "  javascript:alert(1)",
            "java\tscript:alert(1)",
            "\u{1}javascript:alert(1)",
            "data:text/html,hello",
            "vbscript:x",
            "file:///etc/passwd",
            "//example.org/a",
            " \t//example.org/a",
            "/\t/example.org/a",
            "/\\example.org/a",
            "\\\\\\\\example.org\\\\a",
        ] {
            let html = html(&format!("[here](<{bad}>)"));
            assert!(!html.contains("href"), "{bad}: {html}");
            assert!(html.contains("<a title=\"Not followed: ") && html.contains(">here</a>"), "{bad}: {html}");
        }
        assert_eq!(html("<javascript:alert(1)>").matches("href").count(), 0);
    }

    // IMP-TEST.ELSEWHERE-02: satisfy TC-INTEROP.ELSEWHERE-01 partial: step 5, on the HTML that the editor and the published document share
    #[test]
    fn a_picture_comes_from_the_web_or_from_beside() {
        assert_eq!(html("![Its *words*](<a/b.png>)"), "<p><img src=\"a/b.png\" alt=\"Its words\" /></p>\n");
        assert!(html("![x](https://example.org/x.png)").contains("<img src=\"https://example.org/x.png\""));
        for far in [
            "//host.invalid/share/x.png",
            "\\\\\\\\host.invalid\\\\share",
            "/\\host.invalid/x",
            "file://host.invalid/share/x.png",
        ] {
            assert_eq!(html(&format!("![Its *words*](<{far}>), and more")), "<p>Its <em>words</em>, and more</p>\n", "{far}");
        }
    }

    #[test]
    fn a_text_adds_no_html_to_its_page() {
        for tag in ["<script>alert(1)</script>", "<img src=x onerror=alert(1)>", "<meta http-equiv=refresh content=0>"] {
            for md in [tag.to_string(), format!("Text {tag} text."), format!("- {tag}"), format!("|a|\n|-|\n|{tag}|")] {
                let html = html(&md);
                assert!(!html.contains(&tag[..5]) && html.contains(&escape_html(&tag[..5])), "{md}: {html}");
            }
        }
    }

    #[test]
    fn formulas_are_set_or_shown_as_written() {
        let set = html("Up to $1.7 \\times 10^{38}$, and:\n\n$$\nx &= 1 \\\\\n  y &= 2\n$$\n");
        assert!(set.contains("<p>Up to <math><mrow><mn>1.7</mn><mo>×</mo><msup><mn>10</mn><mn>38</mn></msup></mrow></math>, and:</p>"), "{set}");
        assert!(set.contains("<span class=\"formula\"><math display=\"block\"><mtable"), "{set}");
        let unknown = html("See $\\foo{x} < y$.");
        assert!(unknown.contains("<code class=\"formula unknown\" title=\"Shown as written: reqman does not know `\\foo`.\">$\\foo{x} &lt; y$</code>"), "{unknown}");
        assert_eq!(html("H<sub>2</sub>O and 10<sup>38</sup>, ~~gone~~"), "<p>H<sub>2</sub>O and 10<sup>38</sup>, <del>gone</del></p>\n");
        let hostile = html("<sup onclick=\"x\">a</sup> <SUP>b</SUP> <sup >c</sup>");
        assert!(!hostile.contains("<sup ") && !hostile.contains("<SUP>") && hostile.contains("&lt;sup onclick="), "{hostile}");
        assert_eq!(
            markdown_to_text("Up to $1.7 \\times 10^{38}$: H<sub>2</sub>O, 10<sup>38</sup>, the 1<sup>st</sup> Cache<sup>®</sup>."),
            "Up to 1.7 × 10^38: H_2O, 10^38, the 1st Cache®."
        );
        assert_eq!(markdown_to_text("$$\n\\frac{a}{b}\n$$"), "a/b");
    }

    #[test]
    fn markdown_reads_as_plain_text() {
        let md = "A **bold** `code` word, see [ABC-X-01](../ABC/X.md).\n\nNext\nline:\n\n1. one\n2. two\n   - *in*\n\nEnd \\< here.";
        assert_eq!(
            markdown_to_text(md),
            "A bold code word, see ABC-X-01.\n\nNext line:\n\n1. one\n2. two\n  • in\n\nEnd < here."
        );
        assert_eq!(markdown_to_text(""), "");
    }
}

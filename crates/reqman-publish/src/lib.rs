//! A specification published as one HTML document (ADR-VIEW.PUBLISH-03,
//! SDS-VIEW.DOCUMENT-03, FDS-VIEW.PUBLISH-03). A headless Chromium prints it
//! as the PDF, as the first version of that decision had it, until LaTeX sets
//! the PDF from the sources.

// IMP-PUBLISH.DOCUMENT-01: satisfy SDS-VIEW.DOCUMENT-03 partial: the HTML: the title page naming the state, the contents, the sections and artifacts in order, each artifact with its relationships, its obligations marked met or not and an SVG diagram, the links to anchors, and the style sheet; formulas as MathML, and diagrams as their LaTeX
// IMP-PUBLISH.FLOW-01: satisfy FDS-VIEW.PUBLISH-03 partial: step 4 without LaTeX's pictures, from the copy in Markdown; the PDF that LaTeX sets, steps 2 and 3, and the job are left for later

use reqman_core::check::{obligation_met, Report};
use reqman_core::cite::Citation;
use reqman_core::format::{self, FileKind};
use reqman_core::ident::Key;
use reqman_core::model::{Artifact, ObTarget, Placement, RelKind};
use reqman_core::render::{leads, markdown_to_html};
use reqman_core::rules::ReportSection;
use reqman_core::State;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn anchor(state: &State, key: &Key) -> String {
    state.get(key).map(|a| a.id.key.to_string()).unwrap_or_else(|| key.to_string())
}

fn link(state: &State, key: &Key) -> String {
    match state.get(key) {
        Some(a) => format!("<a href=\"#{}\">{}</a>", esc(&a.id.key.to_string()), esc(&a.id.to_string())),
        None => esc(&key.to_string()),
    }
}

/// A card of the relationship diagram.
fn card(svg: &mut String, x: f32, y: f32, w: f32, id: &str, title: &str, focus: bool) {
    let fill = if focus { "#e8eef7" } else { "#ffffff" };
    let max = 30;
    let shown: String = if title.chars().count() > max {
        format!("{}…", title.chars().take(max - 1).collect::<String>())
    } else {
        title.to_string()
    };
    let _ = write!(
        svg,
        "<g><rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"44\" rx=\"4\" fill=\"{fill}\" stroke=\"#5d6d7e\"/>\
<text x=\"{}\" y=\"{}\" font-size=\"11\" font-weight=\"bold\" text-anchor=\"middle\">{}</text>\
<text x=\"{}\" y=\"{}\" font-size=\"10\" text-anchor=\"middle\">{}</text></g>",
        x + w / 2.0,
        y + 17.0,
        esc(id),
        x + w / 2.0,
        y + 33.0,
        esc(&shown)
    );
}

/// The diagram of an artifact's relationships, as SVG: what it depends on
/// above it, what depends on it below (FRE-VIEW.DOCDIAGRAM-01).
pub fn diagram(state: &State, a: &Artifact) -> String {
    const W: f32 = 190.0;
    const GAP: f32 = 14.0;
    const MAX: usize = 5;
    let up: Vec<(String, String, String)> = state
        .dependencies(a.key())
        .into_iter()
        .map(|(k, kind)| {
            let t = state.get(&k);
            (
                t.map(|t| t.id.to_string()).unwrap_or_else(|| k.to_string()),
                t.map(|t| t.title.clone()).unwrap_or_default(),
                kind.outgoing_label().to_string(),
            )
        })
        .collect();
    let down: Vec<(String, String, String)> = state
        .dependents(a.key())
        .into_iter()
        .filter(|(_, kind)| *kind != RelKind::ConflictsWith)
        .map(|(k, kind)| {
            let s = state.get(&k);
            (
                s.map(|s| s.id.to_string()).unwrap_or_else(|| k.to_string()),
                s.map(|s| s.title.clone()).unwrap_or_default(),
                kind.incoming_label().to_string(),
            )
        })
        .collect();
    if up.is_empty() && down.is_empty() {
        return String::new();
    }
    let row = |items: &[(String, String, String)]| -> Vec<(String, String, String)> {
        let mut v: Vec<_> = items.iter().take(MAX).cloned().collect();
        if items.len() > MAX {
            v.push((format!("+{} more", items.len() - MAX), String::new(), String::new()));
        }
        v
    };
    let (up, down) = (row(&up), row(&down));
    let cols = up.len().max(down.len()).max(1);
    let width = cols as f32 * (W + GAP) + GAP;
    let mut y = 10.0;
    let mut svg = String::new();
    let center_x = width / 2.0 - W / 2.0;
    let place = |n: usize| -> Vec<f32> {
        let total = n as f32 * (W + GAP) - GAP;
        let start = (width - total) / 2.0;
        (0..n).map(|i| start + i as f32 * (W + GAP)).collect()
    };
    let up_y = y;
    if !up.is_empty() {
        y += 44.0 + 46.0;
    }
    let center_y = y;
    let down_y = center_y + 44.0 + 46.0;
    for (x, (id, title, label)) in place(up.len()).into_iter().zip(&up) {
        card(&mut svg, x, up_y, W, id, title, false);
        let (x1, y1, x2, y2) = (width / 2.0, center_y, x + W / 2.0, up_y + 44.0);
        let _ = write!(
            svg,
            "<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"#5d6d7e\" marker-end=\"url(#arrow)\"/>\
<text x=\"{}\" y=\"{}\" font-size=\"9\" fill=\"#5d6d7e\" text-anchor=\"middle\">{}</text>",
            (x1 + x2) / 2.0,
            (y1 + y2) / 2.0 - 2.0,
            esc(label)
        );
    }
    card(&mut svg, center_x, center_y, W, &a.id.to_string(), &a.title, true);
    for (x, (id, title, label)) in place(down.len()).into_iter().zip(&down) {
        card(&mut svg, x, down_y, W, id, title, false);
        let (x1, y1, x2, y2) = (x + W / 2.0, down_y, width / 2.0, center_y + 44.0);
        let _ = write!(
            svg,
            "<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"#5d6d7e\" marker-end=\"url(#arrow)\"/>\
<text x=\"{}\" y=\"{}\" font-size=\"9\" fill=\"#5d6d7e\" text-anchor=\"middle\">{}</text>",
            (x1 + x2) / 2.0,
            (y1 + y2) / 2.0 - 2.0,
            esc(label)
        );
    }
    let height = if down.is_empty() { center_y + 54.0 } else { down_y + 54.0 };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"diagram\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" font-family=\"sans-serif\">\
<defs><marker id=\"arrow\" viewBox=\"0 0 10 10\" refX=\"10\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto-start-reverse\"><path d=\"M 0 0 L 10 5 L 0 10 z\" fill=\"#5d6d7e\"/></marker></defs>{svg}</svg>"
    )
}

fn artifact_html(state: &State, a: &Artifact, markers: &HashMap<Key, Vec<&Citation>>, citations: &[Citation]) -> String {
    let path = format::artifact_path(a.key());
    let ty = state.project.type_of(&a.id.key.prefix).map(|t| t.prefix.clone()).unwrap_or_default();
    let mut h = format!(
        "<article class=\"artifact status-{}\" id=\"{}\">\n<header><span class=\"id\">{}</span> <span class=\"title\">{}</span>\
<span class=\"meta\">{} · «{}» · {}</span></header>\n<div class=\"body\">{}</div>\n",
        a.status,
        esc(&a.id.key.to_string()),
        esc(&a.id.to_string()),
        esc(&a.title),
        esc(&ty),
        esc(&state.stereotype_of(a)),
        a.status,
        markdown_to_html(&a.body, &path, state)
    );
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for r in &a.relationships {
        groups
            .entry(r.kind.outgoing_label().to_string())
            .or_default()
            .push(link(state, &r.target.key));
    }
    for inc in state.incoming(a.key()) {
        let label = if inc.kind == RelKind::ConflictsWith { inc.kind.outgoing_label() } else { inc.kind.incoming_label() };
        groups.entry(label.to_string()).or_default().push(link(state, &inc.source.key));
    }
    for c in citations.iter().filter(|c| c.cited.key == *a.key() && c.marker.is_some()) {
        let m = c.marker.as_ref().expect("a marker");
        let target = match &state.project.source.link {
            Some(t) => t.replace("{path}", &c.file).replace("{line}", &c.line.to_string()).replace("{revision}", "main"),
            None => format!("{}#L{}", c.file, c.line),
        };
        let href = if leads(&target) { format!(" href=\"{}\"", esc(&target)) } else { String::new() };
        groups
            .entry(format!("{} in code", m.rel.incoming_label()))
            .or_default()
            .push(format!("<a{href}>{} ({}:{})</a>", esc(&m.id.to_string()), esc(&c.file), c.line));
    }
    if !groups.is_empty() {
        h.push_str("<dl class=\"relationships\">\n");
        for (label, items) in groups {
            let _ = writeln!(h, "<dt>{}</dt><dd>{}</dd>", esc(&label), items.join(", "));
        }
        h.push_str("</dl>\n");
    }
    if !a.obligations.is_empty() {
        h.push_str("<ul class=\"coverage\">\n");
        for o in &a.obligations {
            let met = obligation_met(state, markers, a, o);
            let target = match &o.target {
                ObTarget::Type(p) => esc(p),
                ObTarget::Artifact(id) => link(state, &id.key),
            };
            let note = o.note.as_deref().map(|n| format!(" — {}", esc(n))).unwrap_or_default();
            let _ = writeln!(
                h,
                "<li class=\"{}\">{} {} {target}{note}</li>",
                if met { "met" } else { "unmet" },
                if met { "☑" } else { "☐" },
                esc(&o.kind)
            );
        }
        h.push_str("</ul>\n");
    }
    if let Some(reason) = &a.terminal {
        let _ = writeln!(h, "<p class=\"terminal\">Terminal: {}</p>", esc(reason));
    }
    let svg = diagram(state, a);
    if !svg.is_empty() {
        let _ = writeln!(h, "<figure class=\"diagram\">{svg}</figure>");
    }
    h.push_str("</article>\n");
    h
}

const STYLE: &str = r#"
body { font-family: "Source Serif Pro", Georgia, serif; max-width: 52rem; margin: 2rem auto; padding: 0 1rem; line-height: 1.45; color: #1b1b1b; }
h1, h2, h3, h4, h5 { font-family: "Source Sans Pro", Helvetica, Arial, sans-serif; }
.title-page { text-align: center; margin: 4rem 0; }
.title-page .state { color: #555; }
nav.toc ul { list-style: none; padding-left: 1.2rem; }
article.artifact { border: 1px solid #c9d1d9; border-left: 6px solid #9aa5b1; border-radius: 4px; padding: 0.6rem 0.9rem; margin: 1.2rem 0; break-inside: avoid; }
article.status-draft { border-left-color: #b0b0b0; } article.status-proposed { border-left-color: #e0b84d; }
article.status-accepted { border-left-color: #4caf50; } article.status-implemented { border-left-color: #2e7d32; }
article.status-deprecated { border-left-color: #e57373; opacity: 0.75; }
article header .id { font-family: monospace; font-weight: bold; }
article header .title { font-weight: bold; margin-left: 0.4rem; }
article header .meta { display: block; color: #666; font-size: 0.85rem; }
dl.relationships { display: grid; grid-template-columns: max-content 1fr; gap: 0.1rem 0.8rem; font-size: 0.9rem; }
dl.relationships dt { font-weight: bold; color: #444; }
ul.coverage { list-style: none; padding-left: 0; font-size: 0.9rem; }
ul.coverage .unmet { color: #b23b3b; }
figure.diagram { overflow-x: auto; margin: 0.5rem 0; }
table { border-collapse: collapse; } td, th { border: 1px solid #c9d1d9; padding: 0.2rem 0.5rem; vertical-align: top; }
pre { background: #f6f8fa; padding: 0.6rem; overflow-x: auto; }
math { font-family: "Latin Modern Math", "STIX Two Math", "Cambria Math", "DejaVu Math TeX Gyre", math; font-size: 1.1em; }
span.formula { display: block; overflow-x: auto; overflow-y: hidden; }
code.formula.unknown { text-decoration: underline dotted; }
code.formula.display { display: block; width: fit-content; max-width: 100%; margin-inline: auto; white-space: pre-wrap; }
.report td.words { font-family: monospace; }
@media print {
  body { max-width: none; margin: 0; }
  section.chapter { break-before: page; }
  a { color: inherit; text-decoration: none; }
}
@page { size: A4; margin: 2cm 1.8cm; @top-center { content: "__NAME__"; font-size: 9pt; color: #666; } @bottom-center { content: counter(page); font-size: 9pt; } }
"#;

/// The published document of a state: its title page, its contents, its
/// sections with their artifacts, and the reports of the checks.
pub fn document(state: &State, report: &Report, citations: &[Citation], state_label: &str, date: &str) -> String {
    let mut markers: HashMap<Key, Vec<&Citation>> = HashMap::new();
    for c in citations {
        if c.marker.is_some() {
            markers.entry(c.cited.key.clone()).or_default().push(c);
        }
    }
    let name = &state.project.project.name;
    let mut html = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n<style>{}</style>\n</head>\n<body>\n",
        esc(name),
        STYLE.replace("__NAME__", &esc(name).replace('"', "'"))
    );
    let _ = writeln!(
        html,
        "<header class=\"title-page\"><h1>{}</h1><p class=\"state\">{}</p><p class=\"date\">{}</p></header>",
        esc(name),
        esc(state_label),
        esc(date)
    );
    let sections = state.sections_in_order();
    html.push_str("<nav class=\"toc\"><h2>Contents</h2>\n");
    let mut depth = 0;
    for (d, s) in &sections {
        if s.name == "index" {
            continue;
        }
        while depth < *d {
            html.push_str("<ul>");
            depth += 1;
        }
        while depth > *d {
            html.push_str("</ul>");
            depth -= 1;
        }
        let _ = writeln!(html, "<li><a href=\"#section-{}\">{}</a></li>", esc(&s.name), esc(&s.title));
    }
    while depth > 0 {
        html.push_str("</ul>");
        depth -= 1;
    }
    html.push_str("<ul><li><a href=\"#traceability\">Traceability report</a></li></ul></nav>\n");

    for (d, s) in &sections {
        if s.name == "index" {
            continue;
        }
        let level = (*d + 1).min(6);
        let class = if *d == 1 { "chapter" } else { "section" };
        let _ = write!(
            html,
            "<section class=\"{class}\" id=\"section-{}\">\n<h{level}>{}</h{level}>\n",
            esc(&s.name),
            esc(&s.title)
        );
        let path = format::section_path(&s.name);
        let placed: Vec<Placement> = format::placements(s);
        let mut prose = String::new();
        let mut in_fence = false;
        let flush = |prose: &mut String, html: &mut String| {
            if !prose.trim().is_empty() {
                html.push_str(&markdown_to_html(prose, &path, state));
            }
            prose.clear();
        };
        for line in s.body.lines() {
            let t = line.trim();
            if t.starts_with("```") {
                in_fence = !in_fence;
            }
            let single = !in_fence && {
                let links = format::find_links(t);
                links.len() == 1 && links[0].start == 0 && links[0].end == t.len()
            };
            if single {
                let target = &format::find_links(t)[0].target;
                match format::resolve_link(&path, target).map(|p| format::classify(&p)) {
                    Some(FileKind::Artifact(key)) => {
                        flush(&mut prose, &mut html);
                        if let Some(a) = state.get(&key) {
                            html.push_str(&artifact_html(state, a, &markers, citations));
                        }
                        continue;
                    }
                    Some(FileKind::Section(_)) => {
                        flush(&mut prose, &mut html);
                        continue;
                    }
                    _ => {}
                }
            }
            prose.push_str(line);
            prose.push('\n');
        }
        flush(&mut prose, &mut html);
        let _ = placed;
        html.push_str("</section>\n");
    }

    // The reports of the checks (HLR-VIEW.DOCUMENT-01).
    html.push_str("<section class=\"chapter\" id=\"traceability\">\n<h2>Traceability report</h2>\n");
    let table = |html: &mut String, title: &str, rows: Vec<(String, String)>| {
        let _ = writeln!(html, "<h3>{} ({})</h3>", esc(title), rows.len());
        if rows.is_empty() {
            html.push_str("<p>None.</p>\n");
            return;
        }
        html.push_str("<table class=\"report\">\n");
        for (a, b) in rows {
            let _ = writeln!(html, "<tr><td>{a}</td><td class=\"words\">{}</td></tr>", esc(&b));
        }
        html.push_str("</table>\n");
    };
    let place_link = |d: &reqman_core::check::Diagnostic| match &d.place {
        reqman_core::check::Place::Artifact { id, .. } => match reqman_core::Ident::parse(id) {
            Ok(i) => format!("<a href=\"#{}\">{}</a>", esc(&anchor(state, &i.key)), esc(id)),
            Err(_) => esc(id),
        },
        other => esc(&other.display()),
    };
    let rows = |s: ReportSection| -> Vec<(String, String)> {
        report.section(s).map(|d| (place_link(d), d.words.clone())).collect()
    };
    table(&mut html, "Unmet coverage obligations", rows(ReportSection::Unmet));
    let plan: Vec<(String, String)> = report
        .plan
        .iter()
        .map(|p| {
            (
                esc(&p.id),
                p.expected_by
                    .iter()
                    .map(|e| format!("{} by {}{}", e.kind, e.source, e.note.as_deref().map(|n| format!(": {n}")).unwrap_or_default()))
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })
        .collect();
    table(&mut html, "Planned artifacts", plan);
    table(&mut html, "Unaccounted artifacts", rows(ReportSection::Unaccounted));
    table(&mut html, "Orphans", rows(ReportSection::Orphans));
    let structure: Vec<(String, String)> = report
        .section(ReportSection::Breaches)
        .filter(|d| d.rule.starts_with("structure.") || d.rule.starts_with("model."))
        .map(|d| (place_link(d), format!("{}: {}", d.rule, d.message)))
        .collect();
    table(&mut html, "Breaches of the relationship rules", structure);
    html.push_str("</section>\n</body>\n</html>\n");
    html
}

/// Prints an HTML file to PDF with a headless Chromium, if one is installed,
/// which `command` finds and starts by its name.
pub fn print_pdf(html_path: &Path, pdf_path: &Path, command: fn(&str) -> Command) -> Result<String, String> {
    let candidates = ["chromium", "chromium-browser", "google-chrome", "google-chrome-stable"];
    let abs = dunce::canonicalize(html_path).map_err(|e| e.to_string())?;
    for c in candidates {
        let status = command(c)
            .args([
                "--headless",
                "--disable-gpu",
                "--no-pdf-header-footer",
                &format!("--print-to-pdf={}", pdf_path.display()),
                &format!("file://{}", abs.display()),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if let Ok(s) = status {
            if s.success() {
                return Ok(c.to_string());
            }
        }
    }
    Err("no Chromium found: install the chromium package to print the PDF".to_string())
}

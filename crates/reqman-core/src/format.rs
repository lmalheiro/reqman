//! Reading and writing the project file (SDS-INTEROP.PROJECTFILE-02), one YAML
//! file per record (SDS-INTEROP.LAYOUT-03), and one Markdown file with YAML
//! front matter per artifact and per narrative section.
//!
//! A specification's master copy is its LaTeX, which the crate
//! `reqman-import` reads and rewrites in place (ADR-INTEROP.FORMAT-03). The
//! Markdown is the format that the first version of that decision chose. The
//! commands still read it, from the copy that `reqman import` makes.
//!
//! The writer is deterministic: keys in a fixed order, and lines that do not
//! change keep their bytes, so that an artifact reqman does not alter keeps
//! its file (FRE-INTEROP.STABLE-01).

// IMP-CORE.FORMAT-01: satisfy SDS-INTEROP.LAYOUT-03 partial: records/KIND/ID.yaml, read and written; the LaTeX is read and rewritten by the crate reqman-import
// IMP-CORE.PROJECTFILE-01: satisfy SDS-INTEROP.PROJECTFILE-02 partial: the project, type, rules, rules.roles, source and agents tables, each with its defaults
// IMP-CORE.FORMERLY-01: satisfy FDS-EDIT.RENAME-01 partial: step 1, the list formerly of the front matter

use crate::ident::{Ident, Key};
use crate::model::{
    Artifact, ObTarget, Obligation, Placement, Project, RelKind, Relationship, Section, Status,
};
use serde::Deserialize;

pub const PROJECT_FILE: &str = "reqman.toml";

/// What a file of a specification is, by its path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileKind {
    Project,
    Artifact(Key),
    Section(String),
    Record { kind: String, id: String },
    Other,
}

pub fn artifact_path(key: &Key) -> String {
    format!("artifacts/{}/{}.md", key.prefix, key.subid)
}

pub fn section_path(name: &str) -> String {
    format!("sections/{name}.md")
}

pub fn record_path(kind: &str, id: &str) -> String {
    format!("records/{kind}/{id}.yaml")
}

/// Classifies a path relative to the specification's directory.
pub fn classify(path: &str) -> FileKind {
    if path == PROJECT_FILE {
        return FileKind::Project;
    }
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        ["artifacts", prefix, file] => match file.strip_suffix(".md") {
            Some(subid) => match Key::parse(&format!("{prefix}-{subid}")) {
                Ok(key) => FileKind::Artifact(key),
                Err(_) => FileKind::Other,
            },
            None => FileKind::Other,
        },
        ["sections", file] => match file.strip_suffix(".md") {
            Some(name) if !name.is_empty() => FileKind::Section(name.to_string()),
            _ => FileKind::Other,
        },
        ["records", kind, file] => match file.strip_suffix(".yaml") {
            Some(id) => FileKind::Record {
                kind: kind.to_string(),
                id: id.to_string(),
            },
            None => FileKind::Other,
        },
        _ => FileKind::Other,
    }
}

/// The relative path from the directory of `from` to `to`, both relative to
/// the specification's directory.
pub fn relative_link(from: &str, to: &str) -> String {
    let from_dir: Vec<&str> = match from.rfind('/') {
        Some(i) => from[..i].split('/').collect(),
        None => Vec::new(),
    };
    let to_parts: Vec<&str> = to.split('/').collect();
    let common = from_dir
        .iter()
        .zip(to_parts.iter())
        .take_while(|(a, b)| a == b)
        .count();
    let mut out: Vec<&str> = vec![".."; from_dir.len() - common];
    out.extend_from_slice(&to_parts[common..]);
    out.join("/")
}

/// Resolves a link target written in the file at `from` to a path relative
/// to the specification's directory, if it stays within it.
pub fn resolve_link(from: &str, target: &str) -> Option<String> {
    let target = target.split('#').next().unwrap_or(target);
    if target.contains("://") || target.starts_with('/') || target.is_empty() {
        return None;
    }
    let mut parts: Vec<&str> = match from.rfind('/') {
        Some(i) => from[..i].split('/').collect(),
        None => Vec::new(),
    };
    for piece in target.split('/') {
        match piece {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            p => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

// ── Markdown links ──────────────────────────────────────────────────────────

/// An inline Markdown link `[text](target)`, with byte spans.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub start: usize,
    pub end: usize,
    pub text_start: usize,
    pub text_end: usize,
    pub text: String,
    pub target: String,
}

/// Finds the inline links of a Markdown text, outside code spans and fenced
/// code blocks.
pub fn find_links(md: &str) -> Vec<Link> {
    let bytes = md.as_bytes();
    let mut links = Vec::new();
    let mut i = 0;
    let mut in_fence = false;
    let mut line_start = true;
    while i < bytes.len() {
        if line_start {
            let rest = &md[i..];
            let trimmed = rest.trim_start_matches(' ');
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                in_fence = !in_fence;
            }
        }
        if in_fence {
            line_start = bytes[i] == b'\n';
            i += 1;
            continue;
        }
        match bytes[i] {
            b'\n' => {
                line_start = true;
                i += 1;
                continue;
            }
            b'`' => {
                // Skip a code span: the same run of backticks closes it.
                let run = bytes[i..].iter().take_while(|&&b| b == b'`').count();
                let fence = &md[i..i + run];
                match md[i + run..].find(fence) {
                    Some(close) => i = i + run + close + run,
                    None => i += run,
                }
                line_start = false;
                continue;
            }
            b'\\' => {
                i += 2;
                line_start = false;
                continue;
            }
            b'[' => {
                if let Some(link) = link_at(md, i) {
                    i = link.end;
                    links.push(link);
                    line_start = false;
                    continue;
                }
            }
            _ => {}
        }
        line_start = false;
        i += 1;
    }
    links
}

fn link_at(md: &str, start: usize) -> Option<Link> {
    let bytes = md.as_bytes();
    let mut depth = 0usize;
    let mut j = start;
    while j < bytes.len() {
        match bytes[j] {
            b'\\' => j += 1,
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            b'\n' if j + 1 < bytes.len() && bytes[j + 1] == b'\n' => return None,
            _ => {}
        }
        j += 1;
    }
    if j >= bytes.len() || j + 1 >= bytes.len() || bytes[j + 1] != b'(' {
        return None;
    }
    let close = md[j + 2..].find(')')? + j + 2;
    let target = &md[j + 2..close];
    if target.contains(char::is_whitespace) {
        return None;
    }
    Some(Link {
        start,
        end: close + 1,
        text_start: start + 1,
        text_end: j,
        text: md[start + 1..j].to_string(),
        target: target.to_string(),
    })
}

/// A reference to an artifact: a link whose text is an identifier and whose
/// target is the artifact's file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub link: Link,
    pub ident: Ident,
}

/// The references to artifacts in a text written in the file at `from`.
pub fn find_references(md: &str, from: &str) -> Vec<Reference> {
    find_links(md)
        .into_iter()
        .filter_map(|link| {
            let ident = Ident::parse(&link.text).ok()?;
            let path = resolve_link(from, &link.target)?;
            match classify(&path) {
                FileKind::Artifact(_) => Some(Reference { link, ident }),
                _ => None,
            }
        })
        .collect()
}

// ── YAML scalars ────────────────────────────────────────────────────────────

/// A YAML scalar for `text`: plain where YAML reads it back as the same
/// string, double-quoted otherwise.
pub fn yaml_scalar(text: &str) -> String {
    if plain_is_safe(text) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn plain_is_safe(text: &str) -> bool {
    let Some(first) = text.chars().next() else {
        return false;
    };
    if text != text.trim() || text.contains('\n') || text.contains('\t') {
        return false;
    }
    if "-?:,[]{}#&*!|>'\"%@`".contains(first) || first.is_ascii_digit() || first == '+' || first == '.' {
        return false;
    }
    if text.contains(": ") || text.contains(" #") || text.ends_with(':') {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    !matches!(
        lower.as_str(),
        "true" | "false" | "yes" | "no" | "on" | "off" | "null" | "~" | "y" | "n"
    )
}

// ── Front matter ────────────────────────────────────────────────────────────

/// Splits a file into its front matter and its body, with the line on which
/// the body starts.
pub fn split_front_matter(text: &str) -> Result<(&str, &str, u32), String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
        .ok_or("the file does not start with front matter (a line `---`)")?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            let yaml = &rest[..offset];
            let body = &rest[offset + line.len()..];
            // The opening line, the front matter, the closing line.
            let mut body_line = yaml.lines().count() as u32 + 3;
            let body = match body.strip_prefix('\n') {
                Some(b) => {
                    body_line += 1;
                    b
                }
                None => body,
            };
            return Ok((yaml, body, body_line));
        }
        offset += line.len();
    }
    Err("the front matter is not closed by a line `---`".to_string())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArtifactFront {
    version: u32,
    status: String,
    #[serde(default)]
    stereotype: Option<String>,
    title: String,
    #[serde(default)]
    interface: bool,
    #[serde(default)]
    relationships: serde_yaml::Mapping,
    #[serde(default)]
    coverage: serde_yaml::Mapping,
    #[serde(default)]
    terminal: Option<serde_yaml::Value>,
    #[serde(default)]
    formerly: Vec<String>,
}

fn items(kind: &str, value: &serde_yaml::Value) -> Result<Vec<(String, Option<String>)>, String> {
    let seq = value
        .as_sequence()
        .ok_or_else(|| format!("`{kind}` must hold a list"))?;
    seq.iter()
        .map(|item| match item {
            serde_yaml::Value::String(s) => Ok((s.clone(), None)),
            serde_yaml::Value::Mapping(m) if m.len() == 1 => {
                let (k, v) = m.iter().next().expect("one entry");
                let k = k
                    .as_str()
                    .ok_or_else(|| format!("an item of `{kind}` must name an identifier"))?;
                let v = v
                    .as_str()
                    .ok_or_else(|| format!("the note of {k} must be text"))?;
                Ok((k.to_string(), Some(v.to_string())))
            }
            _ => Err(format!(
                "an item of `{kind}` is an identifier, or an identifier with its note"
            )),
        })
        .collect()
}

/// Parses an artifact's file.
pub fn parse_artifact(key: &Key, text: &str) -> Result<Artifact, String> {
    let (yaml, body, _) = split_front_matter(text)?;
    let front: ArtifactFront =
        serde_yaml::from_str(yaml).map_err(|e| format!("front matter: {e}"))?;
    let status = Status::parse(&front.status)
        .ok_or_else(|| format!("unknown status `{}`", front.status))?;
    if front.version == 0 {
        return Err("a version is a positive number".to_string());
    }
    let mut relationships = Vec::new();
    for (kind, value) in &front.relationships {
        let kind = kind.as_str().ok_or("a relationship kind must be text")?;
        let rel = RelKind::parse(kind).ok_or_else(|| format!("unknown relationship kind `{kind}`"))?;
        for (target, note) in items(kind, value)? {
            let target = Ident::parse(&target).map_err(|e| format!("{target}: {e}"))?;
            relationships.push(Relationship {
                kind: rel,
                target,
                note,
            });
        }
    }
    let mut obligations = Vec::new();
    for (kind, value) in &front.coverage {
        let kind = kind.as_str().ok_or("an obligation's kind must be text")?;
        for (target, note) in items(kind, value)? {
            let target = match Ident::parse(&target) {
                Ok(id) => ObTarget::Artifact(id),
                Err(_) if !target.is_empty() && target.bytes().all(|b| b.is_ascii_uppercase()) => {
                    ObTarget::Type(target)
                }
                Err(e) => return Err(format!("{target}: {e}")),
            };
            obligations.push(Obligation {
                kind: kind.to_string(),
                target,
                note,
            });
        }
    }
    let terminal = match front.terminal {
        None | Some(serde_yaml::Value::Bool(false)) => None,
        Some(serde_yaml::Value::Bool(true)) => Some(String::new()),
        Some(serde_yaml::Value::String(reason)) => Some(reason),
        Some(_) => return Err("`terminal` is `true` or the reason for the marker".to_string()),
    };
    let formerly = front
        .formerly
        .iter()
        .map(|k| Key::parse(k).map_err(|e| format!("formerly: {k}: {e}")))
        .collect::<Result<Vec<Key>, String>>()?;
    Ok(Artifact {
        id: key.with_version(front.version),
        title: front.title,
        status,
        stereotype: front.stereotype,
        interface: front.interface,
        relationships,
        obligations,
        terminal,
        body: body.trim_end().to_string(),
        formerly,
    })
}

/// Groups items by a kind, keeping the order in which each kind first comes.
fn grouped<T>(items: &[T], kind: impl Fn(&T) -> String) -> Vec<(String, Vec<&T>)> {
    let mut groups: Vec<(String, Vec<&T>)> = Vec::new();
    for item in items {
        let k = kind(item);
        match groups.iter_mut().find(|(g, _)| *g == k) {
            Some((_, list)) => list.push(item),
            None => groups.push((k, vec![item])),
        }
    }
    groups
}

fn push_item(out: &mut String, id: &str, note: &Option<String>) {
    match note {
        None => out.push_str(&format!("  - {id}\n")),
        Some(note) => out.push_str(&format!("  - {id}: {}\n", yaml_scalar(note))),
    }
}

/// Writes an artifact's file.
pub fn write_artifact(a: &Artifact) -> String {
    let mut out = String::from("---\n");
    out.push_str(&format!("version: {}\n", a.id.version));
    out.push_str(&format!("status: {}\n", a.status));
    if let Some(stereotype) = &a.stereotype {
        out.push_str(&format!("stereotype: {}\n", yaml_scalar(stereotype)));
    }
    out.push_str(&format!("title: {}\n", yaml_scalar(&a.title)));
    if a.interface {
        out.push_str("interface: true\n");
    }
    if !a.formerly.is_empty() {
        out.push_str("formerly:\n");
        for key in &a.formerly {
            out.push_str(&format!("  - {key}\n"));
        }
    }
    if !a.relationships.is_empty() {
        out.push_str("relationships:\n");
        for (kind, rels) in grouped(&a.relationships, |r| r.kind.name().to_string()) {
            out.push_str(&format!("  {kind}:\n"));
            for r in rels {
                push_item(&mut out, &r.target.to_string(), &r.note);
            }
        }
    }
    if !a.obligations.is_empty() {
        out.push_str("coverage:\n");
        for (kind, obs) in grouped(&a.obligations, |o| o.kind.clone()) {
            out.push_str(&format!("  {}:\n", yaml_scalar(&kind)));
            for o in obs {
                push_item(&mut out, &o.target.to_string(), &o.note);
            }
        }
    }
    match &a.terminal {
        Some(reason) if reason.is_empty() => out.push_str("terminal: true\n"),
        Some(reason) => out.push_str(&format!("terminal: {}\n", yaml_scalar(reason))),
        None => {}
    }
    out.push_str("---\n");
    if !a.body.trim().is_empty() {
        out.push('\n');
        out.push_str(a.body.trim_end());
        out.push('\n');
    }
    out
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SectionFront {
    title: String,
}

/// Parses a narrative section's file.
pub fn parse_section(name: &str, text: &str) -> Result<Section, String> {
    let (yaml, body, _) = split_front_matter(text)?;
    let front: SectionFront =
        serde_yaml::from_str(yaml).map_err(|e| format!("front matter: {e}"))?;
    Ok(Section {
        name: name.to_string(),
        title: front.title,
        body: body.trim_end().to_string(),
    })
}

/// Writes a narrative section's file.
pub fn write_section(s: &Section) -> String {
    let mut out = format!("---\ntitle: {}\n---\n", yaml_scalar(&s.title));
    if !s.body.trim().is_empty() {
        out.push('\n');
        out.push_str(s.body.trim_end());
        out.push('\n');
    }
    out
}

/// What a section places: each line that holds only a link to an artifact's
/// file, or to another section's file.
pub fn placements(section: &Section) -> Vec<Placement> {
    let from = section_path(&section.name);
    let mut out = Vec::new();
    let mut in_fence = false;
    for line in section.body.lines() {
        let t = line.trim();
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence || !t.starts_with('[') || !t.ends_with(')') {
            continue;
        }
        let links = find_links(t);
        if links.len() != 1 || links[0].start != 0 || links[0].end != t.len() {
            continue;
        }
        let Some(path) = resolve_link(&from, &links[0].target) else {
            continue;
        };
        match classify(&path) {
            FileKind::Artifact(key) => out.push(Placement::Artifact(key)),
            FileKind::Section(name) => out.push(Placement::Section(name)),
            _ => {}
        }
    }
    out
}

/// Parses the project file. A mistake is told with the line that holds it.
pub fn parse_project(text: &str) -> Result<Project, String> {
    toml::from_str(text).map_err(|e: toml::de::Error| {
        let message = e.message().split_whitespace().collect::<Vec<_>>().join(" ");
        let line = e.span().map(|at| text[..at.start].matches('\n').count());
        match line.and_then(|n| Some((n + 1, text.lines().nth(n)?.trim()))) {
            Some((n, line)) if !line.is_empty() => format!("line {n}, “{line}”: {message}"),
            _ => message,
        }
    })
}

/// Writes the project file.
pub fn write_project(project: &Project) -> String {
    toml::to_string(project).expect("the project file serialises")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_resolve_both_ways() {
        let from = "sections/intro.md";
        let to = "artifacts/ABC/X.Y.md";
        let link = relative_link(from, to);
        assert_eq!(link, "../artifacts/ABC/X.Y.md");
        assert_eq!(resolve_link(from, &link).as_deref(), Some(to));
        assert_eq!(relative_link("artifacts/ABC/X.md", "artifacts/DEF/Y.md"), "../DEF/Y.md");
    }

    #[test]
    fn artifact_round_trip() {
        let text = "---\nversion: 2\nstatus: draft\ntitle: \"A title: with a colon\"\nrelationships:\n  deriveReqt:\n  - ABC-X-01\ncoverage:\n  verify:\n  - TS\n  refine:\n  - USE-Y-01: Show it\nterminal: because\n---\n\nThe body [ABC-X-01](../ABC/X.md).\n";
        let key = Key::new("DEF", "Z");
        let a = parse_artifact(&key, text).unwrap();
        assert_eq!(a.id.to_string(), "DEF-Z-02");
        assert_eq!(a.title, "A title: with a colon");
        assert_eq!(a.relationships.len(), 1);
        assert_eq!(a.obligations.len(), 2);
        assert_eq!(a.terminal.as_deref(), Some("because"));
        assert_eq!(write_artifact(&a), text);
        let refs = find_references(&a.body, &artifact_path(&key));
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].ident.to_string(), "ABC-X-01");
    }

    #[test]
    fn unknown_keys_are_refused() {
        let text = "---\nversion: 1\nstatus: draft\ntitle: T\nowner: someone\n---\n";
        assert!(parse_artifact(&Key::new("A", "B"), text).is_err());
        let text = "---\nversion: 1\nstatus: done\ntitle: T\n---\n";
        assert!(parse_artifact(&Key::new("A", "B"), text).is_err());
    }

    #[test]
    fn a_project_file_says_only_what_the_project_sets() {
        use crate::model::{RelKind, Role};
        let p = parse_project("").unwrap();
        assert_eq!(p.project.main_branches(), ["main", "master"]);
        assert_eq!((p.rules.title_limit, p.rules.vague_terms.is_empty()), (36, false));
        assert_eq!(parse_project(&write_project(&p)).unwrap(), p);

        // A line of the table of roles replaces the default of that line.
        let set = |text: &str| parse_project(text).unwrap().rules;
        let rules = set("[rules.roles.refine]\ndesign = [\"requirement\"]\ntest-case = []\n");
        assert_eq!(rules.targets(RelKind::Refine, Role::Design), [Role::Requirement]);
        assert_eq!(rules.targets(RelKind::Refine, Role::TestCase), []);
        assert_eq!(rules.targets(RelKind::Refine, Role::Decision), [Role::Requirement, Role::Decision]);
        assert_eq!(rules.targets(RelKind::Satisfy, Role::Design), [Role::Requirement, Role::Decision]);
        assert_eq!(rules.title_limit, 36);
        // Each kind and each role has the name that the sources use.
        for kind in RelKind::ALL {
            let rules = set(&format!("[rules.roles.{}]\nuse-case = [\"implementation\"]\n", kind.name()));
            assert_eq!(rules.targets(kind, Role::UseCase), [Role::Implementation]);
        }
        let mut p = p;
        p.rules = rules;
        assert_eq!(parse_project(&write_project(&p)).unwrap(), p);
    }

    #[test]
    fn a_mistake_in_the_project_file_names_its_line() {
        let says = |text: &str| parse_project(text).unwrap_err();
        assert_eq!(
            says("[rules.roles.refine]\ndesign = [\"decisions\"]\n"),
            "line 2, “design = [\"decisions\"]”: unknown variant `decisions`, expected one of `requirement`, \
             `use-case`, `decision`, `design`, `test-case`, `implementation`"
        );
        for (text, opening) in [
            ("[rules.roles.refines]\ndesign = []\n", "line 1, “[rules.roles.refines]”: "),
            ("\n[rules]\ntitle-limits = 3\n", "line 3, “title-limits = 3”: unknown field"),
            ("[rules]\ntitle-limit = x\n", "line 2, “title-limit = x”: "),
        ] {
            assert!(says(text).starts_with(opening), "{}", says(text));
        }
    }

    #[test]
    fn scalars_that_need_quotes() {
        for s in ["yes", "12", "a: b", "#x", "- x", "x #y", "", " x", "true"] {
            let q = yaml_scalar(s);
            let back: String = serde_yaml::from_str(&q).unwrap();
            assert_eq!(back, s, "{q}");
        }
        assert_eq!(yaml_scalar("Plain title"), "Plain title");
    }
}

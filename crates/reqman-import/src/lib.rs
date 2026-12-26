//! The LaTeX sources of a specification, written with `reqman.sty`: read
//! without running TeX (ADR-INTEROP.FORMAT-03, FDS-INTEROP.READ-01), and
//! rewritten in place (`source`).
//!
//! The reading follows the inputs of the main file to the chapters and their
//! sections, takes each type declaration as a type of the project, and each
//! requirement environment as an artifact. Bodies and prose are converted to
//! Markdown; what the conversion cannot express is kept as LaTeX and
//! reported.

// IMP-IMPORT.READ-01: satisfy FDS-INTEROP.READ-01 partial: steps 2 to 6 and the failures; step 1 is reqman-ops's, for the editor and the commands
// IMP-IMPORT.LATEX-01: satisfy FDS-INTEROP.IMPORT-03 partial: steps 1 and 2, with the file of external links; step 3 is `reqman import --compare`, and that command writes, with the project file of step 4, a copy of the specification in Markdown, which the other commands take too

pub mod arrange;
pub mod convert;
pub mod label;
pub mod latex;
pub mod narrative;
pub mod source;

use convert::{Converter, Loss, MODEL_MACROS};
use label::{Home, Labels};
use reqman_core::format;
use reqman_core::ident::{Ident, Key};
use reqman_core::model::{
    AgentsConfig, Artifact, ArtifactType, ObTarget, Obligation, Project, ProjectInfo, RelKind,
    Relationship, Role, RulesConfig, Section, SourceConfig, Status,
};
use reqman_core::State;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// A place in the sources: a file, by the path it was read with, and a line.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    pub file: String,
    pub line: u32,
}

/// A piece of a section's text.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// Words of its own, as Markdown, and where they start in the sources.
    Prose { text: String, at: Place },
    Artifact(Key),
    /// A subsection, by its name.
    Section(String),
}

/// What an import produced.
pub struct Imported {
    pub state: State,
    /// Where each artifact's environment begins.
    pub artifact_places: BTreeMap<Key, Place>,
    /// Where each section's heading stands. The root has none.
    pub section_places: BTreeMap<String, Place>,
    /// What each section's text is made of, in the order of the document.
    pub blocks: BTreeMap<String, Vec<Block>>,
    pub losses: Vec<Loss>,
    /// Macros and environments that the mapping does not know, unwrapped to
    /// their text.
    pub unknown: BTreeSet<String>,
    /// What the labels of the texts stand at.
    pub labels: Labels,
    /// The labels that no text sets, with the texts that refer to them.
    pub missing: BTreeMap<String, BTreeSet<Home>>,
    /// What the document calls a stereotype, where it says so.
    pub stereotypes: BTreeMap<String, String>,
    pub warnings: Vec<String>,
}

/// Options of an import.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// The project's lasting identifier.
    pub project_id: String,
    /// Paths, relative to the repository's root, that the citation scan
    /// leaves out.
    pub exclude: Vec<String>,
    /// The addresses by which commits name agents.
    pub agents: Vec<String>,
    /// Whether the texts keep the labels that they refer to, and mark their
    /// captions, for a reader who has `Imported::labels`. Otherwise they say
    /// what the labels stand at.
    pub keep_labels: bool,
}

struct RawArtifact {
    id: Ident,
    status: Status,
    stereotype: Option<String>,
    title: String,
    body: String,
    relationships: Vec<Relationship>,
    obligations: Vec<(String, ObTarget, Option<String>)>,
    terminal: Option<String>,
    formerly: Vec<Key>,
    file: String,
    /// The line of `\begin{requirement}`, and the one where the body starts.
    line: u32,
    body_line: u32,
}

enum Part {
    Prose { text: String, file: String, line: u32 },
    Artifact(Key),
    Section(String),
}

struct SectionBuilder {
    name: String,
    title: String,
    parts: Vec<Part>,
    place: Option<Place>,
}

struct Importer<'r> {
    read: &'r dyn Fn(&str) -> Result<String, String>,
    /// The path of the main file.
    main: &'r str,
    types: Vec<ArtifactType>,
    title: String,
    sections: Vec<SectionBuilder>,
    /// Open sections, by depth: index, chapter, section, subsection...
    stack: Vec<usize>,
    names: BTreeSet<String>,
    labels: Labels,
    artifacts: BTreeMap<Key, RawArtifact>,
    order: Vec<Key>,
    warnings: Vec<String>,
    /// The former keys of the renamed artifacts of the file being read, by
    /// identifier, which its comments keep.
    formerly: BTreeMap<String, Vec<Key>>,
}

fn slug(title: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() { "section".to_string() } else { out }
}

/// The role of a type, from the words that open its description, then from
/// its stereotype.
fn infer_role(prefix: &str, stereotype: &str, description: &str) -> Role {
    let head = description.split(':').next().unwrap_or("").to_lowercase();
    if head.contains("use case") || stereotype == "useCase" {
        Role::UseCase
    } else if head.contains("test") || stereotype == "verify" || stereotype == "testCase" {
        Role::TestCase
    } else if head.contains("implementation") || prefix == "IMP" {
        Role::Implementation
    } else if head.contains("decision") {
        Role::Decision
    } else if head.contains("design") {
        Role::Design
    } else {
        Role::Requirement
    }
}

const STRUCTURAL: &[&str] = &[
    "chapter", "section", "subsection", "subsubsection", "input", "include", "appendix",
    "maketitle", "tableofcontents", "listoffigures", "listoftables", "clearpage", "newpage",
    "cleardoublepage", "frontmatter", "mainmatter", "backmatter",
];

impl<'r> Importer<'r> {
    fn new_section(&mut self, title: &str, depth: usize, place: Place) -> usize {
        while self.stack.len() > depth {
            self.stack.pop();
        }
        let parent = *self.stack.last().expect("the root is open");
        let base = slug(title);
        let stem = if depth <= 1 {
            base
        } else {
            format!("{}.{base}", self.sections[parent].name)
        };
        let mut name = stem.clone();
        let mut n = 2;
        while self.names.contains(&name) || name == "index" {
            name = format!("{stem}-{n}");
            n += 1;
        }
        self.names.insert(name.clone());
        self.sections.push(SectionBuilder {
            name: name.clone(),
            title: title.to_string(),
            parts: Vec::new(),
            place: Some(place),
        });
        let index = self.sections.len() - 1;
        self.sections[parent].parts.push(Part::Section(name));
        self.stack.push(index);
        index
    }

    fn current(&mut self) -> &mut SectionBuilder {
        let i = *self.stack.last().expect("the root is open");
        &mut self.sections[i]
    }

    fn add_prose(&mut self, text: &str, file: &str, line: u32) {
        if text.trim_matches(|c: char| c.is_whitespace() || c == latex::JOIN).is_empty() {
            return;
        }
        let s = &self.sections[*self.stack.last().expect("the root is open")];
        let title = if s.title.is_empty() { &self.title } else { &s.title };
        self.labels.add_section(text, &s.name, title);
        self.current().parts.push(Part::Prose {
            text: text.to_string(),
            file: file.to_string(),
            line,
        });
    }

    /// Reads a file that the document takes in, or the main file, whose text
    /// is `raw`.
    fn parse_file(&mut self, path: &str, raw: &str) -> Result<(), String> {
        // A renamed artifact keeps its former keys in a comment, which the
        // reading leaves out (FDS-EDIT.RENAME-02).
        if raw.contains("formerly") {
            for f in source::find(raw).unwrap_or_default() {
                let keys = f.parts.formerly.iter().filter_map(|k| Key::parse(k).ok());
                self.formerly.insert(f.parts.id.clone(), keys.collect());
            }
        }
        let text = latex::strip_comments(raw);
        self.parse_text(&text, path, 1)
    }

    fn parse_text(&mut self, text: &str, file: &str, base_line: u32) -> Result<(), String> {
        let bytes = text.as_bytes();
        let lines = latex::Lines::new(text);
        let line_of = |offset: usize| base_line + lines.at(offset) - 1;
        let mut i = 0;
        let mut prose_start = 0;
        while i < bytes.len() {
            if bytes[i] != b'\\' {
                i += 1;
                continue;
            }
            let Some((name, after)) = latex::macro_at(text, i) else {
                i += 1;
                continue;
            };
            let is_requirement = name == "begin"
                && latex::arg(text, after).is_some_and(|(env, _)| env == "requirement");
            if !STRUCTURAL.contains(&name) && !is_requirement {
                i = after.max(i + 1);
                continue;
            }
            self.add_prose(&text[prose_start..i], file, line_of(prose_start));
            let line = line_of(i);
            let mut end = after;
            match name {
                "chapter" | "section" | "subsection" | "subsubsection" => {
                    let depth = match name {
                        "chapter" => 1,
                        "section" => 2,
                        "subsection" => 3,
                        _ => 4,
                    };
                    if text[end..].starts_with('*') {
                        end += 1;
                    }
                    if let Some((_, e)) = latex::opt_arg(text, end) {
                        end = e;
                    }
                    let (title, e) = latex::arg(text, end).ok_or_else(|| format!("{file}:{line}: \\{name} without a title"))?;
                    end = e;
                    let title = convert::normalize(&plain_title(title));
                    let place = Place {
                        file: file.to_string(),
                        line,
                    };
                    let index = self.new_section(&title, depth, place);
                    // A label right after the heading names the section.
                    let rest = &text[end..];
                    let skipped = rest.len() - rest.trim_start_matches(|c: char| c.is_whitespace() || c == latex::JOIN).len();
                    if text[end + skipped..].starts_with("\\label") {
                        if let Some((label, e)) = latex::arg(text, end + skipped + "\\label".len()) {
                            self.labels.add_heading(label, &self.sections[index].name, &title);
                            end = e;
                        }
                    }
                }
                "input" | "include" => {
                    let (target, e) = latex::arg(text, end).ok_or_else(|| format!("{file}:{line}: \\{name} without a file"))?;
                    end = e;
                    let target = target.trim();
                    let path = arrange::input_path(self.main, target).ok_or_else(|| {
                        format!("{file}:{line}: \\{name}{{{target}}} leads out of the project's directory, where reqman opens nothing")
                    })?;
                    let text = (self.read)(&path).map_err(|why| format!("{file}:{line}: \\{name}{{{target}}}: {why}"))?;
                    self.parse_file(&path, &text)?;
                }
                "begin" => {
                    end = self.requirement(text, i, file, &line_of)?;
                }
                _ => {}
            }
            i = end;
            prose_start = end;
        }
        self.add_prose(&text[prose_start..], file, line_of(prose_start));
        Ok(())
    }

    fn requirement(&mut self, text: &str, begin: usize, file: &str, line_of: &dyn Fn(usize) -> u32) -> Result<usize, String> {
        let line = line_of(begin);
        let (content, content_end, after) = latex::environment(text, begin, "requirement")
            .ok_or_else(|| format!("{file}:{line}: a requirement that does not end"))?;
        let (id_text, mut pos) = latex::arg(text, content).ok_or_else(|| format!("{file}:{line}: a requirement without an identifier"))?;
        let mut optional = Vec::new();
        while let Some((o, e)) = latex::opt_arg(text, pos) {
            optional.push(o.trim().to_string());
            pos = e;
        }
        let (title, body_start) = latex::arg(text, pos).ok_or_else(|| format!("{file}:{line}: {id_text} has no title"))?;
        let id = Ident::parse(id_text.trim()).map_err(|e| format!("{file}:{line}: {}: {e}", id_text.trim()))?;
        let status_text = optional.first().cloned().unwrap_or_else(|| "draft".to_string());
        let status = Status::parse(&status_text).ok_or_else(|| format!("{file}:{line}: {id}: unknown status {status_text}"))?;
        let stereotype = optional.get(1).cloned().filter(|s| !s.is_empty());
        let raw_body = &text[body_start..content_end];
        let body_line = line_of(body_start);
        let (body, relationships, obligations, terminal) = extract_model(raw_body, &id, file, line)?;
        if self.artifacts.contains_key(&id.key) {
            return Err(format!("{file}:{line}: a second artifact {} (FRE-MODEL.UNIQUE-01)", id.key));
        }
        self.labels.add_artifact(&body, &id, &convert::normalize(&plain_title(title)));
        let formerly = self.formerly.remove(id_text.trim()).unwrap_or_default();
        let key = id.key.clone();
        self.artifacts.insert(
            key.clone(),
            RawArtifact {
                id,
                status,
                stereotype,
                title: title.to_string(),
                body,
                relationships,
                obligations,
                terminal,
                formerly,
                file: file.to_string(),
                line,
                body_line,
            },
        );
        self.order.push(key.clone());
        self.current().parts.push(Part::Artifact(key));
        Ok(after)
    }
}

/// The title of the document in one line. What follows a line break is its
/// subtitle.
fn document_title(latex_text: &str) -> String {
    let text = plain_title(latex_text);
    let mut lines = text.split(latex::BREAK).map(convert::normalize).filter(|l| !l.is_empty());
    let title = lines.next().unwrap_or_default();
    let subtitle = lines.collect::<Vec<_>>().join(" ");
    if subtitle.is_empty() { title } else { format!("{title}: {subtitle}") }
}

/// Titles hold few macros: they are converted to plain text.
fn plain_title(latex_text: &str) -> String {
    Converter::new(String::new(), &|_| None, &|_| None).inline(latex_text, true)
}

type Model = (
    String,
    Vec<Relationship>,
    Vec<(String, ObTarget, Option<String>)>,
    Option<String>,
);

/// Takes the relationships, obligations and terminal marker out of a body.
fn extract_model(body: &str, id: &Ident, file: &str, line: u32) -> Result<Model, String> {
    let mut out = String::with_capacity(body.len());
    let mut relationships = Vec::new();
    let mut obligations = Vec::new();
    let mut terminal = None;
    let bytes = body.as_bytes();
    let mut i = 0;
    let mut last = 0;
    while i < bytes.len() {
        if bytes[i] != b'\\' {
            i += 1;
            continue;
        }
        let Some((name, after)) = latex::macro_at(body, i) else {
            i += 1;
            continue;
        };
        if name == "reqterminal" {
            out.push_str(&body[last..i]);
            let (reason, end) = match latex::opt_arg(body, after) {
                Some((r, e)) => (convert::normalize(&plain_title(r)), e),
                None => (String::new(), after),
            };
            terminal = Some(reason);
            i = end;
            last = end;
            continue;
        }
        let Some(&(_, n)) = MODEL_MACROS.iter().find(|(m, _)| *m == name) else {
            i = after.max(i + 1);
            continue;
        };
        out.push_str(&body[last..i]);
        let mut args = Vec::new();
        let mut end = after;
        for _ in 0..n {
            let (a, e) = latex::arg(body, end).ok_or_else(|| format!("{file}:{line}: {id}: \\{name} lacks an argument"))?;
            args.push(a.to_string());
            end = e;
        }
        match name {
            "reqcover" => {
                let target = args[1].trim().to_string();
                obligations.push((args[0].trim().to_string(), ObTarget::Type(target), None));
            }
            "reqexpect" => {
                let target = Ident::parse(args[1].trim()).map_err(|e| format!("{file}:{line}: {id}: {}: {e}", args[1].trim()))?;
                let note = convert::normalize(&plain_title(&args[2]));
                obligations.push((
                    args[0].trim().to_string(),
                    ObTarget::Artifact(target),
                    Some(note).filter(|n| !n.is_empty()),
                ));
            }
            rel => {
                let kind = RelKind::parse(rel).expect("a relationship macro");
                let target = Ident::parse(args[0].trim()).map_err(|e| format!("{file}:{line}: {id}: {}: {e}", args[0].trim()))?;
                relationships.push(Relationship {
                    kind,
                    target,
                    note: None,
                });
            }
        }
        i = end;
        last = end;
    }
    out.push_str(&body[last..]);
    Ok((out, relationships, obligations, terminal))
}

/// The file of external links of the specification whose main file is at
/// `main`: `NAME-externals.csv` beside it (SDS-INTEROP.LAYOUT-03).
pub fn externals_file(main: &str) -> String {
    format!("{}-externals.csv", main.strip_suffix(".tex").unwrap_or(main))
}

/// Imports the specification whose main file is at `main`. `read` reads a
/// file by its path; one that it cannot read is not there.
pub fn import(
    main: &str,
    read: &dyn Fn(&str) -> Result<String, String>,
    options: &Options,
) -> Result<Imported, String> {
    // The file of external links stays as it is, to the byte.
    let externals = read(&externals_file(main)).ok();
    // The LaTeX reads alike whichever way its lines end: no place in what
    // comes of it counts the bytes of a file.
    let read = &|path: &str| read(path).map(|text| if text.contains('\r') { text.replace("\r\n", "\n") } else { text });
    let raw = read(main)?;
    let text = latex::strip_comments(&raw);
    let mut imp = Importer {
        read,
        main,
        types: Vec::new(),
        title: String::new(),
        sections: vec![SectionBuilder {
            name: "index".to_string(),
            title: String::new(),
            parts: Vec::new(),
            place: None,
        }],
        stack: vec![0],
        names: BTreeSet::from(["index".to_string()]),
        labels: Labels::default(),
        artifacts: BTreeMap::new(),
        order: Vec::new(),
        warnings: Vec::new(),
        formerly: BTreeMap::new(),
    };

    // The preamble: the type declarations and the title.
    let doc_start = text.find("\\begin{document}").ok_or("the main file has no \\begin{document}")?;
    let doc_end = text.find("\\end{document}").unwrap_or(text.len());
    let mut from = 0;
    while let Some(p) = text[from..].find("\\reqmantype") {
        let at = from + p + "\\reqmantype".len();
        let (prefix, e1) = latex::arg(&text, at).ok_or("\\reqmantype without a prefix")?;
        let (stereotype, e2) = latex::arg(&text, e1).ok_or("\\reqmantype without a stereotype")?;
        let (description, e3) = latex::arg(&text, e2).ok_or("\\reqmantype without a description")?;
        let (terminal, e4) = match latex::opt_arg(&text, e3) {
            Some((o, e)) => (o.trim() == "terminal", e),
            None => (false, e3),
        };
        let description = convert::normalize(&plain_title(description));
        imp.types.push(ArtifactType {
            prefix: prefix.trim().to_string(),
            role: infer_role(prefix.trim(), stereotype.trim(), &description),
            stereotype: stereotype.trim().to_string(),
            description,
            terminal,
        });
        from = e4;
    }
    let mut stereotypes = BTreeMap::new();
    for (p, name) in text.match_indices("\\reqmanlabel") {
        if let [stereotype, words] = convert::arguments_at(&text, p + name.len(), 2).0.as_slice() {
            stereotypes.insert(stereotype.trim().to_string(), convert::normalize(&plain_title(words)));
        }
    }
    let title_at = text[..doc_start]
        .match_indices("\\title")
        .map(|(p, _)| p)
        .find(|&p| !text[p + "\\title".len()..].starts_with(|c: char| c.is_ascii_alphabetic()));
    if let Some(p) = title_at {
        if let Some((t, _)) = latex::arg(&text, p + "\\title".len()) {
            imp.title = document_title(t);
        }
    }
    let body_start = doc_start + "\\begin{document}".len();
    let body_text = &text[body_start..doc_end];
    let body_line = latex::line_at(&text, body_start, 1);
    // The type declarations sit in the body too: take them out of the prose.
    let mut body_owned = body_text.to_string();
    while let Some(p) = body_owned.find("\\reqmantype") {
        let at = p + "\\reqmantype".len();
        let mut end = at;
        for _ in 0..3 {
            end = latex::arg(&body_owned, end).map(|(_, e)| e).unwrap_or(end);
        }
        end = latex::opt_arg(&body_owned, end).map(|(_, e)| e).unwrap_or(end);
        let newlines = body_owned[p..end].matches('\n').count();
        body_owned.replace_range(p..end, &"\n".repeat(newlines));
    }
    let main_name = main.to_string();
    imp.parse_text(&body_owned, &main_name, body_line)?;

    // Pass two: convert, now that every label and artifact is known.
    let labels = std::mem::take(&mut imp.labels);
    // A reference is a link whatever it names, so that the checks find one to
    // an earlier version, or to an artifact that does not exist.
    let path_of = |id: &str| Ident::parse(id).ok().map(|i| format::artifact_path(&i.key));
    let missing = RefCell::new(BTreeMap::new());
    let label = |home: &Home, l: &str| {
        if !labels.holds(l) {
            missing.borrow_mut().entry(l.to_string()).or_insert_with(BTreeSet::new).insert(home.clone());
        }
        if options.keep_labels { Some(labels.by_label(l)) } else { labels.by_name(l) }
    };
    let mut losses = Vec::new();
    let mut unknown = BTreeSet::new();

    let mut artifacts = BTreeMap::new();
    for raw in imp.artifacts.values() {
        let path = format::artifact_path(&raw.id.key);
        let title = convert::normalize(&plain_title(&raw.title));
        let home = Home::Artifact(raw.id.key.clone());
        let label = |l: &str| label(&home, l);
        let mut c = Converter {
            mark_captions: options.keep_labels,
            reqid: Some((raw.id.to_string(), title.clone())),
            place: raw.id.to_string(),
            file: raw.file.clone(),
            base_line: raw.body_line,
            ..Converter::new(path.clone(), &path_of, &label)
        };
        let body = c.blocks(&raw.body, raw.body_line);
        losses.extend(c.losses);
        unknown.extend(c.unknown);
        let ty = imp.types.iter().find(|t| t.prefix == raw.id.key.prefix);
        // The stereotype is stated only where it differs from its type's.
        let stereotype = raw
            .stereotype
            .clone()
            .filter(|s| ty.is_none_or(|t| &t.stereotype != s));
        artifacts.insert(
            raw.id.key.clone(),
            Artifact {
                id: raw.id.clone(),
                title,
                status: raw.status,
                stereotype,
                interface: false,
                relationships: raw.relationships.clone(),
                obligations: raw
                    .obligations
                    .iter()
                    .map(|(kind, target, note)| Obligation {
                        kind: kind.clone(),
                        target: target.clone(),
                        note: note.clone(),
                    })
                    .collect(),
                terminal: raw.terminal.clone(),
                body,
                formerly: raw.formerly.clone(),
            },
        );
    }

    let mut sections = BTreeMap::new();
    let mut pieces = BTreeMap::new();
    for s in &imp.sections {
        let path = format::section_path(&s.name);
        let home = Home::Section(s.name.clone());
        let label = |l: &str| label(&home, l);
        let mut blocks: Vec<String> = Vec::new();
        let mut held: Vec<Block> = Vec::new();
        for part in &s.parts {
            match part {
                Part::Prose { text, file, line } => {
                    let mut c = Converter {
                        mark_captions: options.keep_labels,
                        place: format!("section {}", s.name),
                        file: file.clone(),
                        base_line: *line,
                        ..Converter::new(path.clone(), &path_of, &label)
                    };
                    let md = c.blocks(text, *line);
                    losses.extend(c.losses);
                    unknown.extend(c.unknown);
                    if !md.trim().is_empty() {
                        let blank = text.len() - text.trim_start_matches(|c: char| c.is_whitespace() || c == latex::JOIN).len();
                        let at = Place { file: file.clone(), line: latex::line_at(text, blank, *line) };
                        held.push(Block::Prose { text: md.clone(), at });
                        blocks.push(md);
                    }
                }
                Part::Artifact(key) => {
                    held.push(Block::Artifact(key.clone()));
                    let id = artifacts.get(key).map(|a: &Artifact| a.id.to_string()).unwrap_or_default();
                    blocks.push(format!(
                        "[{id}]({})",
                        format::relative_link(&path, &format::artifact_path(key))
                    ));
                }
                Part::Section(name) => {
                    held.push(Block::Section(name.clone()));
                    let title = imp
                        .sections
                        .iter()
                        .find(|x| &x.name == name)
                        .map(|x| x.title.clone())
                        .unwrap_or_default();
                    blocks.push(format!(
                        "[{}]({})",
                        title.replace(['[', ']'], ""),
                        format::relative_link(&path, &format::section_path(name))
                    ));
                }
            }
        }
        let title = if s.name == "index" { imp.title.clone() } else { s.title.clone() };
        pieces.insert(s.name.clone(), held);
        sections.insert(
            s.name.clone(),
            Section {
                name: s.name.clone(),
                title,
                body: blocks.join("\n\n"),
            },
        );
    }

    let mut exclude = options.exclude.clone();
    exclude.sort();
    exclude.dedup();
    let project = Project {
        project: ProjectInfo {
            id: options.project_id.clone(),
            name: if imp.title.is_empty() { "Specification".to_string() } else { imp.title.clone() },
            format: 1,
            reqman: reqman_core::RELEASE.to_string(),
            main_branch: Some("main".to_string()),
        },
        types: imp.types.clone(),
        rules: RulesConfig::default(),
        source: SourceConfig { exclude, ..Default::default() },
        agents: AgentsConfig {
            addresses: options.agents.clone(),
        },
    };
    let warnings = std::mem::take(&mut imp.warnings);
    let artifact_places = imp
        .artifacts
        .iter()
        .map(|(k, a)| {
            let place = Place {
                file: a.file.clone(),
                line: a.line,
            };
            (k.clone(), place)
        })
        .collect();
    let section_places = imp
        .sections
        .iter()
        .filter_map(|s| Some((s.name.clone(), s.place.clone()?)))
        .collect();
    let mut state = State::new(project, artifacts, sections, Vec::new());
    // IMP-IMPORT.EXTERNALS-01: satisfy FDS-INTEROP.EXTERNALS-01 partial: step 1, the file beside the main file
    state.externals = externals.map(|text| format::parse_externals(&text));
    Ok(Imported {
        state,
        artifact_places,
        section_places,
        blocks: pieces,
        losses,
        unknown,
        missing: missing.into_inner(),
        stereotypes,
        labels,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_is_one_line_without_its_footnotes() {
        let title = |text: &str| document_title(&latex::strip_comments(text));
        assert_eq!(title("Requirement Manager%\n  \\\\[0.4em]\\large Specification"), "Requirement Manager: Specification");
        assert_eq!(
            title("A Cache\\textsuperscript{\\textregistered}%\n  \\thanks{\\emph{Cache} is a trademark.}\\\\\\large Requirements"),
            "A Cache®: Requirements"
        );
        assert_eq!(title("Notes"), "Notes");
    }

    // IMP-TEST.ELSEWHERE-01: satisfy TC-INTEROP.ELSEWHERE-01 partial: of step 1 the names, on texts alone
    #[test]
    fn an_input_stays_in_the_project() {
        let asked = RefCell::new(Vec::new());
        let read = |name: &str, main: &str| {
            let text = format!("\\begin{{document}}\n\\chapter{{One}}\n\\input{{{name}}}\n\\end{{document}}\n");
            asked.borrow_mut().clear();
            let file = |path: &str| {
                asked.borrow_mut().push(path.to_string());
                if path == main { Ok(text.clone()) } else { Ok("Words.\n".to_string()) }
            };
            import(main, &file, &Options::default()).map(|_| asked.borrow().last().cloned().unwrap())
        };
        for (name, path) in [
            ("part", "docs/spec/part.tex"),
            ("./parts//one.tex", "docs/spec/parts/one.tex"),
            ("../common/x", "docs/common/x.tex"),
            ("../../x", "x.tex"),
            ("été", "docs/spec/été.tex"),
        ] {
            assert_eq!(read(name, "docs/spec/main.tex").as_deref(), Ok(path), "{name}");
        }
        assert_eq!(read("part", "main.tex").as_deref(), Ok("part.tex"));
        for name in [
            "//host.invalid/share/x",
            "\\\\host.invalid\\share\\x",
            "/etc/x",
            "C:/x",
            "c:x",
            "../../../x",
            "a/../../../../x",
        ] {
            let why = read(name, "docs/spec/main.tex").unwrap_err();
            assert!(why.starts_with(&format!("docs/spec/main.tex:3: \\input{{{name}}} leads out of the project")), "{why}");
            assert_eq!(asked.borrow().len(), 2, "nothing but the main file and its links outside is asked for: {asked:?}");
        }
        assert!(read("../x", "main.tex").is_err());
    }
}

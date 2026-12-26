//! The texts that a section has of its own, as its readers see them and as an
//! author edits them: the title in its heading, and its passages, between the
//! artifacts and the subsections that frame them.

// IMP-EDITOR.NARRATIVE-01: satisfy FDS-EDIT.NARRATIVE-01 partial: steps 2 and 4 to 6, the refusals, the failures and the invariants; narrative.rs of reqman-import finds the passages and rewrites them, and page/passage.rs of reqman-ui edits them

use super::{About, Answer, Files, Placed, Session, brought_in, in_latex, refuse, sketches_of, stamp, words};
use crate::{problems, text};
use reqman_api as api;
use reqman_core::check::{self, Diagnostic, Place};
use reqman_core::{State, format, render};
use reqman_import::label::Home;
use reqman_import::narrative::{self, Own};
use reqman_import::source::{self, Within};
use reqman_import::{Block, Imported, arrange, latex};
use std::ops::Range;

/// What parts the pieces of a section's HTML while it is made. No text holds
/// it: HTML in a text shows as text.
const PART: &str = "<!--part-->";

/// A piece of a section's text as HTML: a passage, or what frames one.
struct Piece {
    html: String,
    passage: Option<usize>,
}

/// An edit of a section's own text, applied in memory.
struct Applied {
    /// The files that it changes.
    files: Files,
    imported: Imported,
    report: Vec<Diagnostic>,
    /// The section's name, which follows its title.
    name: String,
    /// The passage as it would be written.
    body: String,
    /// What the reports of the checks do not say.
    warnings: Vec<api::Problem>,
}

/// The first line of a range and its last one, counted from 1.
pub(super) fn lines(text: &str, at: &Range<usize>) -> (u32, u32) {
    let first = latex::line_at(text, at.start, 1);
    (first, latex::line_at(&text[at.start..], at.len(), first))
}

/// The names of the sections, in the order of the document.
fn names(st: &State) -> Vec<String> {
    st.sections_in_order().into_iter().map(|(_, s)| s.name.clone()).collect()
}

/// The sections whose names differ between two states with the same headings.
fn renamed(before: Vec<String>, after: Vec<String>) -> Vec<(String, String)> {
    if before.len() != after.len() {
        return Vec::new();
    }
    before.into_iter().zip(after).filter(|(b, a)| b != a).collect()
}

fn pieces(name: &str, own: Option<&Own>, files: &Files, imported: &Imported) -> Vec<Piece> {
    let st = &imported.state;
    let from = format::section_path(name);
    let passages = own.map(|o| o.passages.as_slice()).unwrap_or_default();
    let spans: Vec<(u32, u32)> = passages.iter().map(|p| lines(&files[&p.file], &p.span)).collect();
    let mut out: Vec<Piece> = Vec::new();
    for block in imported.blocks.get(name).into_iter().flatten() {
        let (html, passage) = match block {
            Block::Prose { text, at } => {
                let holds =
                    |(p, l): (&narrative::Passage, &(u32, u32))| p.file == at.file && (l.0..=l.1).contains(&at.line);
                (render::markdown_to_html(text, &from, st), passages.iter().zip(&spans).position(holds))
            }
            Block::Artifact(k) => {
                let a = st.get(k);
                let id = a.map(|a| a.id.to_string()).unwrap_or_else(|| k.to_string());
                let title = render::escape_html(a.map(|a| a.title.as_str()).unwrap_or_default());
                (format!("<a class=\"place artifact\" href=\"#{k}\"><b>{id}</b> {title}</a>"), None)
            }
            Block::Section(n) => {
                let title = render::escape_html(st.sections.get(n).map(|s| s.title.as_str()).unwrap_or(n));
                (format!("<a class=\"place\" href=\"#section-{n}\">{title}</a>"), None)
            }
        };
        match out.last_mut() {
            Some(last) if passage.is_some() && last.passage == passage => last.html.push_str(&html),
            _ => out.push(Piece { html, passage }),
        }
    }
    // Its drawings and its captions are counted over the whole text.
    let whole: Vec<&str> = out.iter().map(|p| p.html.as_str()).collect();
    let dressed = text::dress(&whole.join(PART), &Home::Section(name.to_string()), imported);
    for (piece, html) in out.iter_mut().zip(dressed.split(PART)) {
        piece.html = html.to_string();
    }
    out
}

/// A passage as HTML of its own: its references count its drawings alone.
fn alone(pieces: &[Piece], passage: usize) -> String {
    let drawings = |p: &Piece| p.html.matches("<pre class=\"drawing\">").count();
    let before = pieces.iter().take_while(|p| p.passage != Some(passage)).map(drawings).sum();
    let own = pieces.iter().find(|p| p.passage == Some(passage));
    own.map(|p| text::part(&p.html, before..before + drawings(p))).unwrap_or_default()
}

impl Session {
    /// A section's own text, with the artifacts and the subsections that it
    /// places as links.
    pub fn section(&self, name: &str) -> Answer<api::SectionText> {
        let gone = || refuse(format!("the document no longer holds the section {name}"));
        let s = self.now.state().sections.get(name).ok_or_else(gone)?;
        let place = self.now.imported.section_places.get(name);
        let own = place.and_then(|p| self.now.own.get(p));
        let pieces = pieces(name, own, &self.now.files, &self.now.imported);
        let mut html = String::new();
        for p in &pieces {
            match p.passage {
                Some(n) => {
                    // One that something stands in has no control.
                    let whole = own.and_then(|o| o.passages.get(n)).is_some_and(|p| p.whole);
                    let held = if whole { "" } else { " data-held" };
                    html.push_str(&format!("<div class=\"passage\" data-passage=\"{n}\"{held}>{}</div>", p.html));
                }
                None => html.push_str(&p.html),
            }
        }
        let title = match (own, place) {
            (Some(own), Some(p)) => &self.now.files[&p.file][own.title.clone()],
            _ => "",
        };
        let document = |passage: Option<usize>, text: &str, html: String| api::Document {
            key: name.to_string(),
            draft: api::Draft {
                title: words(title),
                body: if passage.is_some() { text.replace("\r\n", "\n") } else { String::new() },
                within: Some(api::Within { section: name.to_string(), passage }),
                ..Default::default()
            },
            stamp: stamp(text),
            html,
            ..Default::default()
        };
        let mut passages: Vec<api::Passage> = Vec::new();
        for (n, p) in own.iter().flat_map(|o| &o.passages).enumerate() {
            let text = &self.now.files[&p.file];
            passages.push(api::Passage {
                document: p.whole.then(|| document(Some(n), &text[p.span.clone()], alone(&pieces, n))),
                file: p.file.clone(),
                lines: lines(text, &p.span),
            });
        }
        if let (Some(own), true) = (own, passages.is_empty()) {
            let line = latex::line_at(&self.now.files[&own.start.0], own.start.1, 1);
            passages.push(api::Passage {
                document: Some(document(Some(0), "", String::new())),
                file: own.start.0.clone(),
                lines: (line, line),
            });
        }
        Ok(api::SectionText {
            name: name.to_string(),
            title: s.title.clone(),
            html,
            file: place.map(|p| p.file.clone()).unwrap_or_default(),
            line: place.map(|p| p.line).unwrap_or_default(),
            heading: document(None, title, String::new()),
            passages,
        })
    }

    /// One of a section's own texts as the files have it.
    fn own_text(&self, at: &api::Within) -> Answer<api::Document> {
        let mut section = self.section(&at.section)?;
        let title = section.title;
        match at.passage {
            None => Ok(section.heading),
            Some(n) if n < section.passages.len() => {
                section.passages.swap_remove(n).document.ok_or_else(|| {
                    refuse(format!("something else stands in this text of “{title}”: edit it in its file"))
                })
            }
            Some(_) => Err(refuse(format!("“{title}” no longer holds this text"))),
        }
    }

    /// What an edit of a section's own text would do, were it saved now.
    pub(super) fn check_own(&self, draft: &api::Draft, at: &api::Within) -> Answer<api::Checked> {
        let sketches = sketches_of(&draft.body);
        let done = match self.apply_own(draft, at)? {
            Ok(done) => done,
            Err(problems) => return Ok(api::Checked { problems, sketches, ..Default::default() }),
        };
        let st = &done.imported.state;
        // A breach stays the same where its section took another name.
        let mut before = self.now.report.clone();
        for d in &mut before {
            if let Place::Section { name, .. } = &mut d.place
                && *name == at.section
            {
                name.clone_from(&done.name);
            }
        }
        let (new, settled) = check::brought_in((self.now.state(), &before), (st, &done.report));
        let (mut here, mut elsewhere) = (done.warnings, Vec::new());
        for (d, new) in done.report.iter().zip(new) {
            let own = matches!(&d.place, Place::Section { name, .. } if *name == done.name);
            let found = done.body.find(&d.words).filter(|_| own && !d.words.is_empty());
            let problem = api::Problem { new, ..problems::of(d, Placed::Elsewhere, st) };
            match found {
                Some(p) => here.push(api::Problem {
                    field: api::Field::Body,
                    span: Some(problems::units(&done.body, p..p + d.words.len())),
                    place: String::new(),
                    spot: api::Spot::Here,
                    ..problem
                }),
                None if new => elsewhere.push(problem),
                None => {}
            }
        }
        here.sort_by_key(|p| p.severity);
        elsewhere.sort_by_key(|p| p.severity);
        let html = at.passage.map(|n| {
            let mut files = self.now.files.clone();
            files.extend(done.files);
            let own = arrange::sections(&self.main, &files);
            let own = done.imported.section_places.get(&done.name).and_then(|p| own.get(p));
            alone(&pieces(&done.name, own, &files, &done.imported), n)
        });
        Ok(api::Checked { html, problems: here, elsewhere, settled, sketches, ..Default::default() })
    }

    /// Applies an edit of a section's own text in memory. The errors are
    /// those that keep it from being written.
    fn apply_own(&self, draft: &api::Draft, at: &api::Within) -> Answer<Result<Applied, Vec<api::Problem>>> {
        use api::Field;
        let st = self.now.state();
        let gone = || refuse(format!("the document no longer holds the section {}", at.section));
        let place = self.now.imported.section_places.get(&at.section).ok_or_else(gone)?;
        let own = self.now.own.get(place).ok_or_else(gone)?;
        // A reference follows the artifact that it names, also one that took
        // another version while the draft was open.
        let body = self.follow(draft.body.trim());
        let title = &self.now.files[&place.file][own.title.clone()];
        let mut errors = Vec::new();
        let (file, text, field, new, old) = match at.passage {
            None => {
                let new =
                    if words(title) == draft.title { title.to_string() } else { self.follow(&in_latex(&draft.title)) };
                if new.trim().is_empty() {
                    errors.push(problems::error(Field::Title, "give the section a title".into()));
                }
                if source::mask_comments(&new) != new {
                    let message = "write `\\%` for a percent sign: alone, `%` hides the rest of the line";
                    errors.push(problems::error(Field::Title, message.into()));
                }
                let text = narrative::retitle(&self.now.files[&place.file], &own.title, &new);
                (&place.file, text, Field::Title, new, title)
            }
            Some(n) => match own.passages.get(n) {
                Some(p) if p.whole => {
                    let text = &self.now.files[&p.file];
                    (
                        &p.file,
                        narrative::rewrite(text, &p.span, &body),
                        Field::Body,
                        body.clone(),
                        &text[p.span.clone()],
                    )
                }
                None if n == 0 && own.passages.is_empty() => {
                    let (file, start) = &own.start;
                    (file, narrative::begin(&self.now.files[file], *start, &body), Field::Body, body.clone(), "")
                }
                _ => return Err(self.own_text(at).err().unwrap_or_else(gone)),
            },
        };
        let mut warnings = brought_in(&[(field, &new)], &[(field, old)], Within::Section);
        errors.extend(warnings.extract_if(.., |p| p.severity == api::Severity::Error));
        if !errors.is_empty() {
            return Ok(Err(errors));
        }
        let mut files = Files::from([(file.clone(), text)]);
        files.retain(|p, t| self.now.files.get(p) != Some(t));
        let imported = self.import(&files)?;
        let (before, after) = (names(st), names(&imported.state));
        if before.len() != after.len() || st.artifacts != imported.state.artifacts {
            let message = "this text would change the sections or the artifacts around it";
            return Ok(Err(vec![problems::error(field, message.into())]));
        }
        let name = before.iter().position(|n| *n == at.section).map_or(at.section.clone(), |i| after[i].clone());
        if at.passage.is_some() {
            warnings.extend(self.doubts(&imported, &body, &Home::Section(name.clone())));
        }
        let report = self.diagnose(&imported.state, &self.now.citations);
        Ok(Ok(Applied { files, imported, report, name, body, warnings }))
    }

    /// Writes an edit of a section's own text to the files.
    pub(super) fn save_own(&mut self, save: &api::Save, at: &api::Within) -> Answer<api::Saved> {
        self.ready(None, "")?;
        let now = self.own_text(at)?;
        let title = |st: &State, name: &str| st.sections.get(name).map(|s| s.title.clone()).unwrap_or_default();
        let old = title(self.now.state(), &at.section);
        if now.stamp != save.stamp {
            return Err(api::Refusal {
                message: format!("“{old}” changed in its file since you started to edit it"),
                current: Some(Box::new(now)),
                ..Default::default()
            });
        }
        let done = match self.apply_own(&save.draft, at)? {
            Ok(done) => done,
            Err(errors) => return Err(refuse(errors.into_iter().map(|e| e.message).collect::<Vec<_>>().join("; "))),
        };
        let new = title(&done.imported.state, &done.name);
        let about = About::Section { before: at.section.clone(), after: done.name };
        let (message, label) = match at.passage {
            None => (format!("“{old}” is now “{new}”."), format!("the change of the title “{old}” to “{new}”")),
            Some(_) => (format!("Saved the text of “{new}”."), format!("the edit of the text of “{new}”")),
        };
        if done.files.is_empty() {
            let message = format!("“{old}” is as the files have it already.");
            return Ok(self.told(&about, true, message, false, Vec::new()));
        }
        let renamed = self.renaming(|s| s.write(label, about.clone(), done.files))?;
        Ok(self.told(&about, true, message, true, renamed))
    }

    /// Does what changes files, and says which sections have another name
    /// since.
    pub(super) fn renaming(&mut self, run: impl FnOnce(&mut Session) -> Answer<()>) -> Answer<Vec<(String, String)>> {
        let before = names(self.now.state());
        run(self)?;
        Ok(renamed(before, names(self.now.state())))
    }
}

//! The checks' diagnostics as the editor shows them: each at the field or the
//! passage that it concerns, and those that a draft brings in apart from
//! those that were there (FRE-EDIT.BREACHAT-01, FRE-EDIT.BREACHWIDE-01).

use reqman_api::{Field, Problem, Severity, Spot};
use reqman_core::State;
use reqman_core::check::{Diagnostic, Place};
use reqman_core::diff::{Passage, passages};
use reqman_core::ident::{Ident, Key, without_versions};
use reqman_core::model::Artifact;
use reqman_core::render::{escape_html, markdown_to_text};
use reqman_core::rules::{self, ReportSection};
use reqman_import::convert::first_paragraph;
use reqman_import::label::Home;
use reqman_import::source::{Parts, Statement};
use std::collections::HashMap;
use std::ops::Range;

/// Where a diagnostic is shown.
pub enum Placed<'a> {
    /// On the artifact that these parts make.
    In(&'a Parts),
    /// On the draft of this artifact.
    Of(&'a Key, &'a Parts),
    /// Apart from its artifact, which it must therefore name.
    Elsewhere,
}

pub fn error(field: Field, message: String) -> Problem {
    Problem {
        rule: "draft".to_string(),
        severity: Severity::Error,
        field,
        message: sentence(&message),
        new: true,
        ..Default::default()
    }
}

/// A text refers to a label that no text sets.
pub fn missing_label(label: &str, home: &Home, state: &State) -> Problem {
    let (place, spot) = match home {
        Home::Artifact(key) => {
            (state.get(key).map_or_else(|| key.to_string(), |a| a.id.to_string()), Spot::Artifact(key.to_string()))
        }
        Home::Section(name) => (in_section(name, state), Spot::Section(name.clone())),
    };
    let message = format!("Nothing sets the label `{label}`: unless a macro does, the reference leads nowhere");
    Problem { severity: Severity::Breach, place, spot, ..error(Field::Body, message) }
}

/// What a reader calls a section, at the head of what lies there.
pub fn in_section(name: &str, state: &State) -> String {
    match state.sections.get(name) {
        Some(s) => format!("The section “{}”", s.title),
        None => format!("The section {name}"),
    }
}

/// A range of bytes, in UTF-16 units.
pub fn units(text: &str, r: Range<usize>) -> (usize, usize) {
    let count = |s: &str| s.encode_utf16().count();
    let start = count(&text[..r.start]);
    (start, start + count(&text[r]))
}

/// The artifact that a diagnostic lies on.
pub fn artifact_of(d: &Diagnostic) -> Option<Key> {
    match &d.place {
        Place::Artifact { id, .. } => Ident::parse(id).ok().map(|i| i.key),
        _ => None,
    }
}

/// The artifacts of a cycle, in its order.
fn cycle(d: &Diagnostic) -> Vec<Key> {
    if d.rule != "structure.cycle" {
        return Vec::new();
    }
    d.words.split(" -> ").filter_map(|k| Key::parse(k).ok()).collect()
}

/// Whether a diagnostic is this artifact's: it lies on it, or it is a cycle
/// through it.
pub fn concerns(d: &Diagnostic, key: &Key) -> bool {
    artifact_of(d).as_ref() == Some(key) || cycle(d).contains(key)
}

/// Where a diagnostic lies, for a reader.
pub fn place(d: &Diagnostic) -> String {
    match &d.place {
        Place::Artifact { id, .. } => id.clone(),
        Place::Section { name, .. } => format!("the section {name}"),
        Place::SpecFile { file, line: Some(l) } | Place::File { file, line: Some(l) } => format!("{file}:{l}"),
        Place::SpecFile { file, line: None } | Place::File { file, line: None } => file.clone(),
        Place::Project => "the project".to_string(),
    }
}

fn spot(d: &Diagnostic) -> Spot {
    match &d.place {
        Place::Artifact { .. } => artifact_of(d).map_or(Spot::Here, |k| Spot::Artifact(k.to_string())),
        Place::Section { name, .. } => Spot::Section(name.clone()),
        Place::File { file, line } | Place::SpecFile { file, line: line @ Some(_) } => Spot::File(file.clone(), *line),
        Place::SpecFile { .. } | Place::Project => Spot::Here,
    }
}

pub fn of(d: &Diagnostic, placed: Placed, state: &State) -> Problem {
    let severity = match d.section() {
        ReportSection::Breaches if d.blocking => Severity::Blocking,
        ReportSection::Breaches => Severity::Breach,
        _ => Severity::Open,
    };
    let (field, span) = match &placed {
        Placed::In(parts) => field(d, None, parts),
        Placed::Of(key, parts) => field(d, Some(key), parts),
        Placed::Elsewhere => (Field::Whole, None),
    };
    let span = match &placed {
        Placed::In(parts) | Placed::Of(_, parts) => span.map(|r| units(&parts.body, r)),
        Placed::Elsewhere => None,
    };
    let (place, spot) = match (&placed, &d.place) {
        (Placed::Elsewhere, Place::Section { name, .. }) => (in_section(name, state), spot(d)),
        (Placed::Elsewhere, _) => (place(d), spot(d)),
        _ => Default::default(),
    };
    let from = match &placed {
        Placed::Of(key, _) => Some((*key).clone()),
        _ => artifact_of(d),
    };
    let copied = || {
        let master = Ident::parse(&d.words).ok().filter(|_| d.rule == "structure.copy-differs")?;
        Some(apart(state.get(&master.key)?, state.get(from.as_ref()?)?))
    };
    Problem {
        rule: d.rule.clone(),
        summary: rules::info(&d.rule).map(|r| r.summary.to_string()).unwrap_or_default(),
        severity,
        field,
        message: round(d, from.as_ref()).unwrap_or_else(|| sentence(&d.message)),
        difference: copied().unwrap_or_default(),
        span,
        place,
        spot,
        new: false,
    }
}

/// Where a copy differs from its master: in the words, or else in what
/// stands around them.
fn apart(master: &Artifact, copy: &Artifact) -> String {
    let text = |a: &Artifact| format!("{}\n\n{}", a.title, markdown_to_text(&a.body));
    let source = |a: &Artifact| format!("{}\n\n{}", a.title, a.body);
    match (text(master), text(copy)) {
        (m, c) if m != c => difference(&m, &c),
        _ => difference(&source(master), &source(copy)),
    }
}

/// What a cycle says: its artifacts by name, from this one and back to it.
fn round(d: &Diagnostic, from: Option<&Key>) -> Option<String> {
    let keys = cycle(d);
    let start = keys.iter().position(|k| Some(k) == from).unwrap_or(0);
    let mut names: Vec<&str> = d.related.iter().map(String::as_str).collect();
    if names.is_empty() || names.len() != keys.len() {
        return None;
    }
    names.rotate_left(start);
    names.push(names[0]);
    Some(format!("The deriveReqt and refine relationships form a cycle: {}", names.join(" → ")))
}

/// A message that opens with a capital letter, unless it opens with a name.
pub fn sentence(message: &str) -> String {
    let first = message.split(' ').next().unwrap_or("");
    let word = first.chars().all(|c| c.is_lowercase() || c == ',');
    let mut chars = message.chars();
    match chars.next() {
        Some(c) if word && first != "reqman" => c.to_uppercase().chain(chars).collect(),
        _ => message.to_string(),
    }
}

/// The part of the artifact that a diagnostic concerns, and the passage of
/// the body.
fn field(d: &Diagnostic, key: Option<&Key>, parts: &Parts) -> (Field, Option<Range<usize>>) {
    let relationships: Vec<(&str, &str)> = parts
        .statements
        .iter()
        .filter_map(|s| match s {
            Statement::Relationship { kind, target } => Some((kind.as_str(), target.as_str())),
            _ => None,
        })
        .collect();
    let obligations: Vec<(&str, &str)> = parts
        .statements
        .iter()
        .filter_map(|s| match s {
            Statement::Cover { kind, prefix } => Some((kind.as_str(), prefix.as_str())),
            Statement::Expect { kind, target, .. } => Some((kind.as_str(), target.as_str())),
            _ => None,
        })
        .collect();
    let relationship = |found: Option<usize>| found.map(Field::Relationship).unwrap_or(Field::Relationships);
    let statement = || first_paragraph(&parts.body);
    match d.rule.as_str() {
        "model.undeclared-prefix" | "model.former-key" | "model.former-taken" | "history.version" => {
            (Field::Identifier, None)
        }
        "writing.title-length" => (Field::Title, None),
        "writing.shall" | "writing.ears" => (Field::Body, Some(statement())),
        "writing.vague" | "writing.escape" => {
            let within = statement();
            let found = find_words(&parts.body[within.clone()], &d.words);
            (Field::Body, found.map(|r| within.start + r.start..within.start + r.end))
        }
        "model.dangling" | "history.stale-reference" => {
            if let Some(i) = relationships.iter().position(|(_, t)| *t == d.words) {
                (Field::Relationship(i), None)
            } else if let Some(i) = obligations.iter().position(|(_, t)| *t == d.words) {
                (Field::Obligation(i), None)
            } else {
                (Field::Body, parts.body.find(&d.words).map(|p| p..p + d.words.len()))
            }
        }
        "structure.roles" => {
            let words: Vec<&str> = d.words.split(' ').collect();
            let at = relationships.iter().position(|(k, t)| words.get(1) == Some(k) && words.get(2) == Some(t));
            (relationship(at), None)
        }
        "structure.copy-differs" => (relationship(relationships.iter().position(|(k, _)| *k == "copies")), None),
        "structure.cycle" => {
            let keys = cycle(d);
            let here = key.cloned().or_else(|| artifact_of(d));
            let next = here
                .and_then(|h| keys.iter().position(|k| *k == h))
                .map(|i| format!("{}-", keys[(i + 1) % keys.len()]));
            let at = next.and_then(|n| relationships.iter().position(|(_, t)| t.starts_with(&n)));
            (relationship(at), None)
        }
        "structure.orphan" => (Field::Relationships, None),
        "coverage.unaccounted" => (Field::Obligations, None),
        "coverage.unmet" | "model.meetable" => {
            let at = obligations.iter().position(|(k, t)| d.words == format!("{k} {t}"));
            (at.map(Field::Obligation).unwrap_or(Field::Obligations), None)
        }
        _ => (Field::Whole, None),
    }
}

/// The passage that holds these words, letter case and the spaces between
/// them aside.
fn find_words(text: &str, words: &str) -> Option<Range<usize>> {
    let words: Vec<&str> = words.split_whitespace().collect();
    let starts = |at: usize, word: &str| {
        let end = at + word.len();
        text.is_char_boundary(end.min(text.len())) && text.get(at..end).is_some_and(|t| t.eq_ignore_ascii_case(word))
    };
    let first = words.first()?;
    'starts: for (at, _) in text.char_indices() {
        if !starts(at, first) || text[..at].chars().next_back().is_some_and(char::is_alphanumeric) {
            continue;
        }
        let mut end = at + first.len();
        for word in &words[1..] {
            let next = end + text[end..].len() - text[end..].trim_start().len();
            if next == end || !starts(next, word) {
                continue 'starts;
            }
            end = next + word.len();
        }
        return Some(at..end);
    }
    None
}

/// For each diagnostic of `after`, whether `before` lacks it, and how many of
/// `before` are gone. Versions are left out of the comparison, since an
/// edit moves them.
pub fn compare(before: &[Diagnostic], after: &[Diagnostic]) -> (Vec<bool>, usize) {
    let name = |d: &Diagnostic| (d.rule.clone(), d.place.anchor(), without_versions(&d.words));
    let mut left: HashMap<(String, String, String), usize> = HashMap::new();
    for d in before {
        *left.entry(name(d)).or_default() += 1;
    }
    let new = after
        .iter()
        .map(|d| match left.get_mut(&name(d)) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .collect();
    (new, left.values().sum())
}

/// Two texts merged, as HTML with removed passages in `del` and added ones in
/// `ins`.
pub fn difference(old: &str, new: &str) -> String {
    passages(old, new)
        .into_iter()
        .map(|(kind, text)| {
            let text = escape_html(&text);
            match kind {
                Passage::Same => text,
                Passage::Removed => format!("<del>{text}</del>"),
                Passage::Added => format!("<ins>{text}</ins>"),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_found_whatever_their_spacing() {
        let t = "It shall, Where\n  possible, be easy. Uneasy.";
        assert_eq!(find_words(t, "where possible").map(|r| &t[r]), Some("Where\n  possible"));
        assert_eq!(find_words(t, "easy").map(|r| &t[r]), Some("easy"));
        assert_eq!(find_words("uneasy é", "easy"), None);
        assert_eq!(units("é😀b", "é😀".len().."é😀b".len()), (3, 4));
    }

    #[test]
    fn messages_open_as_sentences() {
        assert_eq!(sentence("the title is long"), "The title is long");
        assert_eq!(sentence("no TC verifies it"), "No TC verifies it");
        assert_eq!(sentence("deriveReqt relationship to X"), "deriveReqt relationship to X");
    }
}

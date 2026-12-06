//! Generated edits: the next version of each altered artifact, and the
//! update of each reference to an artifact that took a new version
//! (FDS-IMPACT.GENERATE-01). `reqman fix` applies them in a working copy
//! (FRE-INTEROP.FIXUP-01).

// IMP-CORE.EDITS-01: satisfy FDS-IMPACT.GENERATE-01 partial: steps 2 and 4, versions and references; copies and the releases of dependencies are left for later

use crate::format::{self, Reference};
use crate::ident::{Ident, Key};
use crate::model::ObTarget;
use crate::state::State;
use std::collections::BTreeMap;
use std::fmt;

/// An edit that reqman generates, shown apart from the author's
/// (FRE-IMPACT.REFSHOWN-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeneratedEdit {
    Version { from: Ident, to: Ident },
    Reference { file: String, from: Ident, to: Ident },
}

impl fmt::Display for GeneratedEdit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GeneratedEdit::Version { from, to } => write!(f, "version: {from} -> {to}"),
            GeneratedEdit::Reference { file, from, to } => {
                write!(f, "reference in {file}: {from} -> {to}")
            }
        }
    }
}

/// Rewrites the text of each reference that names an earlier version.
fn rewrite_references(
    text: &str,
    from_file: &str,
    current: &BTreeMap<Key, Ident>,
    edits: &mut Vec<GeneratedEdit>,
    file_label: &str,
) -> String {
    let refs: Vec<Reference> = format::find_references(text, from_file);
    let mut out = text.to_string();
    for r in refs.iter().rev() {
        if let Some(cur) = current.get(&r.ident.key) {
            if r.ident.version < cur.version {
                out.replace_range(r.link.text_start..r.link.text_end, &cur.to_string());
                edits.push(GeneratedEdit::Reference {
                    file: file_label.to_string(),
                    from: r.ident.clone(),
                    to: cur.clone(),
                });
            }
        }
    }
    out
}

/// The generated edits of a change from `base` to `head`, and the state with
/// them applied. Without a base, only the references are updated.
pub fn generate(base: Option<&State>, head: &State) -> (State, Vec<GeneratedEdit>) {
    let mut edits = Vec::new();
    let mut artifacts = head.artifacts.clone();
    if let Some(base) = base {
        for (key, a) in artifacts.iter_mut() {
            if let Some(b) = base.get(key) {
                let altered = a.title != b.title || a.body.trim_end() != b.body.trim_end();
                if altered && a.id.version == b.id.version {
                    let to = b.id.next();
                    edits.push(GeneratedEdit::Version {
                        from: a.id.clone(),
                        to: to.clone(),
                    });
                    a.id = to;
                }
            }
        }
    }
    let current: BTreeMap<Key, Ident> = artifacts
        .iter()
        .map(|(k, a)| (k.clone(), a.id.clone()))
        .collect();
    let stale = |id: &Ident| current.get(&id.key).filter(|c| id.version < c.version).cloned();
    for a in artifacts.values_mut() {
        let path = format::artifact_path(a.key());
        for r in a.relationships.iter_mut() {
            if let Some(cur) = stale(&r.target) {
                edits.push(GeneratedEdit::Reference {
                    file: path.clone(),
                    from: r.target.clone(),
                    to: cur.clone(),
                });
                r.target = cur;
            }
        }
        for o in a.obligations.iter_mut() {
            if let ObTarget::Artifact(id) = &o.target {
                if let Some(cur) = stale(id) {
                    edits.push(GeneratedEdit::Reference {
                        file: path.clone(),
                        from: id.clone(),
                        to: cur.clone(),
                    });
                    o.target = ObTarget::Artifact(cur);
                }
            }
        }
        a.title = rewrite_references(&a.title, &path, &current, &mut edits, &path);
        a.body = rewrite_references(&a.body, &path, &current, &mut edits, &path);
    }
    let mut sections = head.sections.clone();
    for s in sections.values_mut() {
        let path = format::section_path(&s.name);
        s.body = rewrite_references(&s.body, &path, &current, &mut edits, &path);
    }
    let state = State::new(head.project.clone(), artifacts, sections, head.records.clone());
    (state, edits)
}

//! Generated edits: the next version of each altered artifact, and the
//! update of each reference to an artifact that took a new version
//! (FDS-IMPACT.GENERATE-01). `reqman fix` applies them in a working copy
//! (FRE-INTEROP.FIXUP-01).

// IMP-CORE.EDITS-01: satisfy FDS-IMPACT.GENERATE-01 partial: steps 2 and 4, versions and references; copies and the releases of dependencies are left for later

use crate::format::{self, Reference};
use crate::ident::{Ident, Key, without_versions};
use crate::model::{Artifact, ObTarget};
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

/// Whether `after` alters `before`: its title or its body changed, other than
/// by an update of the versions that its references name. Such an update is no
/// alteration, so it gives no new version (the Definitions, and
/// FDS-IMPACT.GENERATE-01, step 4).
pub fn altered(before: &Artifact, after: &Artifact) -> bool {
    let differ = |a: &str, b: &str| a != b && without_versions(a) != without_versions(b);
    differ(&before.title, &after.title) || differ(before.body.trim_end(), after.body.trim_end())
}

/// The identifiers that references take: those of renamed artifacts, and the
/// current one of each artifact cited at an earlier version.
struct Successors {
    renamed: BTreeMap<Ident, Ident>,
    current: BTreeMap<Key, Ident>,
}

impl Successors {
    fn of(&self, id: &Ident) -> Option<&Ident> {
        self.renamed
            .get(id)
            .or_else(|| self.current.get(&id.key).filter(|c| id.version < c.version))
    }
}

/// Rewrites the text of each reference that names a superseded version.
fn rewrite_references(
    text: &str,
    from_file: &str,
    successors: &Successors,
    edits: &mut Vec<GeneratedEdit>,
    file_label: &str,
) -> String {
    let refs: Vec<Reference> = format::find_references(text, from_file);
    let mut out = text.to_string();
    for r in refs.iter().rev() {
        if let Some(to) = successors.of(&r.ident) {
            out.replace_range(r.link.text_start..r.link.text_end, &to.to_string());
            edits.push(GeneratedEdit::Reference {
                file: file_label.to_string(),
                from: r.ident.clone(),
                to: to.clone(),
            });
        }
    }
    out
}

/// The versions that a change from `base` gives the artifacts of `head`: the
/// next one of each artifact it alters, whatever the number of edits, and the
/// version of the base for one whose alteration was undone
/// (FRE-MODEL.UNDONE-02).
pub fn versions(base: &State, head: &State) -> Vec<(Ident, Ident)> {
    let mut out = Vec::new();
    for (key, a) in &head.artifacts {
        let Some(b) = base.get(key) else { continue };
        let to = if altered(b, a) { b.id.next() } else { b.id.clone() };
        if a.id != to {
            out.push((a.id.clone(), to));
        }
    }
    out
}

/// The generated edits of a change from `base` to `head`, and the state with
/// them applied. Without a base, only the references are updated.
pub fn generate(base: Option<&State>, head: &State) -> (State, Vec<GeneratedEdit>) {
    let mut edits = Vec::new();
    let mut artifacts = head.artifacts.clone();
    let mut renamed = BTreeMap::new();
    for (from, to) in base.map(|b| versions(b, head)).unwrap_or_default() {
        if let Some(a) = artifacts.get_mut(&from.key) {
            a.id = to.clone();
        }
        edits.push(GeneratedEdit::Version {
            from: from.clone(),
            to: to.clone(),
        });
        renamed.insert(from, to);
    }
    let successors = Successors {
        renamed,
        current: artifacts.iter().map(|(k, a)| (k.clone(), a.id.clone())).collect(),
    };
    for a in artifacts.values_mut() {
        let path = format::artifact_path(a.key());
        for r in a.relationships.iter_mut() {
            if let Some(to) = successors.of(&r.target) {
                edits.push(GeneratedEdit::Reference {
                    file: path.clone(),
                    from: r.target.clone(),
                    to: to.clone(),
                });
                r.target = to.clone();
            }
        }
        for o in a.obligations.iter_mut() {
            if let ObTarget::Artifact(id) = &o.target {
                if let Some(to) = successors.of(id) {
                    edits.push(GeneratedEdit::Reference {
                        file: path.clone(),
                        from: id.clone(),
                        to: to.clone(),
                    });
                    o.target = ObTarget::Artifact(to.clone());
                }
            }
        }
        a.title = rewrite_references(&a.title, &path, &successors, &mut edits, &path);
        a.body = rewrite_references(&a.body, &path, &successors, &mut edits, &path);
    }
    let mut sections = head.sections.clone();
    for s in sections.values_mut() {
        let path = format::section_path(&s.name);
        s.body = rewrite_references(&s.body, &path, &successors, &mut edits, &path);
    }
    let state = State::new(head.project.clone(), artifacts, sections, head.records.clone());
    (state, edits)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROJECT: &str = r#"
[project]
id = "01TEST"
name = "Test"
format = 1
reqman = "0.1.0"
main-branch = "main"

[[type]]
prefix = "NEED"
role = "requirement"
stereotype = "requirement"
description = "Need"
"#;

    fn state(artifacts: &[(&str, u32, &str)]) -> State {
        let mut files = BTreeMap::from([("reqman.toml".to_string(), PROJECT.to_string())]);
        for (subid, version, body) in artifacts {
            files.insert(
                format!("artifacts/NEED/{subid}.md"),
                format!("---\nversion: {version}\nstatus: draft\ntitle: T\n---\n\n{body}\n"),
            );
        }
        let loaded = State::load(&files).unwrap();
        assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
        loaded.state
    }

    fn versions_of(base: &State, head: &State) -> Vec<String> {
        generate(Some(base), head).1.iter().map(|e| e.to_string()).collect()
    }

    #[test]
    fn an_updated_reference_is_no_alteration() {
        let base = state(&[("A", 1, "Things."), ("B", 1, "See [NEED-A-01](A.md).")]);
        let head = state(&[("A", 2, "All things."), ("B", 1, "See [NEED-A-02](A.md).")]);
        assert!(altered(&base.artifacts[&Key::new("NEED", "A")], &head.artifacts[&Key::new("NEED", "A")]));
        assert_eq!(versions_of(&base, &head), Vec::<String>::new());
    }

    #[test]
    fn an_alteration_takes_the_next_version_once_and_an_undone_one_gives_it_back() {
        let base = state(&[("A", 1, "Things."), ("B", 1, "See [NEED-A-01](A.md).")]);
        let altered = state(&[("A", 1, "All things."), ("B", 1, "See [NEED-A-01](A.md).")]);
        let (first, edits) = generate(Some(&base), &altered);
        assert_eq!(edits.len(), 2, "{edits:?}");
        assert_eq!(first.artifacts[&Key::new("NEED", "B")].body.trim(), "See [NEED-A-02](A.md).");
        assert_eq!(generate(Some(&base), &first).1, Vec::new());
        // The alteration undone by hand, its version left behind.
        let undone = state(&[("A", 2, "Things."), ("B", 1, "See [NEED-A-02](A.md).")]);
        let (last, _) = generate(Some(&base), &undone);
        assert_eq!(last.artifacts, base.artifacts);
    }
}

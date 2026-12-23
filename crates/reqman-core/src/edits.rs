//! Generated edits: the next version of each altered artifact, and the
//! update of each reference to an artifact that took a new version or another
//! key (FDS-IMPACT.GENERATE-01). `reqman fix` applies them in a working copy
//! (FRE-INTEROP.FIXUP-01).
//!
//! A renamed artifact is the one of the earlier state that its key or one of
//! its former keys names, and a rename alters nothing (FDS-EDIT.RENAME-01).

// IMP-CORE.EDITS-01: satisfy FDS-IMPACT.GENERATE-01 partial: steps 2 and 4, versions and references; copies and the releases of dependencies are left for later
// IMP-CORE.RENAMES-01: satisfy FDS-EDIT.RENAME-01 partial: steps 4 and 5, an artifact paired with its earlier state through its former keys, and texts compared through the renames

use crate::format::{self, Reference};
use crate::ident::{Ident, Key, find_idents};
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

/// The keys of an earlier state whose artifacts a later one holds under
/// another key, each with that key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Renames(BTreeMap<Key, Key>);

impl Renames {
    /// The renames from `base` to `head`.
    pub fn between(base: &State, head: &State) -> Renames {
        let pairs = head.artifacts.values().filter_map(|a| Some((earlier(base, head, a)?.key().clone(), a.key().clone())));
        Renames(pairs.filter(|(b, h)| b != h).collect())
    }

    /// The key that the later state gives the artifact of `key`, if it renamed
    /// it.
    pub fn get(&self, key: &Key) -> Option<&Key> {
        self.0.get(key)
    }

    /// The key that the later state knows the artifact of `key` by.
    pub fn of<'a>(&'a self, key: &'a Key) -> &'a Key {
        self.0.get(key).unwrap_or(key)
    }
}

/// The artifact of `base` that `a`, of `head`, was: the one with its key or,
/// failing that, with the latest of its former keys that `head` leaves free
/// (FRE-MODEL.FORMERKEY-02).
pub fn earlier<'a>(base: &'a State, head: &State, a: &Artifact) -> Option<&'a Artifact> {
    let former = || a.formerly.iter().rev().filter(|f| head.get(f).is_none()).find_map(|f| base.get(f));
    base.get(a.key()).or_else(former)
}

/// `text`, written in the file at `from`, as `altered` compares it: each
/// reference reduced to the key of its target, and each other identifier to
/// its key, as `renames` gives them.
fn canonical(text: &str, from: &str, renames: &Renames) -> String {
    let bare = |text: &str| {
        let mut out = String::with_capacity(text.len());
        let mut last = 0;
        for f in find_idents(text) {
            out.push_str(&text[last..f.start]);
            out.push_str(&renames.of(&f.ident.key).to_string());
            last = f.end;
        }
        out.push_str(&text[last..]);
        out
    };
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for r in format::find_references(text, from) {
        out.push_str(&bare(&text[last..r.link.start]));
        let key = renames.of(&r.ident.key);
        out.push_str(&format!("[{key}]({key})"));
        last = r.link.end;
    }
    out.push_str(&bare(&text[last..]));
    out
}

/// Whether `after` alters `before`: its title or its body changed, other than
/// by an update of a reference to another artifact's new version, or to the
/// key that a rename in `renames` gave it. Neither the update nor the rename
/// is an alteration, so neither gives a new version (the Definitions,
/// FRE-MODEL.RENAMED-01, and FDS-IMPACT.GENERATE-01, step 4).
pub fn altered(before: &Artifact, after: &Artifact, renames: &Renames) -> bool {
    let (from, to) = (format::artifact_path(before.key()), format::artifact_path(after.key()));
    let differ = |a: &str, b: &str| a != b && canonical(a, &from, renames) != canonical(b, &to, &Renames::default());
    differ(&before.title, &after.title) || differ(before.body.trim_end(), after.body.trim_end())
}

/// The identifiers that references take: those of artifacts that took a new
/// version, the current one of each artifact cited at an earlier version, and
/// that of each artifact cited by a former key.
struct Successors {
    renamed: BTreeMap<Ident, Ident>,
    current: BTreeMap<Key, Ident>,
    former: BTreeMap<Key, Ident>,
}

impl Successors {
    fn of(&self, id: &Ident) -> Option<&Ident> {
        self.renamed
            .get(id)
            .or_else(|| self.current.get(&id.key).filter(|c| id.version < c.version))
            .or_else(|| self.former.get(&id.key).filter(|_| !self.current.contains_key(&id.key)))
    }
}

/// Rewrites each reference that names a superseded version, or a former key:
/// its text and, for a former key, the file that it leads to.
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
            if to.key == r.ident.key {
                out.replace_range(r.link.text_start..r.link.text_end, &to.to_string());
            } else {
                let target = format::relative_link(from_file, &format::artifact_path(&to.key));
                out.replace_range(r.link.start..r.link.end, &format!("[{to}]({target})"));
            }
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
/// (FRE-MODEL.UNDONE-02). A renamed artifact takes them under its new key.
pub fn versions(base: &State, head: &State) -> Vec<(Ident, Ident)> {
    let renames = Renames::between(base, head);
    let mut out = Vec::new();
    for a in head.artifacts.values() {
        let Some(b) = earlier(base, head, a) else { continue };
        let version = if altered(b, a, &renames) { b.id.version + 1 } else { b.id.version };
        let to = a.key().with_version(version);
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
    let former = artifacts.values().flat_map(|a| a.formerly.iter().map(|f| (f.clone(), a.id.clone()))).rev().collect();
    let successors = Successors {
        renamed,
        current: artifacts.iter().map(|(k, a)| (k.clone(), a.id.clone())).collect(),
        former,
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
        let (a, b) = (&base.artifacts[&Key::new("NEED", "A")], &head.artifacts[&Key::new("NEED", "A")]);
        assert!(altered(a, b, &Renames::default()));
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

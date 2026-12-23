//! The state of a specification: its project file, its artifacts by key, its
//! narrative sections and its records, with indexes of the relationships in
//! both directions (SDS-MODEL.CORE-02).

use crate::check::{Diagnostic, Place};
use crate::format::{self, FileKind};
use crate::ident::{Ident, Key};
use crate::model::{Artifact, External, Externals, Placement, Project, RelKind, Role, Section};
use crate::records::{self, Record};
use std::collections::{BTreeMap, BTreeSet};

/// A relationship seen from its target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Incoming {
    pub source: Ident,
    pub kind: RelKind,
    /// The target as the source names it, with the version it names.
    pub target: Ident,
}

#[derive(Clone, Debug)]
pub struct State {
    pub project: Project,
    pub artifacts: BTreeMap<Key, Artifact>,
    pub sections: BTreeMap<String, Section>,
    pub records: Vec<Record>,
    /// The file of external links, if the specification has one
    /// (FDS-INTEROP.EXTERNALS-01).
    pub externals: Option<Externals>,
    incoming: BTreeMap<Key, Vec<Incoming>>,
    placement: BTreeMap<Key, String>,
    children: BTreeMap<String, Vec<Placement>>,
    /// Each former key, with the key of the first artifact that keeps it.
    formers: BTreeMap<Key, Key>,
}

/// A state read from files, with the breaches of the format found reading it.
pub struct Loaded {
    pub state: State,
    pub diagnostics: Vec<Diagnostic>,
}

impl State {
    /// Builds a state, and its indexes.
    pub fn new(
        project: Project,
        artifacts: BTreeMap<Key, Artifact>,
        sections: BTreeMap<String, Section>,
        records: Vec<Record>,
    ) -> State {
        let mut incoming: BTreeMap<Key, Vec<Incoming>> = BTreeMap::new();
        for a in artifacts.values() {
            for r in &a.relationships {
                incoming.entry(r.target.key.clone()).or_default().push(Incoming {
                    source: a.id.clone(),
                    kind: r.kind,
                    target: r.target.clone(),
                });
            }
        }
        let mut formers = BTreeMap::new();
        for a in artifacts.values() {
            for f in &a.formerly {
                formers.entry(f.clone()).or_insert_with(|| a.key().clone());
            }
        }
        let mut placement = BTreeMap::new();
        let mut children = BTreeMap::new();
        for s in sections.values() {
            let placed = format::placements(s);
            for p in &placed {
                if let Placement::Artifact(key) = p {
                    placement.entry(key.clone()).or_insert_with(|| s.name.clone());
                }
            }
            children.insert(s.name.clone(), placed);
        }
        State {
            project,
            artifacts,
            sections,
            records,
            externals: None,
            incoming,
            placement,
            children,
            formers,
        }
    }

    /// Reads a state from the files of a specification, given as paths
    /// relative to its directory with their text. The caller reads the
    /// files: the core library reads none.
    pub fn load(files: &BTreeMap<String, String>) -> Result<Loaded, String> {
        let project_text = files
            .get(format::PROJECT_FILE)
            .ok_or_else(|| format!("no {} in the specification's directory", format::PROJECT_FILE))?;
        let project = format::parse_project(project_text)
            .map_err(|e| format!("{}: {e}", format::PROJECT_FILE))?;
        let mut diagnostics = Vec::new();
        let mut artifacts = BTreeMap::new();
        let mut sections = BTreeMap::new();
        let mut records = Vec::new();
        let mut externals = None;
        for (path, text) in files {
            let result = match format::classify(path) {
                FileKind::Project | FileKind::Other => Ok(()),
                FileKind::Externals => {
                    externals = Some(format::parse_externals(text));
                    Ok(())
                }
                FileKind::Artifact(key) => format::parse_artifact(&key, text).map(|a| {
                    artifacts.insert(key, a);
                }),
                FileKind::Section(name) => format::parse_section(&name, text).map(|s| {
                    sections.insert(name, s);
                }),
                FileKind::Record { kind, id } => {
                    records::parse_record(&kind, &id, text).map(|r| records.push(r))
                }
            };
            if let Err(message) = result {
                diagnostics.extend(Diagnostic::new(
                    &project,
                    "format.schema",
                    Place::SpecFile { file: path.clone(), line: None },
                    path,
                    message,
                ));
            }
        }
        let mut state = State::new(project, artifacts, sections, records);
        state.externals = externals;
        Ok(Loaded { state, diagnostics })
    }

    /// Every file of the state, as a writer of reqman writes it.
    pub fn files(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        out.insert(format::PROJECT_FILE.to_string(), format::write_project(&self.project));
        for a in self.artifacts.values() {
            out.insert(format::artifact_path(a.key()), format::write_artifact(a));
        }
        for s in self.sections.values() {
            out.insert(format::section_path(&s.name), format::write_section(s));
        }
        if let Some(externals) = &self.externals {
            out.insert(format::EXTERNALS_FILE.to_string(), externals.text.clone());
        }
        out
    }

    /// The artifact that an end of a row of the file of external links names:
    /// an identifier of a type that the project declares, other than an
    /// implementation type (FDS-INTEROP.EXTERNALS-01).
    pub fn external_end(&self, end: &str) -> Option<Ident> {
        let id = Ident::parse(end.trim()).ok()?;
        (self.project.role_of(&id.key.prefix)? != Role::Implementation).then_some(id)
    }

    /// The rows of the file of external links that lead from the artifact of
    /// `key`, or to it, also by a former key, each with whether it leads to
    /// it.
    pub fn externals_of(&self, key: &Key) -> Vec<(&External, bool)> {
        let names = |end: &str| {
            self.external_end(end).is_some_and(|id| self.holder(&id.key).is_some_and(|a| a.key() == key))
        };
        let rows = self.externals.iter().flat_map(|e| &e.rows);
        rows.filter_map(|row| match (names(&row.source), names(&row.target)) {
            (_, true) => Some((row, true)),
            (true, false) => Some((row, false)),
            _ => None,
        })
        .collect()
    }

    pub fn get(&self, key: &Key) -> Option<&Artifact> {
        self.artifacts.get(key)
    }

    /// The artifact that keeps `key` as a former key: the one that had it
    /// before a rename (FRE-MODEL.FORMERKEY-02).
    pub fn renamed(&self, key: &Key) -> Option<&Artifact> {
        self.formers.get(key).and_then(|k| self.get(k))
    }

    /// The artifact that holds `key` now, or else the one that had it before a
    /// rename.
    pub fn holder(&self, key: &Key) -> Option<&Artifact> {
        self.get(key).or_else(|| self.renamed(key))
    }

    /// The key by which the artifact of `key` goes now: its current one if it
    /// had `key` before a rename, and else `key` (FRE-MODEL.FORMERFOUND-01).
    pub fn current(&self, key: &Key) -> Key {
        self.holder(key).map_or_else(|| key.clone(), |a| a.key().clone())
    }

    /// The artifact that bears exactly this identifier, version included.
    pub fn get_ident(&self, id: &Ident) -> Option<&Artifact> {
        self.artifacts.get(&id.key).filter(|a| a.id.version == id.version)
    }

    /// The relationships whose target is the artifact with this key.
    pub fn incoming(&self, key: &Key) -> &[Incoming] {
        self.incoming.get(key).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn role_of(&self, key: &Key) -> Option<Role> {
        self.project.role_of(&key.prefix)
    }

    /// The artifact's stereotype: the one it states, or its type's
    /// (FRE-MODEL.STEREOTYPE-01).
    pub fn stereotype_of(&self, a: &Artifact) -> String {
        a.stereotype
            .clone()
            .or_else(|| self.project.type_of(&a.id.key.prefix).map(|t| t.stereotype.clone()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "requirement".to_string())
    }

    /// The dependents of an artifact: the sources of the relationships that
    /// target it, and the artifacts in conflict with it, whichever of the two
    /// records the conflict (ADR-IMPACT.GRAPH-01, FRE-MODEL.MUTUAL-01).
    pub fn dependents(&self, key: &Key) -> Vec<(Key, RelKind)> {
        let mut out: BTreeSet<(Key, RelKind)> = self
            .incoming(key)
            .iter()
            .map(|i| (i.source.key.clone(), i.kind))
            .collect();
        if let Some(a) = self.get(key) {
            for r in &a.relationships {
                if r.kind == RelKind::ConflictsWith {
                    out.insert((r.target.key.clone(), r.kind));
                }
            }
        }
        out.remove(&(key.clone(), RelKind::ConflictsWith));
        out.into_iter().collect()
    }

    /// The artifacts an artifact depends on: the targets of its
    /// relationships, and those in conflict with it.
    pub fn dependencies(&self, key: &Key) -> Vec<(Key, RelKind)> {
        let mut out: BTreeSet<(Key, RelKind)> = BTreeSet::new();
        if let Some(a) = self.get(key) {
            for r in &a.relationships {
                out.insert((r.target.key.clone(), r.kind));
            }
        }
        for i in self.incoming(key) {
            if i.kind == RelKind::ConflictsWith {
                out.insert((i.source.key.clone(), i.kind));
            }
        }
        out.into_iter().collect()
    }

    /// The section that places an artifact.
    pub fn section_of(&self, key: &Key) -> Option<&Section> {
        self.placement.get(key).and_then(|n| self.sections.get(n))
    }

    /// What a section places, in its order.
    pub fn children(&self, section: &str) -> &[Placement] {
        self.children.get(section).map(Vec::as_slice).unwrap_or(&[])
    }

    /// The sections in document order, from the root section `index`, each
    /// with its depth. Sections that no section places follow, by name.
    pub fn sections_in_order(&self) -> Vec<(usize, &Section)> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        fn walk<'a>(
            state: &'a State,
            name: &str,
            depth: usize,
            seen: &mut BTreeSet<String>,
            out: &mut Vec<(usize, &'a Section)>,
        ) {
            if !seen.insert(name.to_string()) {
                return;
            }
            let Some(s) = state.sections.get(name) else {
                return;
            };
            out.push((depth, s));
            for p in state.children(name) {
                if let Placement::Section(child) = p {
                    walk(state, child, depth + 1, seen, out);
                }
            }
        }
        walk(self, "index", 0, &mut seen, &mut out);
        for name in self.sections.keys() {
            if !seen.contains(name) {
                walk(self, name, 1, &mut seen, &mut out);
            }
        }
        out
    }

    /// The artifacts in document order; those that no section places follow,
    /// by key.
    pub fn artifacts_in_order(&self) -> Vec<&Artifact> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for (_, s) in self.sections_in_order() {
            for p in self.children(&s.name) {
                if let Placement::Artifact(key) = p {
                    if let Some(a) = self.get(key) {
                        if seen.insert(key.clone()) {
                            out.push(a);
                        }
                    }
                }
            }
        }
        for (key, a) in &self.artifacts {
            if !seen.contains(key) {
                out.push(a);
            }
        }
        out
    }
}

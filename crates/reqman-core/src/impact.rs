//! The impact of a change: a breadth-first traversal from the artifacts it
//! alters to their dependents, with a shortest chain to each, and the code
//! that cites any of them (ADR-IMPACT.GRAPH-01, FDS-IMPACT.TRAVERSE-02).

// IMP-CORE.IMPACT-01: satisfy FDS-IMPACT.TRAVERSE-02 breadth-first traversal in order of depth then identifier, with the relationship that first reached each artifact, and the citations of those altered and reached

use crate::cite::Citation;
use crate::ident::Key;
use crate::model::RelKind;
use crate::state::State;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// An artifact that a change alters, or a dependent that it reaches.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Reached {
    pub id: String,
    pub title: String,
    /// 0 for an artifact that the change alters.
    pub depth: u32,
    /// The chain back to an altered artifact, as identifiers and the
    /// relationships between them, the reached artifact first.
    pub chain: Vec<String>,
    /// The citations of the artifact in the governed system's code, of any of
    /// its versions and also by a key that it had before a rename
    /// (HLR-IMPACT.SOURCE-01, FRE-IMPACT.CODEREACH-01).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub citations: Vec<Citation>,
}

/// The impact of altering `altered`, to `depth` steps (0 for no limit): these
/// first, then the dependents, by depth and then by identifier.
pub fn impact(state: &State, altered: &[Key], depth: u32, citations: &[Citation]) -> Vec<Reached> {
    let mut parent: BTreeMap<Key, Option<(Key, RelKind)>> = BTreeMap::new();
    let mut level: BTreeMap<Key, u32> = BTreeMap::new();
    let mut frontier: BTreeSet<Key> = BTreeSet::new();
    for k in altered {
        parent.insert(k.clone(), None);
        level.insert(k.clone(), 0);
        frontier.insert(k.clone());
    }
    let mut d = 0;
    while !frontier.is_empty() && (depth == 0 || d < depth) {
        let mut next = BTreeSet::new();
        for k in &frontier {
            for (dep, kind) in state.dependents(k) {
                if !parent.contains_key(&dep) {
                    parent.insert(dep.clone(), Some((k.clone(), kind)));
                    level.insert(dep.clone(), d + 1);
                    next.insert(dep);
                }
            }
        }
        frontier = next;
        d += 1;
    }
    let mut by_key: BTreeMap<Key, Vec<Citation>> = BTreeMap::new();
    for c in citations {
        by_key.entry(state.current(&c.cited.key)).or_default().push(c.clone());
    }
    let label = |k: &Key| {
        state
            .get(k)
            .map(|a| a.id.to_string())
            .unwrap_or_else(|| k.to_string())
    };
    let mut out: Vec<Reached> = level
        .iter()
        .map(|(k, d)| {
            let mut chain = vec![label(k)];
            let mut cur = k.clone();
            while let Some(Some((up, kind))) = parent.get(&cur) {
                chain.push(kind.outgoing_label().to_string());
                chain.push(label(up));
                cur = up.clone();
            }
            Reached {
                id: label(k),
                title: state.get(k).map(|a| a.title.clone()).unwrap_or_default(),
                depth: *d,
                chain,
                citations: by_key.remove(k).unwrap_or_default(),
            }
        })
        .collect();
    out.sort_by(|a, b| (a.depth, &a.id).cmp(&(b.depth, &b.id)));
    out
}

//! What a new artifact starts with: the place, the obligations and the
//! relationship that those of its type usually have.

// IMP-UI.STARTS-01: satisfy FDS-EDIT.PROPOSE-01 steps 1, 3 and 4; store.rs opens what is proposed as an unsaved edit

use crate::index::Index;
use reqman_api::{Artifact, Draft, DraftObligation, Link, Place, SectionInfo, Words};
use std::collections::{BTreeMap, HashMap};

/// A draft of a type, with what the artifacts of the type have in common.
pub fn blank(ix: &Index, prefix: &str, subid: &str) -> Draft {
    Draft {
        key: None,
        prefix: prefix.to_string(),
        subid: subid.to_string(),
        status: ix.spec.statuses.first().cloned().unwrap_or_default(),
        stereotype: ix.type_info(prefix).map(|t| t.stereotype.clone()).unwrap_or_default(),
        obligations: usual_obligations(ix, prefix),
        place: usual_place(ix, prefix, domain(subid)),
        ..Default::default()
    }
}

/// A draft that points at an artifact.
pub fn pointing(ix: &Index, prefix: &str, kind: &str, to: &Artifact) -> Draft {
    let subid = to.key.split_once('-').map(|(_, s)| s).unwrap_or_default();
    // An artifact usually takes the name of the one that it answers, if
    // that name is free.
    let subid = match ix.find(&format!("{prefix}-{subid}")) {
        Some(_) => format!("{}.", to.domain),
        None => subid.to_string(),
    };
    Draft {
        relationships: vec![Link { kind: kind.to_string(), to: to.key.clone(), id: to.id.clone() }],
        ..blank(ix, prefix, &subid)
    }
}

/// The domain that a SUBID names.
pub fn domain(subid: &str) -> &str {
    subid.split('.').next().unwrap_or_default().trim()
}

fn most<T: Ord + Clone>(items: impl Iterator<Item = T>) -> Option<T> {
    let mut counts: BTreeMap<T, usize> = BTreeMap::new();
    items.for_each(|i| *counts.entry(i).or_default() += 1);
    let top = counts.values().copied().max()?;
    counts.into_iter().find(|(_, n)| *n == top).map(|(i, _)| i)
}

/// The obligations that most artifacts of a type declare for a type.
pub fn usual_obligations(ix: &Index, prefix: &str) -> Vec<DraftObligation> {
    let declared = ix.spec.artifacts.iter().filter(|a| a.prefix == prefix && a.status != "deprecated").map(|a| {
        let of_types = a.obligations.iter().filter(|o| o.of_type);
        of_types.map(|o| (o.kind.clone(), o.target.clone())).collect::<Vec<_>>()
    });
    most(declared)
        .unwrap_or_default()
        .into_iter()
        .map(|(kind, target)| DraftObligation { kind, target, of_type: true, note: Words::default() })
        .collect()
}

/// The kind of relationship that artifacts of a type start from most.
pub fn usual_kind(ix: &Index, prefix: &str) -> Option<String> {
    most(ix.spec.artifacts.iter().filter(|a| a.prefix == prefix).flat_map(|a| a.links.iter().map(|l| l.kind.clone())))
}

/// How two artifacts are joined, as those of their types usually are: the one
/// that points, the kind, and the one that it points at. The first points at
/// the second where the specification gives no example.
pub fn usual_link<'a>(ix: &Index, a: &'a Artifact, b: &'a Artifact) -> (&'a Artifact, String, &'a Artifact) {
    let kinds = |from: &Artifact, to: &Artifact| {
        let links = ix.spec.artifacts.iter().filter(|x| x.prefix == from.prefix).flat_map(|x| &x.links);
        let kinds: Vec<String> =
            links.filter(|l| l.to.split('-').next() == Some(&to.prefix)).map(|l| l.kind.clone()).collect();
        (kinds.len(), most(kinds.into_iter()))
    };
    let (there, back) = (kinds(a, b), kinds(b, a));
    let (from, kind, to) = if back.0 > there.0 { (b, back.1, a) } else { (a, there.1, b) };
    let first = || ix.spec.kinds.first().map(|k| k.name.clone()).unwrap_or_default();
    (from, kind.or_else(|| usual_kind(ix, &from.prefix)).unwrap_or_else(first), to)
}

/// Puts first the artifacts that a relationship of a kind is likely to lead
/// to, from an artifact of a type and a domain: those of the types that it
/// usually leads to, and among them those of the domain.
pub fn likely(ix: &Index, prefix: &str, kind: &str, domain: &str, mut found: Vec<usize>) -> Vec<usize> {
    let mut types: HashMap<&str, usize> = HashMap::new();
    for a in ix.spec.artifacts.iter().filter(|a| a.prefix == prefix) {
        a.links
            .iter()
            .filter(|l| l.kind == kind)
            .filter_map(|l| l.to.split('-').next())
            .for_each(|t| *types.entry(t).or_default() += 1);
    }
    let total: usize = types.values().sum();
    let usual = |t: &str| types.get(t).is_some_and(|n| n * 20 >= total);
    found.sort_by_key(|&i| {
        let a = ix.artifact(i);
        (!usual(&a.prefix), a.domain != domain)
    });
    found
}

/// Where an artifact of a type and a domain goes: after the last one of
/// both, or else at the end of the section where the last one of its type
/// is.
pub fn usual_place(ix: &Index, prefix: &str, domain: &str) -> Option<Place> {
    let of_type = || ix.spec.artifacts.iter().rev().filter(|a| a.prefix == prefix);
    if let Some(a) = of_type().find(|a| a.domain == domain) {
        return Some(Place::After(a.key.clone()));
    }
    let open = |s: &&SectionInfo| s.open;
    of_type()
        .find_map(|a| ix.section(&a.section).filter(open))
        .or_else(|| ix.spec.sections.iter().rev().find(open))
        .map(|s| Place::In(s.name.clone()))
}

/// What usually points at the artifacts of a type: the types and the kinds,
/// the most frequent first.
pub fn usual_sources(ix: &Index, prefix: &str) -> Vec<(String, String)> {
    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for a in &ix.spec.artifacts {
        for l in a.links.iter().filter(|l| l.to.split('-').next() == Some(prefix) && l.kind != "trace") {
            *counts.entry((a.prefix.clone(), l.kind.clone())).or_default() += 1;
        }
    }
    let total: usize = counts.values().sum();
    let mut out: Vec<((String, String), usize)> = counts.into_iter().filter(|(_, n)| n * 25 >= total).collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out.into_iter().map(|(p, _)| p).take(6).collect()
}

#[cfg(test)]
mod tests {
    // IMP-TEST.STARTS-01: satisfy TC-EDIT.PROPOSE-01 partial: steps 1, 3 and 4

    use super::*;
    use crate::index::tests::sample;

    #[test]
    fn a_draft_starts_as_those_of_its_type() {
        let ix = sample();
        let d = blank(&ix, "NEED", "POWER.");
        assert_eq!(d.place, Some(Place::After("NEED-POWER.STOP".into())));
        assert_eq!(usual_kind(&ix, "TEST").as_deref(), Some("verify"));
        assert_eq!(usual_kind(&ix, "IDEA"), None);
        assert_eq!(
            usual_sources(&ix, "NEED"),
            [("DES".into(), "satisfy".into()), ("TEST".to_string(), "verify".to_string())]
        );
        assert_eq!(usual_place(&ix, "IDEA", "POWER"), None);
    }

    #[test]
    fn two_artifacts_are_joined_as_their_types_usually_are() {
        let ix = sample();
        let (need, design) = (ix.get("NEED-POWER.STOP").unwrap(), ix.get("DES-POWER.CELL").unwrap());
        for (a, b) in [(need, design), (design, need)] {
            let (from, kind, to) = usual_link(&ix, a, b);
            assert_eq!(
                (from.key.as_str(), kind.as_str(), to.key.as_str()),
                ("DES-POWER.CELL", "satisfy", "NEED-POWER.STOP")
            );
        }
        // Without an example, the first points at the second.
        assert_eq!(usual_link(&ix, need, need).0.key, need.key);
    }

    #[test]
    fn the_likely_targets_come_first() {
        let ix = sample();
        let all = || (0..ix.spec.artifacts.len()).collect::<Vec<_>>();
        let first = |domain: &str| ix.artifact(likely(&ix, "DES", "satisfy", domain, all())[0]).key.clone();
        assert_eq!(first("POWER"), "NEED-POWER.START");
        // Nothing tells one from another: they keep their order.
        assert_eq!(likely(&ix, "IDEA", "satisfy", "", all()), all());
    }

    #[test]
    fn a_draft_takes_the_name_of_what_it_points_at() {
        let ix = sample();
        let need = ix.get("NEED-POWER.STOP").unwrap();
        let d = pointing(&ix, "DES", "satisfy", need);
        assert_eq!((d.prefix.as_str(), d.subid.as_str()), ("DES", "POWER.STOP"));
        assert_eq!(d.relationships[0].id, "NEED-POWER.STOP-01");
        // That name is taken.
        let d = pointing(&ix, "TEST", "verify", ix.get("NEED-POWER.START").unwrap());
        assert_eq!(d.subid, "POWER.");
    }
}

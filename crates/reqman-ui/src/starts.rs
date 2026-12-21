//! What a new artifact starts with: the place, the obligations and the
//! relationship that those of its type usually have; and the places of the
//! document to choose from.

// IMP-UI.STARTS-01: satisfy FDS-EDIT.PROPOSE-02 steps 1 and 3 to 5; store.rs opens what is proposed as an unsaved edit

use crate::index::Index;
use reqman_api::{Artifact, Draft, DraftObligation, Link, Place, Words};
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
/// is. Where there is none of its type, only the author knows.
pub fn usual_place(ix: &Index, prefix: &str, domain: &str) -> Option<Place> {
    let of_type = || ix.spec.artifacts.iter().rev().filter(|a| a.prefix == prefix);
    if let Some(a) = of_type().find(|a| a.domain == domain) {
        return Some(Place::After(a.key.clone()));
    }
    of_type().find_map(|a| ix.section(&a.section)).map(|s| Place::In(s.name.clone()))
}

/// A draft that goes to the end of a section. It has the type and the domain
/// of most artifacts there; the type of most around it if it has none, and
/// the first type if they have none either.
pub fn within(ix: &Index, section: &str) -> Draft {
    let own = ix.section(section).into_iter().flat_map(|s| &s.artifacts).filter_map(|k| ix.get(k));
    let (own, path) = (own.collect::<Vec<_>>(), ix.section_path(section));
    let around = || path.iter().rev().find_map(|s| most(ix.below(&s.name).map(|a| a.prefix.clone())));
    let first = || ix.spec.types.first().map(|t| t.prefix.clone());
    let prefix = most(own.iter().map(|a| a.prefix.clone())).or_else(around).or_else(first).unwrap_or_default();
    let domain = most(own.iter().map(|a| a.domain.clone())).map(|d| d + ".").unwrap_or_default();
    Draft { place: Some(Place::In(section.to_string())), ..blank(ix, &prefix, &domain) }
}

/// The section that a place lies in.
pub fn section_of(ix: &Index, place: &Place) -> Option<String> {
    match place {
        Place::Before(k) | Place::After(k) => ix.get(k).map(|a| a.section.clone()),
        Place::In(s) => ix.section(s).map(|s| s.name.clone()),
    }
}

/// The places in a section beside its artifacts, in the order of the
/// document: for a new artifact, or for one that moves, without those where
/// it stands already.
pub fn beside(ix: &Index, section: &str, moving: Option<&str>) -> Vec<Place> {
    let keys = ix.section(section).map(|s| s.artifacts.as_slice()).unwrap_or_default();
    let mut others = keys.iter().filter(|k| moving != Some(k.as_str())).peekable();
    let first = others.peek().map(|k| Place::Before(k.to_string()));
    let places = first.into_iter().chain(others.map(|k| Place::After(k.clone())));
    places.filter(|to| moving.is_none_or(|k| moves(ix, k, to))).collect()
}

/// Whether an artifact would stand elsewhere among the others at a place. The
/// end of its own section is one, since words may follow the last artifact.
pub fn moves(ix: &Index, key: &str, to: &Place) -> bool {
    let (other, step) = match to {
        Place::Before(k) => (k, 1),
        Place::After(k) => (k, -1),
        Place::In(_) => return true,
    };
    let keys = ix.get(key).and_then(|a| ix.section(&a.section)).map(|s| s.artifacts.as_slice()).unwrap_or_default();
    let at = |k: &str| keys.iter().position(|x| x == k).map(|i| i as isize);
    match (at(key), at(other)) {
        (Some(here), Some(there)) => there != here && there != here + step,
        _ => true,
    }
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
    // IMP-TEST.STARTS-01: satisfy TC-EDIT.PROPOSE-02 partial: steps 1, 3, 4 and 6; that a place stays which the author chose has no automatic test yet
    // IMP-TEST.OFFERED-01: satisfy TC-EDIT.PLACE-01 partial: steps 2 to 4, for what the page offers and proposes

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
        assert_eq!(usual_place(&ix, "NEED", "COLD"), Some(Place::In("need-heat".into())));
        // None of its type is anywhere: no place is as good as another.
        assert_eq!(usual_place(&ix, "IDEA", "POWER"), None);
        assert!(usual_obligations(&ix, "IDEA").is_empty());
    }

    #[test]
    fn a_section_says_what_a_draft_in_it_is() {
        let ix = sample();
        let starts = |section: &str| {
            let d = within(&ix, section);
            assert_eq!(d.place, Some(Place::In(section.into())));
            (d.prefix, d.subid)
        };
        assert_eq!(starts("need-power"), ("NEED".into(), "POWER.".into()));
        // From the sections beside it, or below it.
        assert_eq!(starts("need-more"), ("NEED".into(), String::new()));
        assert_eq!(starts("needs"), ("NEED".into(), String::new()));
        // From nowhere: the first type, which is where a specification starts.
        assert_eq!(starts("tests"), ("NEED".into(), String::new()));
    }

    #[test]
    fn a_section_offers_the_places_between_its_artifacts() {
        let ix = sample();
        let (before, after) = (|k: &str| Place::Before(k.into()), |k: &str| Place::After(k.into()));
        let all = [before("NEED-POWER.START"), after("NEED-POWER.START"), after("NEED-POWER.STOP")];
        assert_eq!(beside(&ix, "need-power", None), all);
        assert!(all.iter().all(|p| section_of(&ix, p).as_deref() == Some("need-power")));
        // One that moves is no neighbour of itself, and is not offered where it
        // stands.
        assert_eq!(beside(&ix, "need-power", Some("NEED-POWER.START")), all[2..]);
        assert_eq!(beside(&ix, "need-power", Some("NEED-POWER.STOP")), all[..1]);
        assert_eq!(beside(&ix, "need-power", Some("NEED-HEAT.LIMIT")), all);
        assert!(beside(&ix, "tests", None).is_empty());
        assert_eq!(section_of(&ix, &Place::In("tests".into())).as_deref(), Some("tests"));
        assert_eq!(section_of(&ix, &after("GONE-X")), None);
    }

    #[test]
    fn an_artifact_moves_only_where_the_order_changes() {
        let ix = sample();
        let (before, after) = (|k: &str| Place::Before(k.into()), |k: &str| Place::After(k.into()));
        let (start, stop) = ("NEED-POWER.START", "NEED-POWER.STOP");
        for to in [before(start), after(start), before(stop)] {
            assert!(!moves(&ix, start, &to), "{to:?}");
        }
        assert!(!moves(&ix, stop, &after(start)));
        for to in [after(stop), before("NEED-HEAT.LIMIT"), after("DES-POWER.CELL"), Place::In("need-power".into())] {
            assert!(moves(&ix, start, &to), "{to:?}");
        }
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

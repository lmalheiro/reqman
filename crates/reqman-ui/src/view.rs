//! What a graph shows: the artifacts of its scope that the filters let
//! through, and the relationships between them (FDS-VIEW.DRAW-01, step 1).

// IMP-UI.SELECT-01: satisfy FDS-VIEW.DRAW-01 partial: step 1, the filters of types, kinds and marks, the focus up, down or both, and the graph of domains

use crate::index::Index;
use crate::marks::Mark;
use crate::route::{Around, Direction, Scope};
use std::collections::{BTreeMap, BTreeSet};

/// What the user hides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    /// The prefixes of the types hidden.
    pub types: BTreeSet<String>,
    /// The kinds of relationships hidden, which lead nowhere then.
    pub kinds: BTreeSet<String>,
    /// Only the artifacts that carry this mark, if one is chosen.
    pub mark: Option<Mark>,
}

/// The artifacts and the relationships that a graph shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    /// In document order.
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    /// How many artifacts of each type the scope holds, whether or not their
    /// type is hidden, in the order of the types. Those of a type that is
    /// not declared come last.
    pub types: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub artifact: usize,
    /// How many artifacts its relationships lead to that the view lacks.
    pub more: usize,
    /// Whether it belongs to the scope, rather than having been added from
    /// another artifact.
    pub own: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    /// Positions in `View::nodes`.
    pub from: usize,
    pub to: usize,
    /// The source and the position among its links.
    pub link: (usize, usize),
}

impl Filter {
    fn shows_type(&self, ix: &Index, i: usize) -> bool {
        !self.types.contains(&ix.artifact(i).prefix)
    }

    fn shows_kind(&self, kind: &str) -> bool {
        !self.kinds.contains(kind)
    }

    pub fn is_empty(&self) -> bool {
        *self == Filter::default()
    }

    /// Shows the artifacts of the type of `prefix` and hides those of every
    /// other type of `all`; the kinds and the mark stay as they are.
    pub fn alone(&mut self, prefix: &str, all: &[String]) {
        self.types = all.iter().filter(|p| *p != prefix).cloned().collect();
    }
}

/// The artifacts that an artifact's relationships lead to, up to those that
/// it points at, down to those that point at it, or both.
pub fn neighbours(ix: &Index, i: usize, direction: Direction, filter: &Filter) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    if direction != Direction::Down {
        out.extend(ix.artifact(i).links.iter().filter(|l| filter.shows_kind(&l.kind)).filter_map(|l| ix.find(&l.to)));
    }
    if direction != Direction::Up {
        let sources = ix.incoming(i).iter().filter(|&&(s, l)| filter.shows_kind(&ix.artifact(s).links[l].kind));
        out.extend(sources.map(|&(s, _)| s));
    }
    out.remove(&i);
    out.retain(|&n| filter.shows_type(ix, n));
    out
}

/// The artifacts up the chain from one, down the chain from it, or both, as
/// far as the depth.
fn chain(ix: &Index, around: &Around, filter: &Filter) -> BTreeSet<usize> {
    let Some(start) = ix.find(&around.key) else {
        return BTreeSet::new();
    };
    let ways = match around.direction {
        Direction::Both => vec![Direction::Up, Direction::Down],
        one => vec![one],
    };
    let mut out = BTreeSet::from([start]);
    for way in ways {
        let mut seen = BTreeSet::from([start]);
        let mut edge = seen.clone();
        for _ in 0..around.depth {
            edge = edge.iter().flat_map(|&i| neighbours(ix, i, way, filter)).filter(|&n| seen.insert(n)).collect();
        }
        out.extend(seen);
    }
    out
}

/// What a scope other than that of the domains shows. `expanded` names
/// artifacts whose neighbours are added to it.
pub fn select(ix: &Index, scope: &Scope, filter: &Filter, expanded: &BTreeSet<String>) -> View {
    let (held, focus): (BTreeSet<usize>, Option<usize>) = match scope {
        Scope::Domains => Default::default(),
        Scope::Domain(d) => {
            (ix.domain(d).map(|d| ix.domains[d].artifacts.iter().copied().collect()).unwrap_or_default(), None)
        }
        Scope::Around(a) => (chain(ix, a, filter), ix.find(&a.key)),
        Scope::Everything => ((0..ix.spec.artifacts.len()).collect(), None),
    };
    let carries = |i: usize| filter.mark.as_ref().is_none_or(|m| ix.marked(i, m)) || focus == Some(i);
    let mut types = vec![0; ix.spec.types.len() + 1];
    let count = |i: &usize, types: &mut Vec<usize>| {
        let at = ix.type_at(&ix.artifact(*i).prefix).unwrap_or(ix.spec.types.len());
        types[at] += 1;
    };
    match scope {
        // A hidden type also hides what lies beyond its artifacts, so its
        // count needs the walk without it.
        Scope::Around(a) if !filter.types.is_empty() => {
            let all = Filter { types: BTreeSet::new(), ..filter.clone() };
            chain(ix, a, &all).iter().filter(|&&i| carries(i)).for_each(|i| count(i, &mut types));
        }
        _ => held.iter().filter(|&&i| carries(i)).for_each(|i| count(i, &mut types)),
    }
    let own: BTreeSet<usize> =
        held.into_iter().filter(|&i| carries(i) && (filter.shows_type(ix, i) || focus == Some(i))).collect();
    let mut shown = own.clone();
    // An artifact may have been added by another that was added before it.
    let mut left: Vec<usize> = expanded.iter().filter_map(|k| ix.find(k)).collect();
    while let Some(at) = left.iter().position(|i| shown.contains(i)) {
        shown.extend(neighbours(ix, left.swap_remove(at), Direction::Both, filter));
    }

    let at: BTreeMap<usize, usize> = shown.iter().enumerate().map(|(n, &i)| (i, n)).collect();
    let edges = shown
        .iter()
        .flat_map(|&i| ix.artifact(i).links.iter().enumerate().map(move |(l, link)| (i, l, link)))
        .filter(|(i, _, link)| filter.shows_kind(&link.kind) && ix.find(&link.to) != Some(*i))
        .filter_map(|(i, l, link)| Some(Edge { from: at[&i], to: *at.get(&ix.find(&link.to)?)?, link: (i, l) }))
        .collect();
    let nodes = shown
        .iter()
        .map(|&i| Node {
            artifact: i,
            more: neighbours(ix, i, Direction::Both, filter).difference(&shown).count(),
            own: own.contains(&i),
        })
        .collect();
    View { nodes, edges, types }
}

/// The graph of domains: for each, its artifacts of each type, and between
/// two, how many relationships of each kind join them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Domains {
    /// For each domain of the index, the number of its artifacts of each
    /// type that is shown.
    pub nodes: Vec<Vec<usize>>,
    pub edges: Vec<Between>,
    /// The number of artifacts of each type, as in `View::types`.
    pub types: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Between {
    pub a: usize,
    pub b: usize,
    /// The relationships, as sources and positions among their links.
    pub links: Vec<(usize, usize)>,
}

pub fn domains(ix: &Index, filter: &Filter) -> Domains {
    let mut out = Domains {
        nodes: vec![vec![0; ix.spec.types.len() + 1]; ix.domains.len()],
        types: vec![0; ix.spec.types.len() + 1],
        ..Default::default()
    };
    let mut home = vec![0; ix.spec.artifacts.len()];
    for (d, domain) in ix.domains.iter().enumerate() {
        for &i in &domain.artifacts {
            home[i] = d;
        }
    }
    let carries = |i: usize| filter.mark.as_ref().is_none_or(|m| ix.marked(i, m));
    let mut between: BTreeMap<(usize, usize), Vec<(usize, usize)>> = BTreeMap::new();
    for (i, a) in ix.spec.artifacts.iter().enumerate().filter(|(i, _)| carries(*i)) {
        let t = ix.type_at(&a.prefix).unwrap_or(ix.spec.types.len());
        out.types[t] += 1;
        if !filter.shows_type(ix, i) {
            continue;
        }
        out.nodes[home[i]][t] += 1;
        for (l, link) in a.links.iter().enumerate().filter(|(_, l)| filter.shows_kind(&l.kind)) {
            let Some(to) = ix.find(&link.to) else { continue };
            if home[i] != home[to] && filter.shows_type(ix, to) && carries(to) {
                let pair = (home[i].min(home[to]), home[i].max(home[to]));
                between.entry(pair).or_default().push((i, l));
            }
        }
    }
    out.edges = between.into_iter().map(|((a, b), links)| Between { a, b, links }).collect();
    out
}

#[cfg(test)]
mod tests {
    // IMP-TEST.FILTER-01: satisfy TC-VIEW.FILTER-03 partial: steps 1 and 5, and one mark of step 4, on what the graph is to show

    use super::*;
    use crate::index::tests::sample;

    fn keys(ix: &Index, v: &View) -> Vec<String> {
        v.nodes.iter().map(|n| ix.artifact(n.artifact).key.clone()).collect()
    }

    fn around(key: &str, depth: u32, direction: Direction) -> Scope {
        Scope::Around(Around { key: key.into(), depth, direction })
    }

    #[test]
    fn a_domain_shows_its_artifacts_and_counts_what_leads_out() {
        let ix = sample();
        let v = select(&ix, &Scope::Domain("POWER".into()), &Filter::default(), &BTreeSet::new());
        assert_eq!(keys(&ix, &v), ["NEED-POWER.START", "NEED-POWER.STOP", "DES-POWER.CELL", "TEST-POWER.START"]);
        assert_eq!(v.edges.len(), 3);
        assert_eq!(v.nodes.iter().map(|n| n.more).collect::<Vec<_>>(), [1, 0, 1, 0]);
        assert_eq!(v.types, [2, 1, 1, 0]);
        let expanded = BTreeSet::from(["DES-POWER.CELL".to_string(), "NEED-HEAT.LIMIT".to_string()]);
        let v = select(&ix, &Scope::Domain("POWER".into()), &Filter::default(), &expanded);
        assert_eq!(v.nodes.len(), 6);
        assert_eq!(v.nodes.iter().filter(|n| !n.own).count(), 2);
    }

    #[test]
    fn a_focus_follows_the_chain_up_or_down() {
        let ix = sample();
        let none = Filter::default();
        let show = |s: Scope, f: &Filter| keys(&ix, &select(&ix, &s, f, &BTreeSet::new()));
        assert_eq!(
            show(around("DES-POWER.CELL", 1, Direction::Up), &none),
            ["NEED-POWER.START", "NEED-HEAT.LIMIT", "DES-POWER.CELL"]
        );
        assert_eq!(show(around("DES-POWER.CELL", 1, Direction::Down), &none), ["DES-POWER.CELL", "TEST-POWER.START"]);
        // Both chains, but not the other artifacts below those above it.
        assert_eq!(
            show(around("DES-POWER.CELL", 2, Direction::Both), &none),
            ["NEED-POWER.START", "NEED-HEAT.LIMIT", "DES-POWER.CELL", "TEST-POWER.START"]
        );
        assert_eq!(show(around("NEED-GONE.X", 2, Direction::Both), &none), [""; 0]);
        let filter = Filter { types: ["NEED".to_string()].into(), ..Default::default() };
        let v = select(&ix, &around("NEED-POWER.START", 1, Direction::Both), &filter, &BTreeSet::new());
        assert_eq!(keys(&ix, &v), ["NEED-POWER.START", "DES-POWER.CELL", "TEST-POWER.START"], "the focus stays");
        assert_eq!(v.types, [2, 1, 1, 0]);
    }

    #[test]
    fn filters_hide_types_kinds_and_what_lacks_a_mark() {
        let ix = sample();
        let show = |f: Filter| select(&ix, &Scope::Everything, &f, &BTreeSet::new());
        let v = show(Filter { types: ["TEST".to_string()].into(), kinds: ["trace".to_string()].into(), mark: None });
        assert_eq!((v.nodes.len(), v.edges.len()), (5, 3));
        assert_eq!(v.types, [3, 2, 1, 0]);
        let v = show(Filter { mark: Some(Mark::Unmet), ..Default::default() });
        assert_eq!(keys(&ix, &v), ["NEED-POWER.STOP"]);
    }

    // IMP-TEST.ONETYPE-01: satisfy TC-VIEW.FILTER-03 partial: step 2, on what the graph is to show
    #[test]
    fn one_type_alone_hides_every_other_and_keeps_the_kinds() {
        let ix = sample();
        let all: Vec<String> = ["NEED", "DES", "TEST"].map(String::from).into();
        let mut f = Filter { types: ["TEST".to_string()].into(), kinds: ["trace".to_string()].into(), mark: None };
        f.alone("TEST", &all);
        assert_eq!(
            f.types,
            ["NEED".to_string(), "DES".to_string()].into(),
            "the type alone shows, though hidden before"
        );
        assert_eq!(f.kinds, ["trace".to_string()].into());
        let v = select(&ix, &Scope::Everything, &f, &BTreeSet::new());
        assert!(v.nodes.iter().all(|n| ix.artifact(n.artifact).prefix == "TEST"));
        assert_eq!(v.nodes.len(), 1);
        let before = f.clone();
        f.alone("TEST", &all);
        assert_eq!(f, before, "asked again, it stays alone");
    }

    #[test]
    fn domains_gather_their_artifacts_and_links() {
        let ix = sample();
        let d = domains(&ix, &Filter::default());
        assert_eq!(d.nodes, [vec![1, 1, 0, 0], vec![2, 1, 1, 0]]);
        assert_eq!(d.edges.len(), 1);
        assert_eq!(d.edges[0].links, [(2, 0), (3, 1)]);
        let d =
            domains(&ix, &Filter { kinds: ["trace".to_string(), "satisfy".to_string()].into(), ..Default::default() });
        assert!(d.edges.is_empty());
    }
}

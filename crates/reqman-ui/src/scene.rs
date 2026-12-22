//! The geometry of a graph: where its nodes lie, how its edges run, and what
//! lies at a point (SDS-VIEW.SCENE-01). Drawing it is the page's part.

// IMP-UI.SCENE-01: satisfy SDS-VIEW.SCENE-01 partial: the layout, the marks, the levels of detail and the search for what lies at a point; drawn on a 2D canvas, not yet through WebGL2 with a font atlas

use crate::index::Index;
use crate::view::{Domains, View};
use reqman_layout::{
    Cubic, Edge as LayoutEdge, Node as LayoutNode, Point, Size, Spacing, layered, pack, point_at, ring,
};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    /// The domains' frames, where the scene shows them all.
    pub frames: Vec<Frame>,
    pub width: f64,
    pub height: f64,
    at: HashMap<String, usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// A position in the index's artifacts.
    Artifact(usize),
    /// A position in the index's domains.
    Domain(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub what: What,
    /// The artifact's key, or the domain's name.
    pub key: String,
    /// Its centre.
    pub at: Point,
    pub size: Size,
    /// How many artifacts it leads to that the scene lacks.
    pub more: usize,
    pub own: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    /// The position of its kind, or none between two domains.
    pub kind: Option<usize>,
    /// The relationships it stands for, as sources and positions among their
    /// links.
    pub links: Vec<(usize, usize)>,
    pub path: Vec<Cubic>,
    /// Whether it carries the label of those that share its arrow-head.
    pub labelled: bool,
    /// Whether it joins two frames: it shows with its ends only.
    pub across: bool,
    /// Where the number of its relationships goes, between two domains.
    pub number: Point,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub domain: usize,
    /// Its top left corner.
    pub at: Point,
    pub size: Size,
}

/// The fonts whose widths a layout asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Font {
    Id,
    Title,
    Status,
}

pub type Measure<'a> = &'a dyn Fn(&str, Font) -> f64;

/// The height of an artifact's card, and the room around its words.
pub const CARD: f64 = 52.0;
pub const INSET: f64 = 14.0;
/// The bounds of a card's width. A title within the limit of 36 characters
/// fits the widest, unless its letters are all wide ones.
const NARROW: f64 = 184.0;
const WIDE: f64 = 280.0;
/// The head of a card (`Head`): the room right of what it holds, the room
/// before the status, the radius of the sign of the coverage, and the room
/// between the status and the sign.
pub const EDGE: f64 = 10.0;
const APART: f64 = 8.0;
pub const SIGN: f64 = 4.0;
pub const BETWEEN: f64 = 6.0;

pub const DOMAIN: Size = Size { w: 226.0, h: 84.0 };
/// The room in a frame around its artifacts, and above them for its name,
/// which must be legible from afar.
const FRAME: f64 = 26.0;
pub const FRAME_HEAD: f64 = 124.0;

impl Scene {
    fn new(nodes: Vec<Node>, edges: Vec<Edge>, frames: Vec<Frame>, width: f64, height: f64) -> Scene {
        Scene {
            at: nodes.iter().enumerate().map(|(i, n)| (n.key.clone(), i)).collect(),
            nodes,
            edges,
            frames,
            width,
            height,
        }
    }

    /// Lays out the artifacts of a view. What was in `before` keeps its
    /// order, so that a reader finds it again.
    pub fn artifacts(ix: &Index, view: &View, before: &Scene, aspect: f64, measure: Measure) -> Scene {
        let size = card(ix, view.nodes.iter().map(|n| n.artifact), measure);
        let spacing = Spacing { aspect, ..Spacing::default() };
        let nodes = layout_nodes(ix, view, size);
        let mut edges = scene_edges(ix, view);
        let given: Vec<LayoutEdge> = edges.iter().map(|e| layout_edge(ix, e)).collect();
        let previous: Vec<Option<f64>> = view
            .nodes
            .iter()
            .map(|n| before.node(&ix.artifact(n.artifact).key).map(|i| before.nodes[i].at.y))
            .collect();
        let layout = layered(&nodes, &given, &previous, &spacing);
        for (e, path) in edges.iter_mut().zip(layout.edges) {
            e.path = path;
        }
        label(&mut edges);
        let nodes = view
            .nodes
            .iter()
            .zip(&layout.nodes)
            .map(|(n, &at)| Node {
                what: What::Artifact(n.artifact),
                key: ix.artifact(n.artifact).key.clone(),
                at,
                size,
                more: n.more,
                own: n.own,
            })
            .collect();
        Scene::new(nodes, edges, Vec::new(), layout.width, layout.height)
    }

    /// Lays out the artifacts of a view as a map: each domain in a frame of
    /// its own.
    pub fn map(ix: &Index, view: &View, aspect: f64, measure: Measure) -> Scene {
        let size = card(ix, view.nodes.iter().map(|n| n.artifact), measure);
        let sizes = layout_nodes(ix, view, size);
        let mut edges = scene_edges(ix, view);
        let mut members: Vec<Vec<usize>> = vec![Vec::new(); ix.domains.len()];
        for (n, node) in view.nodes.iter().enumerate() {
            if let Some(d) = ix.domain(&ix.artifact(node.artifact).domain) {
                members[d].push(n);
            }
        }
        let spacing = Spacing { aspect: 1.2, ..Spacing::default() };
        let mut at = vec![Point::default(); view.nodes.len()];
        let mut place = vec![(0, 0); view.nodes.len()];
        let mut laid = Vec::new();
        for (d, nodes) in members.iter().enumerate().filter(|(_, m)| !m.is_empty()) {
            for (i, &n) in nodes.iter().enumerate() {
                place[n] = (d, i);
            }
            let own: Vec<usize> = (0..edges.len())
                .filter(|&e| {
                    place[edges[e].from].0 == d && is_member(nodes, edges[e].from) && is_member(nodes, edges[e].to)
                })
                .collect();
            let given: Vec<LayoutEdge> = own
                .iter()
                .map(|&e| LayoutEdge {
                    from: place[edges[e].from].1,
                    to: place[edges[e].to].1,
                    ..layout_edge(ix, &edges[e])
                })
                .collect();
            let sizes: Vec<LayoutNode> = nodes.iter().map(|&n| sizes[n]).collect();
            laid.push((d, own, layered(&sizes, &given, &[], &spacing)));
        }
        let name = |d: usize| measure(&ix.domains[d].name, Font::Title) * 2.4;
        let boxes: Vec<Size> = laid
            .iter()
            .map(|(d, _, l)| Size { w: l.width.max(name(*d)) + 2.0 * FRAME, h: l.height + FRAME + FRAME_HEAD })
            .collect();
        let placed = pack(&boxes, 48.0, aspect);
        let mut frames = Vec::new();
        let mut within = HashSet::new();
        for (((d, own, mut layout), &(x, y)), &size) in laid.into_iter().zip(&placed.at).zip(&boxes) {
            layout.shift(x + FRAME, y + FRAME_HEAD);
            for (&n, &p) in members[d].iter().zip(&layout.nodes) {
                at[n] = p;
            }
            for (&e, path) in own.iter().zip(layout.edges) {
                edges[e].path = path;
                within.insert(e);
            }
            frames.push(Frame { domain: d, at: Point::new(x, y), size });
        }
        for (_, edge) in edges.iter_mut().enumerate().filter(|(e, _)| !within.contains(e)) {
            edge.across = true;
            edge.path = vec![across(at[edge.from], at[edge.to], size)];
        }
        label(&mut edges);
        let nodes = view
            .nodes
            .iter()
            .zip(&at)
            .map(|(n, &at)| Node {
                what: What::Artifact(n.artifact),
                key: ix.artifact(n.artifact).key.clone(),
                at,
                size,
                more: n.more,
                own: true,
            })
            .collect();
        Scene::new(nodes, edges, frames, placed.width, placed.height)
    }

    /// Lays out the domains around the links between them.
    pub fn domains(ix: &Index, domains: &Domains, aspect: f64) -> Scene {
        let links: Vec<(usize, usize, f64)> = domains.edges.iter().map(|e| (e.a, e.b, e.links.len() as f64)).collect();
        let at = ring(domains.nodes.len(), &links, DOMAIN, 30.0, aspect);
        let (mut left, mut top, mut right, mut bottom) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for p in &at {
            left = left.min(p.x - DOMAIN.w / 2.0);
            right = right.max(p.x + DOMAIN.w / 2.0);
            top = top.min(p.y - DOMAIN.h / 2.0);
            bottom = bottom.max(p.y + DOMAIN.h / 2.0);
        }
        if at.is_empty() {
            return Scene::default();
        }
        let nodes: Vec<Node> = at
            .iter()
            .enumerate()
            .map(|(d, p)| Node {
                what: What::Domain(d),
                key: ix.domains[d].name.clone(),
                at: Point::new(p.x - left, p.y - top),
                size: DOMAIN,
                more: 0,
                own: true,
            })
            .collect();
        let places: Vec<Point> = nodes.iter().map(|n| n.at).collect();
        let joined: Vec<(usize, usize, usize)> = domains.edges.iter().map(|e| (e.a, e.b, e.links.len())).collect();
        let curves = chords(&places, &joined, Size { w: right - left, h: bottom - top });
        let numbers = numbers(&places, &joined, &curves);
        let edges = domains
            .edges
            .iter()
            .zip(curves.iter().zip(numbers))
            .map(|(e, (&curve, number))| Edge {
                from: e.a,
                to: e.b,
                kind: None,
                links: e.links.clone(),
                path: vec![curve],
                labelled: true,
                across: false,
                number,
            })
            .collect();
        Scene::new(nodes, edges, Vec::new(), right - left, bottom - top)
    }

    /// The node of an artifact's key or a domain's name.
    pub fn node(&self, key: &str) -> Option<usize> {
        self.at.get(key).copied()
    }

    /// The node at a point.
    pub fn node_at(&self, p: Point) -> Option<usize> {
        self.nodes
            .iter()
            .rposition(|n| (p.x - n.at.x).abs() <= n.size.w / 2.0 && (p.y - n.at.y).abs() <= n.size.h / 2.0)
    }

    /// The frame whose head is at a point.
    pub fn frame_at(&self, p: Point) -> Option<usize> {
        self.frames.iter().position(|f| {
            (f.at.x..f.at.x + f.size.w).contains(&p.x) && (f.at.y..f.at.y + FRAME_HEAD - 10.0).contains(&p.y)
        })
    }

    /// The edge nearest to a point, no farther than `reach`.
    pub fn edge_at(&self, p: Point, reach: f64) -> Option<usize> {
        const STEPS: usize = 14;
        let mut best = (reach * reach, None);
        for (i, e) in self.edges.iter().enumerate().filter(|(_, e)| !e.across) {
            for c in &e.path {
                // A cubic lies within the box of its four points.
                let (mut lo, mut hi) = (c[0], c[0]);
                for q in &c[1..] {
                    lo = Point::new(lo.x.min(q.x), lo.y.min(q.y));
                    hi = Point::new(hi.x.max(q.x), hi.y.max(q.y));
                }
                if p.x < lo.x - reach || p.x > hi.x + reach || p.y < lo.y - reach || p.y > hi.y + reach {
                    continue;
                }
                let mut from = c[0];
                for s in 1..=STEPS {
                    let to = point_at(c, s as f64 / STEPS as f64);
                    let d = distance_squared(p, from, to);
                    if d < best.0 {
                        best = (d, Some(i));
                    }
                    from = to;
                }
            }
        }
        best.1
    }

    /// The nodes that an edge joins to this one.
    pub fn linked(&self, node: usize) -> HashSet<usize> {
        self.edges
            .iter()
            .filter_map(|e| match (e.from == node, e.to == node) {
                (true, _) => Some(e.to),
                (_, true) => Some(e.from),
                _ => None,
            })
            .collect()
    }

    /// The node that an arrow key leads to: the nearest one that way, one
    /// that an edge joins before another.
    pub fn step(&self, from: usize, way: Way) -> Option<usize> {
        let linked = self.linked(from);
        let a = self.nodes[from].at;
        let cost = |i: usize| -> Option<f64> {
            let b = self.nodes[i].at;
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let (along, aside, sideways) = match way {
                Way::Left => (-dx, dy.abs(), true),
                Way::Right => (dx, dy.abs(), true),
                Way::Up => (-dy, dx.abs(), false),
                Way::Down => (dy, dx.abs(), false),
            };
            if along < 1.0 {
                return None;
            }
            // Left and right follow the arrows. Up and down stay in a column.
            let far = if sideways { along + 1.5 * aside } else { along + 4.0 * aside };
            Some(if sideways && linked.contains(&i) { far * 0.3 } else { far })
        };
        (0..self.nodes.len())
            .filter(|&i| i != from)
            .filter_map(|i| cost(i).map(|c| (c, i)))
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .map(|(_, i)| i)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Left,
    Right,
    Up,
    Down,
}

impl Way {
    pub fn opposite(self) -> Way {
        match self {
            Way::Left => Way::Right,
            Way::Right => Way::Left,
            Way::Up => Way::Down,
            Way::Down => Way::Up,
        }
    }
}

fn is_member(members: &[usize], n: usize) -> bool {
    members.binary_search(&n).is_ok()
}

fn layout_nodes(ix: &Index, view: &View, size: Size) -> Vec<LayoutNode> {
    let first = ix.spec.types.first().map(|t| t.prefix.as_str());
    view.nodes
        .iter()
        .map(|n| LayoutNode { size, first: Some(ix.artifact(n.artifact).prefix.as_str()) == first })
        .collect()
}

fn scene_edges(ix: &Index, view: &View) -> Vec<Edge> {
    view.edges
        .iter()
        .map(|e| Edge {
            from: e.from,
            to: e.to,
            kind: Some(ix.kind_at(&ix.artifact(e.link.0).links[e.link.1].kind)),
            links: vec![e.link],
            path: Vec::new(),
            labelled: false,
            across: false,
            number: Point::default(),
        })
        .collect()
}

/// A trace joins two artifacts without putting one above the other, so it
/// sets no layers.
fn layout_edge(ix: &Index, e: &Edge) -> LayoutEdge {
    let kind = e.kind.unwrap_or_default();
    let name = ix.spec.kinds.get(kind).map(|k| k.name.as_str());
    LayoutEdge { from: e.from, to: e.to, group: kind as u32, layered: !matches!(name, Some("trace" | "conflictsWith")) }
}

/// Gives the label of each kind at each target to one of the edges that end
/// there.
fn label(edges: &mut [Edge]) {
    let mut seen = HashSet::new();
    for e in edges {
        e.labelled = seen.insert((e.to, e.kind, e.across));
    }
}

/// The size of the cards of some artifacts: wide enough for the widest, and
/// the same for all. Within the bounds, each title shows whole, and so does
/// each identifier with the status and the sign of the coverage beside it.
fn card(ix: &Index, artifacts: impl Iterator<Item = usize>, measure: Measure) -> Size {
    let widest = artifacts
        .map(|i| {
            let a = ix.artifact(i);
            measure(&a.title, Font::Title).max(measure(&a.id, Font::Id) + side(ix, i, measure))
        })
        .fold(0.0, f64::max);
    Size { w: (widest + 2.0 * INSET).clamp(NARROW, WIDE).ceil(), h: CARD }
}

/// What the head of an artifact's card holds, and where. The identifier
/// comes first. At the right of its line stand the status and, after it, one
/// sign of the coverage: a whole dot when every obligation is met, a hollow
/// one when one is not, and none without obligations. Where the identifier
/// leaves them no room, they stand at the end of the title's line instead,
/// and the title gives way. Nothing covers anything else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Head {
    /// The room for the identifier, and for the title: each is cut where it
    /// is wider.
    pub id: f64,
    pub title: f64,
    /// Whether the status and the sign stand on the title's line.
    pub below: bool,
}

impl Head {
    /// The head of the card of the `i`-th artifact, `width` wide.
    pub fn of(ix: &Index, i: usize, width: f64, measure: Measure) -> Head {
        let side = side(ix, i, measure);
        let room = width - INSET - 1.0 - EDGE;
        if measure(&ix.artifact(i).id, Font::Id) + side <= room {
            Head { id: room - side, title: room, below: false }
        } else {
            Head { id: room, title: (room - side).max(0.0), below: true }
        }
    }
}

/// The room that an artifact's status and the sign of its coverage take at
/// the end of a line of its card, with the room before them.
fn side(ix: &Index, i: usize, measure: Measure) -> f64 {
    let a = ix.artifact(i);
    let status = if a.status.is_empty() { 0.0 } else { measure(&a.status, Font::Status) };
    let sign = match (a.obligations.is_empty(), status > 0.0) {
        (true, _) => 0.0,
        (false, true) => BETWEEN + 2.0 * SIGN,
        (false, false) => 2.0 * SIGN,
    };
    if status + sign > 0.0 { APART + status + sign } else { 0.0 }
}

/// A curve between two cards of different frames.
fn across(from: Point, to: Point, size: Size) -> Cubic {
    let right = to.x > from.x;
    let side = if right { 1.0 } else { -1.0 };
    let a = Point::new(from.x + side * size.w / 2.0, from.y);
    let b = Point::new(to.x - side * size.w / 2.0, to.y);
    if (b.x - a.x) * side < 40.0 {
        // One above the other: out and back on the same side.
        let b = Point::new(to.x + side * size.w / 2.0, to.y);
        let out = 60.0 + (b.y - a.y).abs() * 0.12;
        return [a, Point::new(a.x + side * out, a.y), Point::new(b.x + side * out, b.y), b];
    }
    let pull = ((b.x - a.x).abs() * 0.45).clamp(40.0, 420.0) * side;
    [a, Point::new(a.x + pull, a.y), Point::new(b.x - pull, b.y), b]
}

/// The links between domains that stand around a rectangle of `size`:
/// straight lines between neighbours, and otherwise curves through the space
/// inside the ring, which no card covers. Each leaves its card from a port of
/// its own, on the side or at the corner that faces that space.
fn chords(at: &[Point], links: &[(usize, usize, usize)], size: Size) -> Vec<Cubic> {
    let same = |a: f64, b: f64| (a - b).abs() < 1.0;
    let between = |v: f64, a: f64, b: f64| v > a.min(b) + 1.0 && v < a.max(b) - 1.0;
    // Where a card's column and its row end, towards the inside: one that
    // stands at a corner has both.
    let end = |v: f64, card: f64, room: f64| match v {
        v if same(v, card / 2.0) => Some(card),
        v if same(v, room - card / 2.0) => Some(room - card),
        _ => None,
    };
    let inner = |p: Point| (end(p.x, DOMAIN.w, size.w), end(p.y, DOMAIN.h, size.h));
    let beside = |a: Point, b: Point| {
        let column = inner(a).0.is_some() && same(a.x, b.x);
        let row = inner(a).1.is_some() && same(a.y, b.y);
        (column && !at.iter().any(|c| same(c.x, a.x) && between(c.y, a.y, b.y)))
            || (row && !at.iter().any(|c| same(c.y, a.y) && between(c.x, a.x, b.x)))
    };

    // The order of the ports of a card, in which their curves do not cross:
    // along its line of cards, the nearest first; then across the inside;
    // then along the line on the other side, the nearest last.
    let mut ports: Vec<Vec<(u8, f64, usize, bool)>> = vec![Vec::new(); at.len()];
    for (l, &(a, b, _)) in links.iter().enumerate().filter(|(_, l)| !beside(at[l.0], at[l.1])) {
        for (card, other, first) in [(a, b, true), (b, a, false)] {
            let (p, q) = (at[card], at[other]);
            let (dx, dy) = (q.x - p.x, q.y - p.y);
            let long = dx.abs() + dy.abs();
            let (group, order) = match inner(p) {
                // From the column to the row.
                (Some(_), Some(_)) if same(p.x, q.x) => (0, long),
                (Some(_), Some(_)) if same(p.y, q.y) => (2, -long),
                (Some(_), Some(_)) => (1, dx.abs().atan2(dy.abs())),
                // Downwards.
                (Some(_), None) if same(p.x, q.x) => {
                    if dy < 0.0 {
                        (0, long)
                    } else {
                        (2, -long)
                    }
                }
                (Some(_), None) => (1, dy.atan2(dx.abs())),
                // To the right.
                _ if same(p.y, q.y) => {
                    if dx < 0.0 {
                        (0, long)
                    } else {
                        (2, -long)
                    }
                }
                _ => (1, dx.atan2(dy.abs())),
            };
            ports[card].push((group, order, l, first));
        }
    }
    let mut ends = vec![(Point::default(), Point::default()); links.len()];
    for (card, held) in ports.iter_mut().enumerate() {
        held.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
        let p = at[card];
        let (base, way, long, most) = match inner(p) {
            // From under the corner, which hides where they start.
            (Some(x), Some(y)) => {
                let (right, down) = ((p.x - x).signum(), (p.y - y).signum());
                (Point::new(x + 5.0 * right, y + 5.0 * down), (-right, down), 12.0, 4.5)
            }
            (Some(x), None) => (Point::new(x, p.y), (0.0, 1.0), DOMAIN.h * 0.74, 10.0),
            (_, y) => (Point::new(p.x, y.unwrap_or(p.y)), (1.0, 0.0), DOMAIN.w * 0.6, 16.0),
        };
        let gaps = (held.len() as f64 - 1.0).max(0.0);
        let step = (long / gaps.max(1.0)).min(most);
        for (k, &(_, _, l, first)) in held.iter().enumerate() {
            let shift = (k as f64 - gaps / 2.0) * step;
            let port = Point::new(base.x + way.0 * shift, base.y + way.1 * shift);
            if first { ends[l].0 = port } else { ends[l].1 = port }
        }
    }

    let inside = Size { w: size.w - 2.0 * DOMAIN.w, h: size.h - 2.0 * DOMAIN.h };
    links
        .iter()
        .zip(ends)
        .map(|(&(a, b, _), (from, to))| {
            let (p, q) = (at[a], at[b]);
            if beside(p, q) {
                return [border(p, q, DOMAIN), border(p, q, DOMAIN), border(q, p, DOMAIN), border(q, p, DOMAIN)];
            }
            let (dx, dy) = ((to.x - from.x).abs(), (to.y - from.y).abs());
            let (column, row) = (same(p.x, q.x), same(p.y, q.y));
            let bent = |card: Point, port: Point| {
                // Two cards of one line: out, along, and back.
                let arc = |along: f64, room: f64| (34.0 + along * 0.34).min(room);
                let (x, y) = match inner(card) {
                    (Some(_), Some(_)) => {
                        // Between its neighbours, never along one of them.
                        let (least, most) = (0.38, 1.19);
                        let (angle, pull) = match (column, row) {
                            (true, _) => (least, arc(dy, inside.w)),
                            (_, true) => (most, arc(dx, inside.h)),
                            _ => (dy.atan2(dx).clamp(least, most), 0.45 * dx.hypot(dy)),
                        };
                        (pull * angle.cos(), pull * angle.sin())
                    }
                    (Some(_), None) if column => (arc(dy, inside.w), 0.0),
                    (Some(_), None) => (dx * 0.55, 0.0),
                    _ if row => (0.0, arc(dx, inside.h)),
                    _ => (0.0, dy * 0.55),
                };
                Point::new(port.x + x * (size.w / 2.0 - card.x).signum(), port.y + y * (size.h / 2.0 - card.y).signum())
            };
            [from, bent(p, from), bent(q, to), to]
        })
        .collect()
}

/// Where the line from the centre of a card to a point leaves the card.
fn border(at: Point, to: Point, size: Size) -> Point {
    let (dx, dy) = (to.x - at.x, to.y - at.y);
    let k = (size.w / 2.0 / dx.abs().max(1e-9)).min(size.h / 2.0 / dy.abs().max(1e-9)).min(1.0);
    Point::new(at.x + dx * k, at.y + dy * k)
}

/// Where the number of each link goes: on its curve, clear of the cards and
/// of the numbers of heavier links.
fn numbers(at: &[Point], links: &[(usize, usize, usize)], curves: &[Cubic]) -> Vec<Point> {
    const ALONG: [f64; 9] = [0.5, 0.43, 0.57, 0.36, 0.64, 0.29, 0.71, 0.23, 0.77];
    let mut order: Vec<usize> = (0..links.len()).collect();
    order.sort_by_key(|&l| (std::cmp::Reverse(links[l].2), l));
    let mut out = vec![Point::default(); links.len()];
    let mut placed: Vec<Point> = Vec::new();
    for l in order {
        let clear = |p: &Point| {
            let apart = |q: &Point, w: f64, h: f64| (p.x - q.x).abs() >= w || (p.y - q.y).abs() >= h;
            at.iter().all(|c| apart(c, DOMAIN.w / 2.0 + 13.0, DOMAIN.h / 2.0 + 11.0))
                && placed.iter().all(|q| apart(q, 25.0, 20.0))
        };
        let on = |t: &f64| point_at(&curves[l], *t);
        let p = ALONG.iter().map(on).find(clear).unwrap_or_else(|| on(&0.5));
        placed.push(p);
        out[l] = p;
    }
    out
}

fn distance_squared(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let long = dx * dx + dy * dy;
    let t = if long == 0.0 { 0.0 } else { (((p.x - a.x) * dx + (p.y - a.y) * dy) / long).clamp(0.0, 1.0) };
    let (x, y) = (a.x + t * dx - p.x, a.y + t * dy - p.y);
    x * x + y * y
}

/// How much of each card is drawn, chosen by the zoom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Detail {
    /// Shapes in the colours of the types.
    Shapes,
    /// The identifiers alone.
    Names,
    /// Identifiers, titles, statuses and marks.
    Cards,
}

impl Detail {
    pub fn at(zoom: f64) -> Detail {
        match zoom {
            z if z >= 0.55 => Detail::Cards,
            z if z >= 0.24 => Detail::Names,
            _ => Detail::Shapes,
        }
    }
}

/// The fingers on a picture, by the number that the browser gives each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fingers(Vec<(i32, Point)>);

/// How two fingers move a picture: what lay in the middle between them goes
/// along, and comes closer by a factor as they part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pinch {
    pub from: Point,
    pub to: Point,
    pub factor: f64,
}

impl Fingers {
    /// Takes a finger that comes down. Says whether there are more than one.
    pub fn down(&mut self, id: i32, at: Point) -> bool {
        self.0.retain(|f| f.0 != id);
        self.0.push((id, at));
        self.0.len() > 1
    }

    /// Lets a finger go.
    pub fn up(&mut self, id: i32) {
        self.0.retain(|f| f.0 != id);
    }

    /// Follows a finger. One alone, or a third one, moves nothing here.
    pub fn moved(&mut self, id: i32, at: Point) -> Option<Pinch> {
        let i = self.0.iter().position(|f| f.0 == id)?;
        let last = std::mem::replace(&mut self.0[i].1, at);
        let other = match self.0[..] {
            [a, b] => {
                if i == 0 {
                    b.1
                } else {
                    a.1
                }
            }
            _ => return None,
        };
        let middle = |p: Point| Point::new((p.x + other.x) / 2.0, (p.y + other.y) / 2.0);
        // Fingers that all but touch say nothing of how far they part.
        let apart = |p: Point| (p.x - other.x).hypot(p.y - other.y).max(24.0);
        Some(Pinch { from: middle(last), to: middle(at), factor: apart(at) / apart(last) })
    }
}

/// How the scene lies in the window: a point of the scene shows at its
/// coordinates times `zoom`, plus `x` and `y`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Default for Camera {
    fn default() -> Camera {
        Camera { x: 0.0, y: 0.0, zoom: 1.0 }
    }
}

pub const NEAREST: f64 = 2.5;
pub const FARTHEST: f64 = 0.04;

impl Camera {
    pub fn show(&self, p: Point) -> Point {
        Point::new(p.x * self.zoom + self.x, p.y * self.zoom + self.y)
    }

    /// The point of the scene that shows at a point of the window.
    pub fn under(&self, p: Point) -> Point {
        Point::new((p.x - self.x) / self.zoom, (p.y - self.y) / self.zoom)
    }

    /// Zooms, and keeps what shows at `p` there.
    pub fn zoomed(&self, p: Point, factor: f64) -> Camera {
        self.zoomed_to(p, (self.zoom * factor).clamp(FARTHEST, NEAREST))
    }

    pub fn zoomed_to(&self, p: Point, zoom: f64) -> Camera {
        let under = self.under(p);
        Camera { x: p.x - under.x * zoom, y: p.y - under.y * zoom, zoom }
    }

    /// Follows two fingers, between these limits of the zoom.
    pub fn pinched(&self, p: &Pinch, farthest: f64, nearest: f64) -> Camera {
        let moved = Camera { x: self.x + p.to.x - p.from.x, y: self.y + p.to.y - p.from.y, ..*self };
        moved.zoomed_to(p.to, (self.zoom * p.factor).clamp(farthest, nearest))
    }

    /// Puts a point of the scene in the middle of the window.
    pub fn centred(at: Point, zoom: f64, window: Size) -> Camera {
        Camera { x: window.w / 2.0 - at.x * zoom, y: window.h / 2.0 - at.y * zoom, zoom }
    }

    /// Shows a whole scene, no larger than `largest`.
    pub fn whole(scene: &Scene, window: Size, margin: f64, largest: f64) -> Camera {
        let fits =
            ((window.w - 2.0 * margin) / scene.width.max(1.0)).min((window.h - 2.0 * margin) / scene.height.max(1.0));
        let zoom = fits.clamp(FARTHEST, largest);
        Camera::centred(Point::new(scene.width / 2.0, scene.height / 2.0), zoom, window)
    }

    /// Shows the whole scene if its words stay legible then, and otherwise
    /// as much of it as that allows, around `focus`.
    pub fn around(scene: &Scene, focus: Option<Point>, window: Size, margin: f64) -> Camera {
        const LEGIBLE: f64 = 0.72;
        let whole = Camera::whole(scene, window, margin, 1.0);
        let Some(focus) = focus.filter(|_| whole.zoom < LEGIBLE) else {
            return whole;
        };
        let zoom = LEGIBLE;
        let axis = |focus: f64, long: f64, room: f64| {
            if long * zoom <= room - 2.0 * margin {
                return room / 2.0 - long * zoom / 2.0;
            }
            (room / 2.0 - focus * zoom).clamp(room - margin - long * zoom, margin)
        };
        Camera { x: axis(focus.x, scene.width, window.w), y: axis(focus.y, scene.height, window.h), zoom }
    }

    /// Moves the least that brings a node into the window.
    pub fn revealing(&self, node: &Node, window: Size, margin: f64) -> Camera {
        self.reaching(node.at, node.size, window, margin)
    }

    /// Moves the least that brings what is around a point into the window.
    pub fn reaching(&self, at: Point, size: Size, window: Size, margin: f64) -> Camera {
        let c = self.show(at);
        let (w, h) = (size.w * self.zoom / 2.0 + margin, size.h * self.zoom / 2.0 + margin);
        let shift = |at: f64, half: f64, room: f64| {
            if 2.0 * half > room { room / 2.0 - at } else { at.clamp(half, room - half) - at }
        };
        Camera { x: self.x + shift(c.x, w, window.w), y: self.y + shift(c.y, h, window.h), ..*self }
    }

    /// The camera on its way from one to another, at `t` from 0 to 1: the
    /// zoom changes at an even pace, and the middle of the window moves
    /// straight.
    pub fn between(from: &Camera, to: &Camera, t: f64, window: Size) -> Camera {
        if t >= 1.0 {
            return *to;
        }
        let middle = Point::new(window.w / 2.0, window.h / 2.0);
        let (a, b) = (from.under(middle), to.under(middle));
        let zoom = (from.zoom.ln() + (to.zoom.ln() - from.zoom.ln()) * t).exp();
        // In step with the zoom, so that the way shows straight.
        let s = if (to.zoom - from.zoom).abs() < 1e-6 {
            t
        } else {
            (1.0 / zoom - 1.0 / from.zoom) / (1.0 / to.zoom - 1.0 / from.zoom)
        };
        Camera::centred(Point::new(a.x + (b.x - a.x) * s, a.y + (b.y - a.y) * s), zoom, window)
    }
}

/// A change from one scene to the next, as the nodes' ways between them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Motion {
    /// Where each node of the new scene comes from, in its coordinates. None
    /// for one that appears.
    pub from: Vec<Option<Point>>,
    pub camera: Camera,
    /// The nodes of the old scene that the new one lacks, where they were,
    /// in the new scene's coordinates.
    pub gone: Vec<(What, Point, Size)>,
}

impl Motion {
    /// The change from a scene seen through a camera to another. The anchor
    /// stays where it is in the window at first.
    pub fn new(old: &Scene, seen: &Camera, new: &Scene, anchor: Option<&str>, target: &Camera, window: Size) -> Motion {
        let held = anchor.and_then(|k| Some((old.node(k)?, new.node(k)?)));
        // The new scene's camera at the start: the old zoom, and the anchor
        // where the old scene showed it.
        let camera = match held {
            Some((o, n)) => {
                let (shown, at) = (seen.show(old.nodes[o].at), new.nodes[n].at);
                Camera { x: shown.x - at.x * seen.zoom, y: shown.y - at.y * seen.zoom, zoom: seen.zoom }
            }
            None => {
                let middle = Point::new(window.w / 2.0, window.h / 2.0);
                Camera::centred(target.under(middle), seen.zoom, window)
            }
        };
        let carried = |p: Point| camera.under(seen.show(p));
        Motion {
            from: new.nodes.iter().map(|n| old.node(&n.key).map(|o| carried(old.nodes[o].at))).collect(),
            gone: old
                .nodes
                .iter()
                .filter(|n| new.node(&n.key).is_none())
                .map(|n| (n.what, carried(n.at), n.size))
                .collect(),
            camera,
        }
    }
}

/// Starts and ends slowly.
pub fn eased(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}

#[cfg(test)]
mod tests {
    // IMP-TEST.FINGERS-01: satisfy TC-ARCH.PHONE-01 partial: step 3, on the graph; the rest has no automatic test yet

    use super::*;
    use crate::index::tests::sample;
    use crate::route::{Around, Scope};
    use crate::view::{self, Filter};
    use std::collections::BTreeSet;

    const WINDOW: Size = Size { w: 1000.0, h: 700.0 };

    fn measure(text: &str, font: Font) -> f64 {
        let each = match font {
            Font::Id => 6.9,
            Font::Title => 6.4,
            Font::Status => 5.5,
        };
        text.chars().count() as f64 * each
    }

    fn scene(scope: Scope) -> Scene {
        let ix = sample();
        let view = view::select(&ix, &scope, &Filter::default(), &BTreeSet::new());
        Scene::artifacts(&ix, &view, &Scene::default(), 1.5, &measure)
    }

    fn near(a: Point, b: Point) -> bool {
        (a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6
    }

    #[test]
    fn a_scene_finds_what_lies_at_a_point() {
        let s = scene(Scope::Domain("POWER".into()));
        for (i, n) in s.nodes.iter().enumerate() {
            assert_eq!(s.node_at(n.at), Some(i));
            assert_eq!(s.node(&n.key), Some(i));
        }
        assert_eq!(s.node_at(Point::new(-5.0, -5.0)), None);
        let e = s.edges.iter().position(|e| e.labelled).unwrap();
        let middle = point_at(&s.edges[e].path[0], 0.3);
        assert!(s.edge_at(middle, 4.0).is_some());
        assert_eq!(s.edge_at(Point::new(-50.0, -50.0), 4.0), None);
    }

    #[test]
    fn arrow_keys_follow_the_arrows() {
        let s = scene(Scope::Around(Around::new("DES-POWER.CELL")));
        let cell = s.node("DES-POWER.CELL").unwrap();
        let right = s.step(cell, Way::Right).unwrap();
        assert_eq!(s.nodes[right].key, "TEST-POWER.START");
        let left = s.step(cell, Way::Left).unwrap();
        assert!(s.nodes[left].key.starts_with("NEED-"));
        let other = s.step(left, Way::Up).or(s.step(left, Way::Down)).unwrap();
        assert!(s.nodes[other].key.starts_with("NEED-"), "{}", s.nodes[other].key);
        assert_eq!(s.step(right, Way::Right), None);
    }

    #[test]
    fn a_map_frames_each_domain() {
        let ix = sample();
        let view = view::select(&ix, &Scope::Everything, &Filter::default(), &BTreeSet::new());
        let s = Scene::map(&ix, &view, 1.5, &measure);
        assert_eq!(s.frames.len(), 2);
        for n in &s.nodes {
            let What::Artifact(i) = n.what else { panic!() };
            let f = s.frames.iter().find(|f| ix.domains[f.domain].name == ix.artifact(i).domain).unwrap();
            assert!(n.at.x - n.size.w / 2.0 >= f.at.x && n.at.x + n.size.w / 2.0 <= f.at.x + f.size.w, "{}", n.key);
            assert!(n.at.y - n.size.h / 2.0 >= f.at.y && n.at.y + n.size.h / 2.0 <= f.at.y + f.size.h, "{}", n.key);
        }
        let joins = |e: &&Edge| ix.artifact(e.links[0].0).domain != ix.get(&s.nodes[e.to].key).unwrap().domain;
        assert!(s.edges.iter().all(|e| e.across == joins(&e) && !e.path.is_empty()));
        assert_eq!(s.edges.iter().filter(|e| e.across).count(), 2);
    }

    #[test]
    fn domains_stand_on_a_ring() {
        let ix = sample();
        let s = Scene::domains(&ix, &view::domains(&ix, &Filter::default()), 1.5);
        assert_eq!((s.nodes.len(), s.edges.len()), (2, 1));
        assert!(s.nodes.iter().all(|n| n.at.x >= DOMAIN.w / 2.0 - 1e-6 && n.at.y >= DOMAIN.h / 2.0 - 1e-6));
        assert_eq!(Scene::domains(&Index::default(), &Domains::default(), 1.5), Scene::default());
    }

    #[test]
    fn links_between_domains_keep_clear_of_the_cards() {
        for n in 2..24 {
            let size = |p: &[Point]| Size {
                w: p.iter().map(|p| p.x).fold(0.0, f64::max) + DOMAIN.w / 2.0,
                h: p.iter().map(|p| p.y).fold(0.0, f64::max) + DOMAIN.h / 2.0,
            };
            let at: Vec<Point> = ring(n, &[], DOMAIN, 30.0, 1.4)
                .iter()
                .map(|p| Point::new(p.x + DOMAIN.w / 2.0, p.y + DOMAIN.h / 2.0))
                .collect();
            let links: Vec<(usize, usize, usize)> = (0..n).flat_map(|a| (0..a).map(move |b| (a, b, a + b))).collect();
            let curves = chords(&at, &links, size(&at));
            for (&(a, b, _), c) in links.iter().zip(&curves) {
                for (i, card) in at.iter().enumerate() {
                    for s in 1..40 {
                        let p = point_at(c, f64::from(s) / 40.0);
                        let inside = i != a
                            && i != b
                            && (p.x - card.x).abs() < DOMAIN.w / 2.0 - 4.0
                            && (p.y - card.y).abs() < DOMAIN.h / 2.0 - 4.0;
                        assert!(!inside, "of {n}, the link of {a} and {b} runs behind {i}");
                    }
                }
            }
            // No two links leave a card at one point.
            let mut ends: Vec<(i64, i64)> = curves
                .iter()
                .flat_map(|c| [c[0], c[3]])
                .map(|p| ((p.x * 100.0) as i64, (p.y * 100.0) as i64))
                .collect();
            let all = ends.len();
            ends.sort_unstable();
            ends.dedup();
            assert_eq!(ends.len(), all, "{n}");
        }
    }

    #[test]
    fn a_camera_keeps_what_it_zooms_at() {
        let c = Camera { x: 30.0, y: -20.0, zoom: 0.8 };
        let p = Point::new(400.0, 300.0);
        assert!(near(c.zoomed(p, 1.4).under(p), c.under(p)));
        assert_eq!(c.zoomed(p, 1e9).zoom, NEAREST);
        assert!(near(c.show(c.under(p)), p));
    }

    #[test]
    fn two_fingers_keep_what_lies_under_them() {
        let mut fingers = Fingers::default();
        let start = [Point::new(100.0, 300.0), Point::new(300.0, 300.0)];
        assert!(!fingers.down(1, start[0]));
        assert_eq!(fingers.moved(1, start[0]), None, "one finger moves nothing here");
        assert!(fingers.down(2, start[1]));
        let first = Camera { x: 12.0, y: 34.0, zoom: 0.5 };
        let held = start.map(|p| first.under(p));
        let ends = [Point::new(60.0, 420.0), Point::new(460.0, 420.0)];
        let mut c = first;
        for i in [0, 1] {
            c = c.pinched(&fingers.moved(i as i32 + 1, ends[i]).unwrap(), FARTHEST, NEAREST);
        }
        assert!((c.zoom - 1.0).abs() < 1e-9, "twice as far apart: {c:?}");
        assert!(near(c.show(held[0]), ends[0]) && near(c.show(held[1]), ends[1]), "{c:?}");
        // At the limit of the zoom, they still move it.
        let far = Pinch { from: ends[0], to: start[0], factor: 100.0 };
        let near_by = c.pinched(&far, FARTHEST, NEAREST);
        assert!(near_by.zoom == NEAREST && near(near_by.show(c.under(ends[0])), start[0]));
        assert!(fingers.down(3, start[0]) && fingers.moved(1, start[0]).is_none(), "a third one stops it");
        for id in [3, 2, 1, 1] {
            fingers.up(id);
        }
        assert_eq!(fingers, Fingers::default());
    }

    #[test]
    fn a_camera_reveals_with_the_least_move() {
        let s = scene(Scope::Domain("POWER".into()));
        let c = Camera::default();
        let n = &s.nodes[0];
        let seen = Camera::centred(n.at, 1.0, WINDOW);
        assert_eq!(seen.revealing(n, WINDOW, 20.0), seen, "it is in view already");
        let away = Camera { x: c.x + 5000.0, ..c };
        let back = away.revealing(n, WINDOW, 20.0).show(n.at);
        assert!((back.x + n.size.w / 2.0 + 20.0 - WINDOW.w).abs() < 1e-6, "{back:?}");
    }

    #[test]
    fn a_camera_goes_from_one_place_to_another() {
        let a = Camera { x: 0.0, y: 0.0, zoom: 0.5 };
        let b = Camera { x: -300.0, y: 90.0, zoom: 1.5 };
        let start = Camera::between(&a, &b, 0.0, WINDOW);
        assert!((start.zoom - a.zoom).abs() < 1e-9 && (start.x - a.x).abs() < 1e-6);
        assert_eq!(Camera::between(&a, &b, 1.0, WINDOW), b);
        let mid = Camera::between(&a, &b, 0.5, WINDOW);
        assert!(mid.zoom > a.zoom && mid.zoom < b.zoom);
    }

    #[test]
    fn the_anchor_of_a_change_stays_put_at_first() {
        let (old, new) = (scene(Scope::Domain("POWER".into())), scene(Scope::Around(Around::new("DES-POWER.CELL"))));
        let seen = Camera { x: 12.0, y: 34.0, zoom: 0.9 };
        let target = Camera::around(&new, None, WINDOW, 30.0);
        let m = Motion::new(&old, &seen, &new, Some("DES-POWER.CELL"), &target, WINDOW);
        let (o, n) = (old.node("DES-POWER.CELL").unwrap(), new.node("DES-POWER.CELL").unwrap());
        assert!(near(m.camera.show(new.nodes[n].at), seen.show(old.nodes[o].at)));
        for (n, from) in new.nodes.iter().zip(&m.from) {
            match old.node(&n.key) {
                Some(o) => assert!(near(m.camera.show(from.unwrap()), seen.show(old.nodes[o].at))),
                None => assert_eq!(*from, None),
            }
        }
        assert_eq!(m.gone.len(), 1);
        assert_eq!((eased(0.0), eased(0.5), eased(1.0)), (0.0, 0.5, 1.0));
    }

    /// The sample, with its first artifact under another identifier and
    /// status, and an obligation for each of `met`, met where it says so.
    fn headed(id: &str, status: &str, met: &[bool]) -> Index {
        let mut ix = sample();
        let obligation = ix.spec.artifacts.iter().find_map(|a| a.obligations.first()).unwrap().clone();
        let a = &mut ix.spec.artifacts[0];
        a.id = id.to_string();
        a.status = status.to_string();
        a.obligations = met
            .iter()
            .map(|&met| {
                let mut o = obligation.clone();
                o.met = met;
                o
            })
            .collect();
        ix
    }

    /// The width that `card` gives a scene of the first artifact alone.
    fn width_of(ix: &Index) -> f64 {
        card(ix, std::iter::once(0), &measure).w
    }

    #[test]
    fn a_card_is_as_wide_as_its_head() {
        let id = |ix: &Index| measure(&ix.artifact(0).id, Font::Id);
        // Seven obligations, as many as a goal can have, and a long status.
        // One sign stands for all of them, so the card is as wide with one.
        let goal = headed("NEED-GOAL.GOAL-02", "accepted", &[true, true, true, true, true, false, false]);
        let width = width_of(&goal);
        assert!(width < WIDE);
        assert_eq!(width, width_of(&headed("NEED-GOAL.GOAL-02", "accepted", &[false])));
        assert_eq!(width, width_of(&headed("NEED-GOAL.GOAL-02", "accepted", &[true; 31])));
        let head = Head::of(&goal, 0, width, &measure);
        assert!(!head.below && head.id >= id(&goal));

        // A long identifier leaves the status and the sign no room: they
        // stand at the end of the title's line, and the card is no wider
        // than the widest.
        let long = headed("TEST-TRANSACTION.HISTORY.CLEANUP-01", "draft", &[true, false]);
        assert_eq!(width_of(&long), WIDE);
        let head = Head::of(&long, 0, WIDE, &measure);
        assert!(head.below && head.id >= id(&long));
        assert_eq!(head.title, WIDE - INSET - 1.0 - EDGE - side(&long, 0, &measure));

        // Only an identifier wider than the widest card is cut.
        let longest = headed(&format!("TEST-{}-01", "A".repeat(50)), "draft", &[true]);
        let head = Head::of(&longest, 0, WIDE, &measure);
        assert!(head.below && head.id < id(&longest));

        // Without obligations there is no sign, and without a status either,
        // the identifier has its line to itself.
        let bare = headed("DES-POWER.CELL-01", "", &[]);
        assert_eq!(side(&bare, 0, &measure), 0.0);
        assert_eq!(Head::of(&bare, 0, NARROW, &measure).id, NARROW - INSET - 1.0 - EDGE);
        let unsigned = side(&headed("DES-POWER.CELL-01", "draft", &[]), 0, &measure);
        assert!(unsigned > 0.0 && unsigned < side(&headed("DES-POWER.CELL-01", "draft", &[true]), 0, &measure));
    }

    #[test]
    fn nothing_in_the_head_of_a_card_covers_another() {
        let mut titled = headed("TEST-TRANSACTION.HISTORY.RETENTION-01", "accepted", &[true]);
        titled.spec.artifacts[0].title = "A title as long as the limit allows".to_string();
        let samples = [
            headed("NEED-GOAL.GOAL-02", "accepted", &[true, true, true, true, true, false, false]),
            headed("NEED-GOAL.GOAL-02", "accepted", &[false; 31]),
            headed("TEST-TRANSACTION.HISTORY.RETENTION-01", "accepted", &[true, false]),
            titled,
            headed("DES-POWER.CELL-01", "", &[true]),
            headed("DES-POWER.CELL-01", "draft", &[]),
            headed(&format!("TEST-{}-01", "B".repeat(60)), "deprecated", &[false; 9]),
        ];
        for ix in &samples {
            let (a, side) = (ix.artifact(0), side(ix, 0, &measure));
            let mut width = NARROW;
            while width <= WIDE + 40.0 {
                let head = Head::of(ix, 0, width, &measure);
                let room = width - INSET - 1.0 - EDGE;
                let (id, title) = (measure(&a.id, Font::Id), measure(&a.title, Font::Title));
                // An identifier is cut only where it is wider than its line.
                assert!(head.id >= id || id > room, "{} at {width}: {head:?}", a.id);
                // Each text as cut to its room, and the status and the sign
                // at the end of one of the two lines.
                let line = if head.below { title.min(head.title) } else { id.min(head.id) };
                assert!(line + side <= room + 1e-9, "{} at {width}: {head:?}", a.id);
                assert!(head.id <= room && head.title <= room && head.title >= 0.0);
                width += 0.5;
            }
        }
    }
}

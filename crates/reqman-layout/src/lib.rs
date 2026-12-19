//! Layout of graphs of artifacts: layers along the direction of derivation
//! (ADR-VIEW.GRAPH-01, FDS-VIEW.DRAW-01), packing of separate pieces, and a
//! ring for the graph of domains.
//!
//! Layers run from left to right, the most abstract first: a card is wide
//! and short, so many of them stack well, and an arrow from its source to its
//! target points left. The crate computes positions only. The same graph,
//! laid out from the same earlier positions, gives the same layout.

// IMP-LAYOUT.LAYERS-01: satisfy FDS-VIEW.DRAW-01 partial: step 2, the cycles opened, the layers, the order and the coordinates; steps 1, 4 and 5 are in reqman-ui, and the service's jobs of step 3 are left for later

mod layered;
mod pack;
mod ring;

pub use layered::layered;
pub use pack::{Placed, pack};
pub use ring::ring;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Point {
        Point { x, y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub w: f64,
    pub h: f64,
}

/// A node to place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub size: Size,
    /// Whether the node stays on the first layer if nothing in the graph is
    /// its target, as a stakeholder's need does. Another such node moves
    /// next to the nodes that point at it.
    pub first: bool,
}

/// An arrow from a source to a target, as indexes of nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    /// Edges to one target that share a group share the last part of their
    /// way, and one arrow-head.
    pub group: u32,
    /// Whether the source must lie on a later layer than the target. An edge
    /// that need not, such as a trace, still does where nothing else joins
    /// its two ends.
    pub layered: bool,
}

/// A cubic curve: its ends are the first and the last points.
pub type Cubic = [Point; 4];

/// The distances of a layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spacing {
    /// Between two layers.
    pub layer: f64,
    /// Between two nodes of a layer.
    pub node: f64,
    /// Between two pieces that no edge joins.
    pub piece: f64,
    /// The width over the height that the whole should come near to, where
    /// separate pieces leave a choice.
    pub aspect: f64,
}

impl Default for Spacing {
    fn default() -> Self {
        Spacing { layer: 84.0, node: 14.0, piece: 40.0, aspect: 1.5 }
    }
}

/// Where each node lies and how each edge runs, from the origin to
/// `width` and `height`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Layout {
    /// The centre of each node.
    pub nodes: Vec<Point>,
    pub layers: Vec<usize>,
    /// The curves of each edge, joined end to end, from its source's border
    /// to its target's.
    pub edges: Vec<Vec<Cubic>>,
    pub width: f64,
    pub height: f64,
}

impl Layout {
    /// Moves everything.
    pub fn shift(&mut self, dx: f64, dy: f64) {
        for p in &mut self.nodes {
            p.x += dx;
            p.y += dy;
        }
        for c in self.edges.iter_mut().flatten().flatten() {
            c.x += dx;
            c.y += dy;
        }
    }
}

/// The point of a cubic curve at `t`, from 0 to 1.
pub fn point_at(c: &Cubic, t: f64) -> Point {
    let u = 1.0 - t;
    let (a, b, d, e) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    Point::new(a * c[0].x + b * c[1].x + d * c[2].x + e * c[3].x, a * c[0].y + b * c[1].y + d * c[2].y + e * c[3].y)
}

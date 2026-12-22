//! Draws a scene on a canvas: the cards of artifacts and domains, the arrows
//! between them, and their marks.

// IMP-UI.DRAW-01: satisfy FRE-VIEW.NOTATION-01

use crate::index::Index;
use crate::marks::{Mark, Tone};
use crate::scene::{
    BETWEEN, CARD, Camera, Detail, EDGE, Edge, FRAME_HEAD, Head, INSET, Measure, Node, SIGN, Scene, What,
};
use crate::view::Domains;
use leptos::prelude::{document, window};
use reqman_layout::{Cubic, Point, Size, point_at};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::f64::consts::PI;
use wasm_bindgen::JsValue;
use web_sys::{CanvasRenderingContext2d, Path2d};

/// The page's colours and font, as its style sheet sets them.
#[derive(Clone, Default)]
pub struct Paint {
    /// What the graph lies on.
    surface: String,
    raised: String,
    sunken: String,
    ink: String,
    ink_2: String,
    ink_3: String,
    line: String,
    line_2: String,
    edge: String,
    found: String,
    found_line: String,
    good: String,
    warning: String,
    serious: String,
    critical: String,
    on_tone: String,
    types: Vec<String>,
    sans: String,
}

/// The number of the types that have a colour of their own. The others share
/// the last, a grey.
pub const COLOURS: usize = 8;

impl Paint {
    pub fn read() -> Paint {
        let style = document().document_element().and_then(|e| window().get_computed_style(&e).ok().flatten());
        let var = |name: &str| {
            style.as_ref().and_then(|s| s.get_property_value(name).ok()).unwrap_or_default().trim().to_string()
        };
        Paint {
            surface: var("--stage"),
            raised: var("--raised"),
            sunken: var("--surface-2"),
            ink: var("--ink"),
            ink_2: var("--ink-2"),
            ink_3: var("--ink-3"),
            line: var("--line"),
            line_2: var("--line-2"),
            edge: var("--edge"),
            found: var("--match"),
            found_line: var("--match-line"),
            good: var("--good"),
            warning: var("--warning"),
            serious: var("--serious"),
            critical: var("--critical"),
            on_tone: var("--on-tone"),
            types: (0..=COLOURS).map(|i| var(&format!("--t{i}"))).collect(),
            sans: var("--sans"),
        }
    }

    pub fn id_font(&self) -> String {
        format!("600 12px {}", self.sans)
    }

    pub fn title_font(&self) -> String {
        format!("400 13.5px {}", self.sans)
    }

    pub fn status_font(&self) -> String {
        format!("400 11px {}", self.sans)
    }

    fn type_colour(&self, at: Option<usize>) -> &str {
        &self.types[at.unwrap_or(COLOURS).min(COLOURS)]
    }

    fn tone(&self, tone: Tone) -> &str {
        match tone {
            Tone::Critical => &self.critical,
            Tone::Serious => &self.serious,
            Tone::Warning => &self.warning,
            Tone::Good => &self.good,
            Tone::Plain => &self.ink_3,
        }
    }
}

/// The lines of a scene, ready to draw: those of one kind that lie near one
/// another are one path, so that what is out of sight takes no time.
pub struct Paths(Vec<Bundle>);

struct Bundle {
    kind: Option<usize>,
    lines: Path2d,
    heads: Path2d,
    area: [Point; 2],
}

impl Paths {
    /// The side of the squares that the middles of a bundle's lines share.
    const NEAR: f64 = 900.0;

    pub fn new(scene: &Scene) -> Paths {
        let mut bundles: BTreeMap<(Option<usize>, i64, i64), Bundle> = BTreeMap::new();
        for e in scene.edges.iter().filter(|e| !e.across && e.kind.is_some()) {
            let area = area(&e.path);
            let square = |a: f64, b: f64| ((a + b) / 2.0 / Self::NEAR).floor() as i64;
            let (x, y) = (square(area[0].x, area[1].x), square(area[0].y, area[1].y));
            let bundle = bundles.entry((e.kind, x, y)).or_insert_with(|| Bundle {
                kind: e.kind,
                lines: Path2d::new().unwrap(),
                heads: Path2d::new().unwrap(),
                area,
            });
            bundle.area = corners(bundle.area.into_iter().chain(area));
            trace(&bundle.lines, &e.path);
            if e.labelled {
                head(&bundle.heads, &e.path, 1.0);
            }
        }
        Paths(bundles.into_values().collect())
    }
}

/// The corners of the area that holds some curves, which stay between their
/// control points.
fn area(curves: &[Cubic]) -> [Point; 2] {
    corners(curves.iter().flatten().copied())
}

/// The top left and the bottom right corner of what holds some points.
fn corners(points: impl IntoIterator<Item = Point>) -> [Point; 2] {
    let none = [Point::new(f64::MAX, f64::MAX), Point::new(f64::MIN, f64::MIN)];
    points
        .into_iter()
        .fold(none, |[a, b], p| [Point::new(a.x.min(p.x), a.y.min(p.y)), Point::new(b.x.max(p.x), b.y.max(p.y))])
}

fn trace(path: &Path2d, curves: &[Cubic]) {
    if let Some(c) = curves.first() {
        path.move_to(c[0].x, c[0].y);
    }
    for c in curves {
        path.bezier_curve_to(c[1].x, c[1].y, c[2].x, c[2].y, c[3].x, c[3].y);
    }
}

/// The arrow-head at the end of some curves.
fn head(path: &Path2d, curves: &[Cubic], scale: f64) {
    let Some(c) = curves.last() else { return };
    let (tip, from) = (c[3], point_at(c, 0.94));
    let (dx, dy) = (tip.x - from.x, tip.y - from.y);
    let long = dx.hypot(dy).max(1e-9);
    let (ux, uy) = (dx / long * scale, dy / long * scale);
    path.move_to(tip.x, tip.y);
    path.line_to(tip.x - 8.0 * ux - 3.8 * uy, tip.y - 8.0 * uy + 3.8 * ux);
    path.line_to(tip.x - 8.0 * ux + 3.8 * uy, tip.y - 8.0 * uy - 3.8 * ux);
    path.close_path();
}

/// What stands out in a scene at the moment.
pub struct Look<'a> {
    pub ix: &'a Index,
    pub domains: Option<&'a Domains>,
    /// The artifact or the domain that is open beside the graph.
    pub selected: Option<usize>,
    /// The artifact that the graph is drawn around.
    pub centre: Option<usize>,
    /// What the pointer is on.
    pub hover: Option<usize>,
    /// The node or the edge that stands out, with what it joins, while the
    /// rest fades: how far, from 0 to 1.
    pub lit: Option<usize>,
    pub lit_edge: Option<usize>,
    pub faded: f64,
    /// The artifacts that a search found, if one is on.
    pub found: Option<&'a HashSet<usize>>,
    /// The artifacts with an edit that is not saved, and the relationships
    /// that those edits add: their ends and their kinds.
    pub unsaved: &'a HashSet<String>,
    pub drafted: &'a [(usize, usize, usize)],
    pub expanded: &'a BTreeSet<String>,
    pub relating: Option<&'a Relating>,
    /// The widths of texts, which the stage keeps once measured.
    pub measure: Measure<'a>,
}

/// A relationship that the user is drawing.
pub struct Relating {
    pub from: usize,
    pub to: Option<usize>,
    /// Where the pointer is, in the scene.
    pub at: Point,
    /// What it would say.
    pub words: String,
}

impl Look<'_> {
    /// How far an edge stands out: with what the pointer is on, or else with
    /// what is selected.
    fn strength(&self, i: usize, e: &Edge) -> f64 {
        let joins = |n: Option<usize>| n.is_some_and(|n| e.from == n || e.to == n);
        let lit = if joins(self.lit) || self.lit_edge == Some(i) { self.faded } else { 0.0 };
        let held = if joins(self.selected) { 1.0 - 0.75 * self.faded } else { 0.0 };
        lit.max(held)
    }
}

/// Where the nodes of a scene are, on their way from the one before.
pub struct Pose<'a> {
    pub camera: Camera,
    /// The centre of each node, with how much of it shows.
    pub at: &'a dyn Fn(usize) -> (Point, f64),
    /// How much of the edges shows.
    pub edges: f64,
    /// Nodes of the scene before, on their way out.
    pub gone: &'a [(What, Point, Size)],
    pub gone_shows: f64,
}

/// Where a node is drawn, and how near it is seen.
#[derive(Clone, Copy)]
struct Place {
    at: Point,
    size: Size,
    zoom: f64,
    /// Which of the scene's nodes it is, unless it is on its way out.
    node: Option<usize>,
}

pub struct Artist<'a> {
    pub ctx: &'a CanvasRenderingContext2d,
    pub paint: &'a Paint,
    pub window: Size,
    /// The device's pixels for each of the page's.
    pub ratio: f64,
}

impl Artist<'_> {
    pub fn draw(&self, scene: &Scene, paths: &Paths, look: &Look, pose: &Pose) {
        let (ctx, p, cam) = (self.ctx, self.paint, &pose.camera);
        let zoom = cam.zoom;
        let _ = ctx.set_transform(self.ratio, 0.0, 0.0, self.ratio, 0.0, 0.0);
        ctx.clear_rect(0.0, 0.0, self.window.w, self.window.h);
        let k = self.ratio * zoom;
        let _ = ctx.set_transform(k, 0.0, 0.0, k, self.ratio * cam.x, self.ratio * cam.y);
        ctx.set_line_join("round");
        ctx.set_line_cap("butt");
        ctx.set_text_baseline("alphabetic");

        let (a, b) = (cam.under(Point::new(0.0, 0.0)), cam.under(Point::new(self.window.w, self.window.h)));
        let in_view = |at: Point, size: Size| {
            at.x + size.w >= a.x && at.x - size.w <= b.x && at.y + size.h >= a.y && at.y - size.h <= b.y
        };

        for f in &scene.frames {
            self.frame(f, look.ix, zoom, pose.edges);
        }

        // The edges, then again those that the pointer or the selection
        // brings out.
        let rest = 1.0 - 0.72 * look.faded;
        if pose.edges > 0.0 {
            let width = 1.25f64.max(0.7 / zoom);
            let shows = |[from, to]: [Point; 2]| to.x >= a.x && from.x <= b.x && to.y >= a.y && from.y <= b.y;
            for Bundle { kind, lines, heads, .. } in paths.0.iter().filter(|l| shows(l.area)) {
                let conflict = self.is_conflict(look.ix, *kind);
                ctx.set_global_alpha(pose.edges * rest * if self.is_trace(look.ix, *kind) { 0.75 } else { 1.0 });
                let colour = if conflict { &p.serious } else { &p.edge };
                ctx.set_stroke_style_str(colour);
                ctx.set_line_width(width);
                self.dash(look.ix, *kind);
                ctx.stroke_with_path(lines);
                self.no_dash();
                if !conflict && zoom > 0.3 {
                    ctx.set_fill_style_str(colour);
                    ctx.fill_with_path_2d(heads);
                }
            }
            let strength: Vec<f64> = scene.edges.iter().enumerate().map(|(i, e)| look.strength(i, e)).collect();
            if scene.edges.iter().any(|e| e.kind.is_none()) {
                self.domain_links(scene, &strength, rest);
            }
            let strong = || scene.edges.iter().zip(&strength).filter(|(e, s)| e.kind.is_some() && **s > 0.0);
            for (e, &s) in strong() {
                self.strong_edge(look.ix, e, zoom, pose.edges * s);
            }
            // The words of kinds, where they can be read, and those of the
            // edges that stand out from farther.
            if zoom >= 0.5 {
                let mut strong = BTreeMap::new();
                for (e, s) in scene.edges.iter().zip(&strength).filter(|(_, s)| **s > 0.3) {
                    let held: &mut f64 = strong.entry((e.to, e.kind)).or_default();
                    *held = held.max(*s);
                }
                let ends = |e: &Edge| e.path.last().is_some_and(|c| in_view(c[3], scene.nodes[e.to].size));
                for e in scene.edges.iter().filter(|e| e.labelled && e.kind.is_some() && !e.across && ends(e)) {
                    match strong.get(&(e.to, e.kind)) {
                        Some(s) => self.kind_label(look.ix, e, true, zoom, pose.edges * s),
                        None if zoom >= 0.85 => self.kind_label(look.ix, e, false, zoom, pose.edges * rest),
                        None => {}
                    }
                }
            }
            for (e, &s) in strong() {
                self.breach(look.ix, e, zoom, pose.edges * s);
            }
            for &(from, to, kind) in look.drafted {
                self.drafted(look.ix, scene, (from, to), kind, zoom, pose.edges);
            }
        }

        for &(what, at, size) in pose.gone {
            if in_view(at, size) {
                ctx.set_global_alpha(pose.gone_shows);
                self.node(look, what, Place { at, size, zoom, node: None });
            }
        }
        let linked = look.lit.map(|n| {
            let mut linked = scene.linked(n);
            let other =
                |&(from, to, _): &(usize, usize, usize)| if from == n { Some(to) } else { (to == n).then_some(from) };
            linked.extend(look.drafted.iter().filter_map(other));
            linked
        });
        let ends = look.lit_edge.and_then(|e| scene.edges.get(e)).map(|e| (e.from, e.to));
        for (i, n) in scene.nodes.iter().enumerate() {
            let (at, shows) = (pose.at)(i);
            if shows <= 0.0 || !in_view(at, n.size) {
                continue;
            }
            // What a search did not find stays faint, unless the pointer
            // brings it out.
            let missed = matches!((look.found, n.what), (Some(f), What::Artifact(a)) if !f.contains(&a));
            let quiet = if missed { 0.45 } else { 1.0 };
            let stands = look.selected == Some(i)
                || match (&linked, ends) {
                    (Some(l), _) => look.lit == Some(i) || l.contains(&i),
                    (None, Some((from, to))) => i == from || i == to,
                    (None, None) => true,
                };
            let pointed = if stands { 1.0 } else { 0.42 };
            ctx.set_global_alpha(shows * (quiet + (pointed - quiet) * look.faded));
            self.node(look, n.what, Place { at, size: n.size, zoom, node: Some(i) });
            if let (What::Artifact(_), Detail::Cards) = (n.what, Detail::at(zoom)) {
                self.more(look, n, at);
            }
        }
        ctx.set_global_alpha(1.0);
        if let Some(r) = look.relating {
            self.relating(scene, r, zoom, (a, b));
        } else if let (Detail::Cards, Some(n)) = (Detail::at(zoom), look.hover.and_then(|n| scene.nodes.get(n)))
            && matches!(n.what, What::Artifact(_))
            && look.ix.writes()
        {
            self.handle(n);
        }
    }

    fn is_conflict(&self, ix: &Index, kind: Option<usize>) -> bool {
        kind.and_then(|k| ix.spec.kinds.get(k)).is_some_and(|k| k.name == "conflictsWith")
    }

    fn is_trace(&self, ix: &Index, kind: Option<usize>) -> bool {
        kind.and_then(|k| ix.spec.kinds.get(k)).is_some_and(|k| k.name == "trace")
    }

    /// Lines differ by what they say: whole for what answers a requirement,
    /// dashed for what comes out of one, dotted for the rest.
    fn dash(&self, ix: &Index, kind: Option<usize>) {
        let pattern: &[f64] = match kind.and_then(|k| ix.spec.kinds.get(k)).map(|k| k.name.as_str()) {
            Some("deriveReqt" | "refine") => &[7.0, 4.0],
            Some("trace") => &[1.5, 4.0],
            Some("copies") => &[10.0, 3.0, 2.0, 3.0],
            _ => return,
        };
        let _ = self.ctx.set_line_dash(&dashes(pattern));
    }

    fn no_dash(&self) {
        let _ = self.ctx.set_line_dash(&dashes(&[]));
    }

    fn strong_edge(&self, ix: &Index, e: &Edge, zoom: f64, alpha: f64) {
        let (ctx, p) = (self.ctx, self.paint);
        let Ok(line) = Path2d::new() else { return };
        trace(&line, &e.path);
        let conflict = self.is_conflict(ix, e.kind);
        let colour = if conflict { &p.serious } else { &p.ink_2 };
        ctx.set_global_alpha(alpha);
        ctx.set_stroke_style_str(colour);
        ctx.set_line_width(1.9f64.max(1.3 / zoom));
        self.dash(ix, e.kind);
        ctx.stroke_with_path(&line);
        self.no_dash();
        if !conflict && let Ok(tip) = Path2d::new() {
            head(&tip, &e.path, 1.15f64.max(0.6 / zoom));
            ctx.set_fill_style_str(colour);
            ctx.fill_with_path_2d(&tip);
        }
    }

    /// The name of a kind, beside the arrow-head of the edges it labels.
    fn kind_label(&self, ix: &Index, e: &Edge, strong: bool, zoom: f64, alpha: f64) {
        if let Some(c) = e.path.last() {
            self.kind_name(ix, e.kind, [c[3], point_at(c, 0.9)], strong, zoom, alpha);
        }
    }

    /// The name of a kind at an end of a line, on the side of it where the
    /// line's next point is.
    fn kind_name(&self, ix: &Index, kind: Option<usize>, [end, next]: [Point; 2], strong: bool, zoom: f64, alpha: f64) {
        let Some(kind) = kind.and_then(|k| ix.spec.kinds.get(k)) else { return };
        let right = next.x >= end.x;
        let (ctx, p) = (self.ctx, self.paint);
        let size = if strong { 10.0f64.max(9.0 / zoom) } else { 10.0 };
        ctx.set_global_alpha(alpha);
        ctx.set_font(&format!("{} {size}px {}", if strong { 600 } else { 400 }, p.sans));
        ctx.set_text_align(if right { "left" } else { "right" });
        let (x, y) = (end.x + if right { 11.0 } else { -11.0 }, end.y - 3.5);
        ctx.set_stroke_style_str(&p.surface);
        ctx.set_line_width(size * 0.34);
        let _ = ctx.stroke_text(&kind.name, x, y);
        ctx.set_fill_style_str(if strong { &p.ink } else { &p.ink_3 });
        let _ = ctx.fill_text(&kind.name, x, y);
        ctx.set_text_align("left");
    }

    /// A relationship that an edit adds and nobody has saved: over a band
    /// that the saved ones lack.
    fn drafted(&self, ix: &Index, scene: &Scene, (from, to): (usize, usize), kind: usize, zoom: f64, alpha: f64) {
        let ctx = self.ctx;
        let e = Edge {
            from,
            to,
            kind: Some(kind),
            links: Vec::new(),
            path: vec![joining(&scene.nodes[from], &scene.nodes[to])],
            labelled: true,
            across: false,
            number: Point::default(),
        };
        let Ok(line) = Path2d::new() else { return };
        trace(&line, &e.path);
        ctx.set_global_alpha(alpha * 0.2);
        ctx.set_stroke_style_str(&self.paint.ink);
        ctx.set_line_width(8.0f64.max(6.0 / zoom));
        ctx.stroke_with_path(&line);
        self.strong_edge(ix, &e, zoom, alpha);
        // Named where it starts: where it ends, others may be named.
        let c = &e.path[0];
        self.kind_name(ix, e.kind, [c[0], point_at(c, 0.1)], true, zoom, alpha);
    }

    /// The relationship being drawn, and what it would say, within the part of
    /// the scene that shows.
    fn relating(&self, scene: &Scene, r: &Relating, zoom: f64, seen: (Point, Point)) {
        let (ctx, p) = (self.ctx, self.paint);
        let from = &scene.nodes[r.from];
        let curve = match r.to {
            Some(to) => joining(from, &scene.nodes[to]),
            None => {
                let a = handle(from, from.at);
                let pull = ((r.at.x - a.x).abs() * 0.4).clamp(10.0, 160.0);
                let side = if r.at.x < a.x { -1.0 } else { 1.0 };
                [a, Point::new(a.x - pull, a.y), Point::new(r.at.x - side * pull * 0.5, r.at.y), r.at]
            }
        };
        let (Ok(line), Ok(tip)) = (Path2d::new(), Path2d::new()) else { return };
        trace(&line, &[curve]);
        head(&tip, &[curve], 1.3f64.max(0.9 / zoom));
        ctx.set_stroke_style_str(&p.ink);
        ctx.set_fill_style_str(&p.ink);
        ctx.set_line_width(2.2f64.max(1.6 / zoom));
        ctx.stroke_with_path(&line);
        ctx.fill_with_path_2d(&tip);
        if let Some(to) = r.to.map(|t| &scene.nodes[t]) {
            self.round(
                to.at.x - to.size.w / 2.0 - 3.0,
                to.at.y - to.size.h / 2.0 - 3.0,
                to.size.w + 6.0,
                to.size.h + 6.0,
                9.0,
            );
            ctx.set_line_width(2.5f64.max(2.0 / zoom));
            ctx.stroke();
        }
        // Its words, under the pointer.
        let size = 12.5 / zoom;
        ctx.set_font(&format!("600 {size}px {}", p.sans));
        let wide = ctx.measure_text(&r.words).map(|m| m.width()).unwrap_or_default();
        let room = size * 1.4;
        let x = (r.at.x - wide / 2.0).min(seen.1.x - wide - room).max(seen.0.x + room);
        let y = if r.at.y + size * 5.0 > seen.1.y { r.at.y - size * 2.2 } else { r.at.y + size * 2.9 };
        self.round(x - size * 0.8, y - size * 1.35, wide + size * 1.6, size * 2.0, size * 0.6);
        ctx.fill();
        ctx.set_fill_style_str(&p.surface);
        let _ = ctx.fill_text(&r.words, x, y);
    }

    /// Where a relationship is drawn from: a knob on the side of the card
    /// that its arrows leave.
    fn handle(&self, n: &Node) {
        let (ctx, p) = (self.ctx, self.paint);
        let at = handle(n, n.at);
        ctx.begin_path();
        let _ = ctx.arc(at.x, at.y, 7.5, 0.0, 2.0 * PI);
        ctx.set_fill_style_str(&p.ink);
        ctx.fill();
        ctx.set_stroke_style_str(&p.surface);
        ctx.set_line_width(1.5);
        ctx.stroke();
        ctx.begin_path();
        ctx.move_to(at.x - 3.6, at.y);
        ctx.line_to(at.x + 1.8, at.y - 3.2);
        ctx.line_to(at.x + 1.8, at.y + 3.2);
        ctx.close_path();
        ctx.set_fill_style_str(&p.surface);
        ctx.fill();
    }

    /// The links between domains, each as wide as the relationships it
    /// counts are many, with their number.
    fn domain_links(&self, scene: &Scene, strength: &[f64], rest: f64) {
        let (ctx, p) = (self.ctx, self.paint);
        ctx.set_line_cap("round");
        let width = |e: &Edge| 1.2 + 1.5 * (e.links.len() as f64).log2();
        let mut order: Vec<usize> = (0..scene.edges.len()).collect();
        order.sort_by(|&a, &b| strength[a].total_cmp(&strength[b]));
        for &i in &order {
            let Ok(line) = Path2d::new() else { return };
            trace(&line, &scene.edges[i].path);
            ctx.set_line_width(width(&scene.edges[i]));
            for (colour, alpha) in [(&p.edge, rest), (&p.ink_2, strength[i])] {
                if alpha > 0.0 {
                    ctx.set_global_alpha(alpha);
                    ctx.set_stroke_style_str(colour);
                    ctx.stroke_with_path(&line);
                }
            }
        }
        ctx.set_line_cap("butt");
        ctx.set_text_align("center");
        for &i in &order {
            let (e, count) = (&scene.edges[i], scene.edges[i].links.len());
            let strong = strength[i] > 0.5;
            // A link of one or two says so by its width, until it stands out.
            let alpha = if strong {
                strength[i]
            } else if count < 3 {
                0.0
            } else {
                1.0 - (1.0 - rest) / 0.72
            };
            if alpha <= 0.0 {
                continue;
            }
            let at = e.number;
            let text = count.to_string();
            let w = 9.0 + 7.0 * text.len() as f64;
            ctx.set_global_alpha(alpha);
            self.round(at.x - w / 2.0, at.y - 9.0, w, 18.0, 9.0);
            ctx.set_fill_style_str(if strong { &p.ink } else { &p.surface });
            ctx.fill();
            ctx.set_stroke_style_str(if strong { &p.ink } else { &p.line_2 });
            ctx.set_line_width(1.0);
            ctx.stroke();
            ctx.set_font(&format!("600 11px {}", p.sans));
            ctx.set_fill_style_str(if strong { &p.surface } else { &p.ink_2 });
            let _ = ctx.fill_text(&text, at.x, at.y + 4.0);
        }
        ctx.set_text_align("left");
    }

    fn frame(&self, f: &crate::scene::Frame, ix: &Index, zoom: f64, alpha: f64) {
        let (ctx, p) = (self.ctx, self.paint);
        let d = &ix.domains[f.domain];
        ctx.set_global_alpha(alpha);
        self.round(f.at.x, f.at.y, f.size.w, f.size.h, 14.0);
        ctx.set_fill_style_str(&p.sunken);
        ctx.fill();
        ctx.set_stroke_style_str(&p.line);
        ctx.set_line_width(1.0f64.max(0.8 / zoom));
        ctx.stroke();
        // As large on the screen from afar as from near, if the frame is wide
        // enough.
        let width = |text: &str| ctx.measure_text(text).map(|m| m.width()).unwrap_or_default();
        let room = f.size.w - 48.0;
        ctx.set_font(&format!("700 100px {}", p.sans));
        let size = (13.0 / zoom).clamp(24.0, FRAME_HEAD).min(100.0 * room / width(&d.name).max(1.0));
        let y = f.at.y + FRAME_HEAD / 2.0 + size * 0.36;
        ctx.set_font(&format!("700 {size}px {}", p.sans));
        ctx.set_fill_style_str(&p.ink);
        let _ = ctx.fill_text(&d.name, f.at.x + 24.0, y);
        let left = width(&d.name) + size * 0.6;
        let small = size * 0.74;
        if small * zoom >= 9.0 && room - left > 6.0 * small {
            ctx.set_font(&format!("400 {small}px {}", p.sans));
            ctx.set_fill_style_str(&p.ink_3);
            let _ = ctx.fill_text(&self.fit(&d.title, room - left), f.at.x + 24.0 + left, y);
        }
    }

    fn node(&self, look: &Look, what: What, place: Place) {
        match what {
            What::Domain(d) => self.domain(look, d, place),
            What::Artifact(a) => self.artifact(look, a, place),
        }
    }

    fn outline(&self, look: &Look, place: Place, radius: f64) {
        let (ctx, p) = (self.ctx, self.paint);
        let Place { at, size, zoom, node } = place;
        let selected = node.is_some() && look.selected == node;
        let (x, y) = (at.x - size.w / 2.0, at.y - size.h / 2.0);
        if selected {
            let alpha = ctx.global_alpha();
            let wide = 5.0f64.max(3.0 / zoom);
            ctx.set_global_alpha(alpha * 0.16);
            self.round(x - wide / 2.0, y - wide / 2.0, size.w + wide, size.h + wide, radius + wide / 2.0);
            ctx.set_stroke_style_str(&p.ink);
            ctx.set_line_width(wide);
            ctx.stroke();
            ctx.set_global_alpha(alpha);
        }
        let hovered = node.is_some() && look.hover == node;
        self.round(x, y, size.w, size.h, radius);
        ctx.set_stroke_style_str(if selected {
            &p.ink
        } else if hovered {
            &p.ink_2
        } else {
            &p.line_2
        });
        ctx.set_line_width(if selected { 2.0f64.max(1.6 / zoom) } else { 1.0f64.max(0.6 / zoom) });
        ctx.stroke();
    }

    fn artifact(&self, look: &Look, i: usize, place: Place) {
        let (ctx, p) = (self.ctx, self.paint);
        let Place { at, size, zoom, node } = place;
        let detail = Detail::at(zoom);
        let Some(a) = look.ix.spec.artifacts.get(i) else { return };
        let colour = p.type_colour(look.ix.type_at(&a.prefix));
        let (x, y) = (at.x - size.w / 2.0, at.y - size.h / 2.0);
        let found = look.found.is_some_and(|f| f.contains(&i));
        let alpha = ctx.global_alpha();
        let deprecated = a.status == "deprecated";
        if deprecated {
            ctx.set_global_alpha(alpha * 0.6);
        }

        if detail == Detail::Shapes {
            self.round(x, y, size.w, size.h, 10.0);
            ctx.set_fill_style_str(colour);
            ctx.fill();
            if found {
                ctx.set_stroke_style_str(&p.found_line);
                ctx.set_line_width(3.0 / zoom);
                ctx.stroke();
            }
            if node.is_some() && (look.selected == node || look.hover == node) {
                self.outline(look, place, 10.0);
            }
            self.marks(look.ix, i, place);
            ctx.set_global_alpha(alpha);
            return;
        }

        // The card.
        self.round(x, y, size.w, size.h, 7.0);
        ctx.set_fill_style_str(if found { &p.found } else { &p.raised });
        ctx.fill();
        if look.centre == Some(i) && !found {
            ctx.set_global_alpha(alpha * 0.13);
            ctx.set_fill_style_str(colour);
            ctx.fill();
            ctx.set_global_alpha(alpha);
        }
        self.outline(look, place, 7.0);
        if found {
            self.round(x, y, size.w, size.h, 7.0);
            ctx.set_stroke_style_str(&p.found_line);
            ctx.set_line_width(2.0f64.max(1.5 / zoom));
            ctx.stroke();
        }
        if look.unsaved.contains(&a.key) {
            self.round(x - 4.0, y - 4.0, size.w + 8.0, size.h + 8.0, 10.0);
            ctx.set_stroke_style_str(&p.ink_2);
            ctx.set_line_width(1.2);
            let _ = ctx.set_line_dash(&dashes(&[4.0, 3.0]));
            ctx.stroke();
            self.no_dash();
        }
        let bar = if detail == Detail::Cards { 4.0 } else { 8.0 };
        self.round(x + 5.0, y + 7.0, bar, size.h - 14.0, bar / 2.0);
        ctx.set_fill_style_str(colour);
        ctx.fill();
        let left = x + INSET + 1.0;

        if detail == Detail::Names {
            // The identifier over the card, in two lines.
            let (first, second) = match a.id.split_once('.') {
                Some((f, s)) => (format!("{f}."), s),
                None => (String::new(), a.id.as_str()),
            };
            let room = size.w - INSET - 12.0;
            ctx.set_fill_style_str(&p.ink_2);
            ctx.set_font(&format!("400 16px {}", p.sans));
            let _ = ctx.fill_text(&self.fit(&first, room), left + 5.0, y + 21.0);
            ctx.set_fill_style_str(&p.ink);
            ctx.set_font(&format!("600 18px {}", p.sans));
            let _ = ctx.fill_text(&self.fit(second, room), left + 5.0, y + 42.0);
            self.marks(look.ix, i, place);
            ctx.set_global_alpha(alpha);
            return;
        }

        // Where each part of the head goes. Measuring may change the font, so
        // this comes before any text.
        let head = Head::of(look.ix, i, size.w, look.measure);
        let (first, second) = (y + 20.5, y + 39.0);
        ctx.set_font(&p.id_font());
        ctx.set_fill_style_str(&p.ink_2);
        let _ = ctx.fill_text(&self.fit(&a.id, head.id), left, first);
        ctx.set_font(&p.title_font());
        ctx.set_fill_style_str(&p.ink);
        let title = self.fit(&a.title, head.title);
        let _ = ctx.fill_text(&title, left, second);
        if deprecated {
            let w = ctx.measure_text(&title).map(|m| m.width()).unwrap_or_default();
            ctx.set_fill_style_str(&p.ink_2);
            ctx.fill_rect(left, y + 34.5, w, 1.0);
        }

        // At the right of the identifier's line, or of the title's, its
        // status, and then one sign of its coverage.
        let line = if head.below { second } else { first };
        let mut right = x + size.w - EDGE;
        if !a.obligations.is_empty() {
            self.sign(right - SIGN, line - 3.6, a.obligations.iter().all(|o| o.met));
            right -= 2.0 * SIGN + BETWEEN;
        }
        ctx.set_font(&p.status_font());
        ctx.set_fill_style_str(&p.ink_2);
        ctx.set_text_align("right");
        let _ = ctx.fill_text(&a.status, right, line);
        ctx.set_text_align("left");
        self.marks(look.ix, i, place);
        ctx.set_global_alpha(alpha);
    }

    /// The sign of an artifact's coverage: a whole dot when every obligation
    /// is met, a hollow one when one is not.
    fn sign(&self, x: f64, y: f64, met: bool) {
        let (ctx, p) = (self.ctx, self.paint);
        ctx.begin_path();
        if met {
            let _ = ctx.arc(x, y, SIGN, 0.0, 2.0 * PI);
            ctx.set_fill_style_str(&p.ink_3);
            ctx.fill();
        } else {
            // As wide as the whole one, its line within the same circle.
            let _ = ctx.arc(x, y, SIGN - 0.7, 0.0, 2.0 * PI);
            ctx.set_stroke_style_str(&p.ink_2);
            ctx.set_line_width(1.4);
            ctx.stroke();
        }
    }

    /// The marks of an artifact, on the upper border of its card. Whether it
    /// is covered shows in the head of its card.
    fn marks(&self, ix: &Index, i: usize, Place { at, size, zoom, .. }: Place) {
        let r = 8.0f64.max(4.2 / zoom).min(20.0);
        let mut x = at.x + size.w / 2.0 - r - 4.0;
        for m in ix.marks(i).iter().filter(|m| **m != Mark::Unmet) {
            self.badge(m, x, at.y - size.h / 2.0, r);
            x -= 2.0 * r + 2.0;
        }
    }

    /// A mark on a disc of its colour.
    fn badge(&self, m: &Mark, x: f64, y: f64, r: f64) {
        let (ctx, p) = (self.ctx, self.paint);
        ctx.begin_path();
        let _ = ctx.arc(x, y, r, 0.0, 2.0 * PI);
        ctx.set_fill_style_str(p.tone(m.tone()));
        ctx.fill();
        ctx.set_stroke_style_str(&p.surface);
        ctx.set_line_width(r * 0.18);
        ctx.stroke();
        let colour = if m.tone() == Tone::Warning { "#191919" } else { &p.on_tone };
        self.shape(m, x, y, r * 0.52, colour);
    }

    /// Marks a relationship that breaks a rule, in the middle of its line.
    fn breach(&self, ix: &Index, e: &Edge, zoom: f64, alpha: f64) {
        let breaks = e.links.iter().any(|&(source, link)| ix.breach(source, link).is_some());
        let Some(middle) = e.path.get(e.path.len() / 2).filter(|_| breaks) else { return };
        let at = match e.path.len() {
            // On a short line it gives way to the name of the kind, which is
            // at the arrow-head.
            1 => 1.0 - (54.0 / (middle[3].x - middle[0].x).abs().max(1.0)).clamp(0.5, 0.8),
            n if n.is_multiple_of(2) => 0.0,
            _ => 0.5,
        };
        let at = point_at(middle, at);
        self.ctx.set_global_alpha(alpha);
        self.badge(&Mark::Breach, at.x, at.y, 8.0f64.max(4.2 / zoom).min(20.0));
    }

    /// The shape of a mark.
    fn shape(&self, m: &Mark, x: f64, y: f64, r: f64, colour: &str) {
        let ctx = self.ctx;
        ctx.set_fill_style_str(colour);
        ctx.set_stroke_style_str(colour);
        ctx.set_line_width(r * 0.5);
        ctx.begin_path();
        match m {
            Mark::Breach => {
                ctx.move_to(x, y - r);
                ctx.line_to(x + r, y + r * 0.8);
                ctx.line_to(x - r, y + r * 0.8);
                ctx.close_path();
                ctx.fill();
            }
            Mark::Affected => {
                ctx.move_to(x, y - r * 1.1);
                ctx.line_to(x + r * 1.1, y);
                ctx.line_to(x, y + r * 1.1);
                ctx.line_to(x - r * 1.1, y);
                ctx.close_path();
                ctx.fill();
            }
            Mark::New => {
                ctx.move_to(x - r, y);
                ctx.line_to(x + r, y);
                ctx.move_to(x, y - r);
                ctx.line_to(x, y + r);
                ctx.stroke();
            }
            Mark::Conflict => {
                let d = r * 0.75;
                ctx.move_to(x - d, y - d);
                ctx.line_to(x + d, y + d);
                ctx.move_to(x + d, y - d);
                ctx.line_to(x - d, y + d);
                ctx.stroke();
            }
            Mark::Altered => {
                let _ = ctx.arc(x, y, r * 0.75, 0.0, 2.0 * PI);
                ctx.fill();
            }
            Mark::Edited => {
                ctx.set_line_width(r * 0.3);
                let _ = ctx.arc(x, y, r * 0.8, 0.0, 2.0 * PI);
                ctx.stroke();
                ctx.begin_path();
                let _ = ctx.arc(x, y, r * 0.8, PI / 2.0, 1.5 * PI);
                ctx.fill();
            }
            Mark::Unmet | Mark::Status(_) => {
                let _ = ctx.arc(x, y, r * 0.75, 0.0, 2.0 * PI);
                ctx.stroke();
            }
        }
    }

    /// How many artifacts a card leads to that the graph lacks: the button
    /// that adds them, or takes them away.
    fn more(&self, look: &Look, n: &Node, at: Point) {
        if !has_more(n, look.expanded) {
            return;
        }
        let (ctx, p) = (self.ctx, self.paint);
        let (x, y, w, h) = more_button(n, at);
        self.round(x, y, w, h, h / 2.0);
        ctx.set_fill_style_str(&p.surface);
        ctx.fill();
        ctx.set_stroke_style_str(&p.line_2);
        ctx.set_line_width(1.0);
        ctx.stroke();
        ctx.set_fill_style_str(&p.ink_2);
        ctx.set_font(&format!("600 10px {}", p.sans));
        ctx.set_text_align("center");
        let text = if look.expanded.contains(&n.key) { "–".to_string() } else { format!("+{}", n.more) };
        let _ = ctx.fill_text(&text, x + w / 2.0, y + h / 2.0 + 3.6);
        ctx.set_text_align("left");
    }

    /// A domain: its name, its title, and how many artifacts of each type it
    /// holds.
    fn domain(&self, look: &Look, d: usize, place: Place) {
        let (ctx, p) = (self.ctx, self.paint);
        let Place { at, size, .. } = place;
        let (Some(domain), Some(counts)) = (look.ix.domains.get(d), look.domains.and_then(|x| x.nodes.get(d))) else {
            return;
        };
        let (x, y) = (at.x - size.w / 2.0, at.y - size.h / 2.0);
        self.round(x, y, size.w, size.h, 10.0);
        ctx.set_fill_style_str(&p.raised);
        ctx.fill();
        self.outline(look, Place { zoom: 1.0, ..place }, 10.0);
        let total: usize = counts.iter().sum();
        ctx.set_font(&format!("700 14px {}", p.sans));
        ctx.set_fill_style_str(&p.ink);
        let _ = ctx.fill_text(&domain.name, x + 14.0, y + 24.0);
        ctx.set_font(&format!("600 12px {}", p.sans));
        ctx.set_fill_style_str(&p.ink_2);
        ctx.set_text_align("right");
        let _ = ctx.fill_text(&total.to_string(), x + size.w - 14.0, y + 23.5);
        ctx.set_text_align("left");
        ctx.set_font(&format!("400 11.5px {}", p.sans));
        ctx.set_fill_style_str(&p.ink_3);
        let _ = ctx.fill_text(&self.fit(&domain.title, size.w - 28.0), x + 14.0, y + 40.0);

        // One bar of all its types, with 2 pixels between them, over their
        // numbers.
        let held: Vec<(usize, usize)> = counts.iter().copied().enumerate().filter(|(_, n)| *n > 0).collect();
        let wide = size.w - 28.0;
        let room = wide - 2.0 * held.len().saturating_sub(1) as f64;
        let least = 15.0;
        // A number needs some width, which the long parts give.
        let spare = room - least * held.len() as f64;
        let mut left = x + 14.0;
        for (t, n) in held {
            let w = least + spare * n as f64 / total as f64;
            self.round(left, y + 51.0, w, 6.0, 2.0);
            ctx.set_fill_style_str(p.type_colour(Some(t)));
            ctx.fill();
            ctx.set_font(&format!("400 11px {}", p.sans));
            ctx.set_fill_style_str(&p.ink_2);
            ctx.set_text_align("center");
            let _ = ctx.fill_text(&n.to_string(), left + w / 2.0, y + 72.0);
            ctx.set_text_align("left");
            left += w + 2.0;
        }
    }

    /// A text cut to a width.
    fn fit(&self, text: &str, width: f64) -> String {
        let wide = |t: &str| self.ctx.measure_text(t).map(|m| m.width()).unwrap_or_default();
        if wide(text) <= width {
            return text.to_string();
        }
        let chars: Vec<char> = text.chars().collect();
        let (mut fits, mut not) = (0, chars.len());
        while not - fits > 1 {
            let mid = (fits + not) / 2;
            let cut: String = chars[..mid].iter().collect::<String>() + "…";
            if wide(&cut) <= width { fits = mid } else { not = mid }
        }
        chars[..fits].iter().collect::<String>().trim_end().to_string() + "…"
    }

    fn round(&self, x: f64, y: f64, w: f64, h: f64, r: f64) {
        self.ctx.begin_path();
        let _ = self.ctx.round_rect_with_f64(x, y, w.max(0.0), h.max(0.0), r);
    }
}

/// A curve from a card to another, from the side that its arrows leave to
/// the side where they arrive.
fn joining(from: &Node, to: &Node) -> Cubic {
    let a = handle(from, from.at);
    let right = to.at.x < from.at.x;
    let b = Point::new(to.at.x + to.size.w / 2.0 * if right { 1.0 } else { -1.0 }, to.at.y);
    let pull = ((a.x - b.x).abs() * 0.45).clamp(36.0, 240.0);
    let side = if right { 1.0 } else { -1.0 };
    [a, Point::new(a.x - pull, a.y), Point::new(b.x + side * pull, b.y), b]
}

/// Where a card's relationships are drawn from.
pub fn handle(n: &Node, at: Point) -> Point {
    Point::new(at.x - n.size.w / 2.0, at.y)
}

/// Whether a card has the button of `Artist::more`: the graph lacks some of
/// its neighbours, or the user had them added.
pub fn has_more(n: &Node, expanded: &BTreeSet<String>) -> bool {
    n.more > 0 || expanded.contains(&n.key)
}

/// Where that button lies.
pub fn more_button(n: &Node, at: Point) -> (f64, f64, f64, f64) {
    let w = 16.0 + 6.0 * n.more.max(1).to_string().len() as f64;
    (at.x + n.size.w / 2.0 - w - 10.0, at.y + CARD / 2.0 - 8.0, w, 16.0)
}

fn dashes(pattern: &[f64]) -> JsValue {
    pattern.iter().map(|&d| JsValue::from_f64(d)).collect::<js_sys::Array>().into()
}

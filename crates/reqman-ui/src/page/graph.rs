//! The graph: a canvas that the user zooms, pans and selects on, with the
//! choice of what it shows above it.

// IMP-UI.GRAPH-01: satisfy FDS-VIEW.DRAW-01 partial: step 5, zooming and panning, the content of an artifact beside the graph, the graph of a domain, the relationships between two domains and the steps through what a search finds

use super::choices::{Legend, Scopes};
use super::draw::{Artist, Look, Paint, Paths, Pose, Relating, handle, has_more, more_button};
use super::drawing::Viewer;
use super::help::HelpPane;
use super::icons::Icon;
use super::overlay::{About, Listing, PickBanner, Tip, TipBox, summary};
use super::store::{Menu, Part, Shape, Store, store};
use crate::index::Index;
use crate::route::{Scope, Shown};
use crate::scene::{Camera, Detail, FARTHEST, Fingers, Font, Motion, NEAREST, Scene, Way, What, eased};
use crate::starts;
use crate::view::Domains;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use reqman_layout::{Point, Size};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

/// How long a change of the graph takes, in milliseconds.
const CHANGE: f64 = 340.0;
/// How long the camera takes to bring something into view.
const GLIDE: f64 = 260.0;
/// How long the pointer rests on a card before the rest fades, so that
/// nothing flickers under a pointer that moves across, and how long that
/// takes.
const REST: f64 = 90.0;
const FADE: f64 = 130.0;
const MARGIN: f64 = 36.0;

/// The canvas, what is drawn on it, and how it is seen.
struct Stage {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    paint: Paint,
    window: Size,
    ratio: f64,
    scene: Scene,
    paths: Paths,
    domains: Option<Arc<Domains>>,
    /// The scope that the scene shows. None before the first one.
    scope: Option<Scope>,
    camera: Camera,
    /// The change from the scene before, since when, and the camera that it
    /// ends at.
    motion: Option<(Motion, f64, Camera)>,
    glide: Option<(Camera, Camera, f64)>,
    /// Whether the user moved the camera since the graph last fitted the
    /// window. It fits by itself until then.
    moved: bool,
    /// Whether the user asked to see all of it, however small.
    whole: bool,
    hover: Option<usize>,
    hover_edge: Option<usize>,
    glow: Glow,
    /// Where the pointer went down and where it was last, and whether it
    /// moved enough to pan.
    drag: Option<(Point, Point, bool)>,
    /// The fingers on it, where there are.
    fingers: Fingers,
    /// Whether the pointer that came up last had panned.
    panned: bool,
    /// The artifact that the last click chose. A double click means that
    /// one, whatever moved under the pointer since.
    clicked: Option<String>,
    /// The last step that the arrow keys took, so that the way back leads
    /// where it came from.
    came: Option<(String, Way, String)>,
    /// Whether the user may draw relationships on it.
    relates: bool,
    /// The relationship being drawn: its first artifact, where the pointer
    /// is in the window, and the artifact there.
    relating: Option<(usize, Point, Option<usize>)>,
    /// The widths of texts measured before.
    widths: RefCell<HashMap<(Font, String), f64>>,
    waiting: bool,
}

type Held = StoredValue<Option<Stage>, LocalStorage>;

/// The node or the edge that stands out with what it joins, and how far the
/// rest has faded, from 0 to 1.
#[derive(Default)]
struct Glow {
    node: Option<usize>,
    edge: Option<usize>,
    faded: f64,
    since: f64,
    last: f64,
}

impl Glow {
    /// Follows the pointer. Says whether it is still changing.
    fn follow(&mut self, node: Option<usize>, edge: Option<usize>, now: f64) -> bool {
        // The frame before may be long past.
        let step = (now - std::mem::replace(&mut self.last, now)).min(34.0) / FADE;
        let on = node.is_some() || edge.is_some();
        if on && (node, edge) != (self.node, self.edge) {
            (self.node, self.edge) = (node, edge);
            if self.faded == 0.0 {
                self.since = now;
            }
        }
        if still() {
            self.faded = f64::from(u8::from(on));
        } else if on {
            if now - self.since < REST {
                return true;
            }
            self.faded = (self.faded + step).min(1.0);
        } else {
            self.faded = (self.faded - step).max(0.0);
        }
        if !on && self.faded == 0.0 {
            (self.node, self.edge) = (None, None);
        }
        if on { self.faded < 1.0 } else { self.faded > 0.0 }
    }
}

fn clock() -> f64 {
    window().performance().map(|p| p.now()).unwrap_or_default()
}

fn still() -> bool {
    window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
}

impl Stage {
    fn new(canvas: HtmlCanvasElement) -> Option<Stage> {
        let ctx = canvas.get_context("2d").ok()??.unchecked_into::<CanvasRenderingContext2d>();
        let scene = Scene::default();
        Some(Stage {
            paths: Paths::new(&scene),
            canvas,
            ctx,
            paint: Paint::read(),
            window: Size { w: 0.0, h: 0.0 },
            ratio: 1.0,
            scene,
            domains: None,
            scope: None,
            camera: Camera::default(),
            motion: None,
            glide: None,
            moved: false,
            whole: false,
            hover: None,
            hover_edge: None,
            glow: Glow::default(),
            drag: None,
            fingers: Fingers::default(),
            panned: false,
            clicked: None,
            came: None,
            relates: false,
            relating: None,
            widths: RefCell::default(),
            waiting: false,
        })
    }

    /// Takes the size that the page gives the canvas, which blanks it. Gives
    /// back the size that it had, if it was another.
    fn take_size(&mut self) -> Option<Size> {
        let (w, h) = (f64::from(self.canvas.client_width()), f64::from(self.canvas.client_height()));
        let ratio = window().device_pixel_ratio();
        if w <= 0.0 || h <= 0.0 || (w == self.window.w && h == self.window.h && ratio == self.ratio) {
            return None;
        }
        self.ratio = ratio;
        self.canvas.set_width((w * ratio).round() as u32);
        self.canvas.set_height((h * ratio).round() as u32);
        Some(std::mem::replace(&mut self.window, Size { w, h }))
    }

    /// Follows the size of the canvas. What is selected stays in view, if it
    /// was.
    fn resize(&mut self, selected: Option<&str>) {
        let Some(old) = self.take_size() else { return };
        let seen = |s: &Stage, k: &str| {
            s.scene.node(k).is_some_and(|n| {
                let p = s.settled().show(s.scene.nodes[n].at);
                (0.0..old.w).contains(&p.x) && (0.0..old.h).contains(&p.y)
            })
        };
        let keep = selected.filter(|k| !self.moved || seen(self, k));
        if !self.moved {
            self.camera = self.fitted();
            (self.motion, self.glide) = (None, None);
        }
        if let Some(k) = keep {
            self.reveal(k);
        }
    }

    fn fitted(&self) -> Camera {
        if self.whole {
            return Camera::whole(&self.scene, self.window, MARGIN, 1.0);
        }
        let focus = match &self.scope {
            Some(Scope::Around(a)) => self.scene.node(&a.key).map(|n| self.scene.nodes[n].at),
            Some(Scope::Domain(_)) => self.scene.nodes.first().map(|n| n.at),
            _ => None,
        };
        Camera::around(&self.scene, focus, self.window, MARGIN)
    }

    fn measure(&self, text: &str, font: Font) -> f64 {
        let key = (font, text.to_string());
        if let Some(w) = self.widths.borrow().get(&key) {
            return *w;
        }
        self.ctx.set_font(&match font {
            Font::Id => self.paint.id_font(),
            Font::Title => self.paint.title_font(),
            Font::Status => self.paint.status_font(),
        });
        let w = self.ctx.measure_text(text).map(|m| m.width()).unwrap_or_default();
        self.widths.borrow_mut().insert(key, w);
        w
    }

    /// Shows another scene, and has what both hold move to its new place.
    fn change(&mut self, ix: &Index, scope: &Scope, shape: &Shape, selected: Option<&str>) {
        // The panes beside the graph may have come or gone with the change.
        self.take_size();
        self.relates = ix.writes();
        let aspect = if self.window.h > 0.0 { (self.window.w / self.window.h).clamp(0.6, 2.4) } else { 1.5 };
        let (scene, domains) = match (shape, scope) {
            (Shape::Domains(d), _) => (Scene::domains(ix, d, aspect), Some(d.clone())),
            (Shape::Artifacts(v), Scope::Everything) => (Scene::map(ix, v, aspect, &|t, f| self.measure(t, f)), None),
            (Shape::Artifacts(v), _) => {
                (Scene::artifacts(ix, v, &self.scene, aspect, &|t, f| self.measure(t, f)), None)
            }
        };
        let elsewhere = self.scope.as_ref() != Some(scope);
        if elsewhere {
            (self.moved, self.whole) = (false, false);
        }
        let old = std::mem::replace(&mut self.scene, scene);
        self.paths = Paths::new(&self.scene);
        self.domains = domains;
        (self.hover, self.hover_edge, self.relating) = (None, None, None);
        self.glow = Glow::default();
        let first = self.scope.is_none();
        self.scope = Some(scope.clone());
        // What stays put while the rest moves.
        let centre = match scope {
            Scope::Around(a) => Some(a.key.as_str()),
            _ => None,
        };
        let shared = |k: &&str| old.node(k).is_some() && self.scene.node(k).is_some();
        let anchor = centre.filter(shared).or(selected.filter(shared));
        let target = if self.moved {
            // The user chose this zoom: keep it, and the anchor in place.
            let held =
                anchor.and_then(|k| Some((old.nodes[old.node(k)?].at, self.scene.nodes[self.scene.node(k)?].at)));
            match held {
                Some((was, is)) => Camera {
                    x: self.camera.x + (was.x - is.x) * self.camera.zoom,
                    y: self.camera.y + (was.y - is.y) * self.camera.zoom,
                    ..self.camera
                },
                None => self.camera,
            }
        } else {
            self.fitted()
        };
        self.glide = None;
        if first || still() || self.window.w == 0.0 {
            self.camera = target;
            self.motion = None;
            return;
        }
        let motion = Motion::new(&old, &self.camera, &self.scene, anchor, &target, self.window);
        self.camera = motion.camera;
        self.motion = Some((motion, clock(), target));
    }

    fn glide_to(&mut self, to: Camera) {
        if still() {
            self.camera = to;
        } else if let Some((_, _, target)) = &mut self.motion {
            *target = to;
        } else if to != self.camera {
            self.glide = Some((self.camera, to, clock()));
        }
    }

    /// Where the camera will be once it stops.
    fn settled(&self) -> Camera {
        match (&self.motion, &self.glide) {
            (Some((_, _, c)), _) | (_, Some((_, c, _))) => *c,
            _ => self.camera,
        }
    }

    fn reveal(&mut self, key: &str) {
        if let Some(n) = self.scene.node(key) {
            let mut to = self.settled();
            // Nothing can be read from so far: come closer.
            if to.zoom < 0.34 && self.scope == Some(Scope::Everything) {
                to = Camera::centred(self.scene.nodes[n].at, 0.8, self.window);
            }
            let to = to.revealing(&self.scene.nodes[n], self.window, 28.0);
            if to != self.settled() {
                self.glide_to(to);
            }
        }
    }

    /// Draws the scene as it is now. Says whether it is still moving.
    fn draw(&mut self, store: Store) -> bool {
        if self.window.w == 0.0 {
            return false;
        }
        let now = clock();
        let mut t = 1.0;
        if let Some((m, since, to)) = &self.motion {
            t = (now - since) / CHANGE;
            self.camera = Camera::between(&m.camera, to, eased(t), self.window);
            if t >= 1.0 {
                self.motion = None;
            }
        } else if let Some((from, to, since)) = self.glide {
            let g = (now - since) / GLIDE;
            self.camera = Camera::between(&from, &to, eased(g), self.window);
            if g >= 1.0 {
                self.glide = None;
            }
        }
        let (scene, s) = (&self.scene, eased(t));
        let from = self.motion.as_ref().map(|(m, _, _)| &m.from);
        let at = |i: usize| match from.map(|f| f[i]) {
            None => (scene.nodes[i].at, 1.0),
            Some(Some(p)) => {
                let to = scene.nodes[i].at;
                (Point::new(p.x + (to.x - p.x) * s, p.y + (to.y - p.y) * s), 1.0)
            }
            Some(None) => (scene.nodes[i].at, ((t - 0.35) / 0.5).clamp(0.0, 1.0)),
        };
        let ix = store.index.get_untracked();
        let node = |key: &str| scene.node(key);
        let found = store.matches.get_untracked();
        let found: Option<HashSet<usize>> =
            store.query.with_untracked(|q| !q.trim().is_empty()).then(|| found.iter().map(|m| m.artifact).collect());
        // What the drafts hold and the files do not.
        let mut unsaved = HashSet::new();
        let mut drafted = Vec::new();
        for e in store.drafts.get_untracked().iter().filter(|e| e.changed_now()) {
            let Some(key) = e.shown.with_untracked(|s| s.artifact().map(str::to_string)) else { continue };
            if let Some(from) = node(&key) {
                e.draft.with_untracked(|d| {
                    e.was.with_untracked(|w| {
                        let new = d
                            .relationships
                            .iter()
                            .filter(|l| !w.draft.relationships.iter().any(|o| (&o.kind, &o.to) == (&l.kind, &l.to)));
                        drafted.extend(new.filter_map(|l| Some((from, node(&l.to)?, ix.kind_at(&l.kind)))));
                    })
                });
            }
            unsaved.insert(key);
        }
        // What the pointer is on in a list shows here too.
        let pointed = self.hover.or_else(|| store.hover.with_untracked(|h| h.as_deref().and_then(node)));
        let shown = store.shown.get_untracked();
        let between = match &shown {
            Shown::Between(a, b) => {
                let ends = (node(a), node(b));
                scene
                    .edges
                    .iter()
                    .position(|e| (Some(e.from), Some(e.to)) == ends || (Some(e.to), Some(e.from)) == ends)
            }
            _ => None,
        };
        let edge = self.hover_edge.or(between.filter(|_| pointed.is_none()));
        let fading = self.glow.follow(pointed, edge, now);
        let relating = self.relating.map(|(from, at, to)| {
            let words = match to.map(|to| (scene.nodes[from].what, scene.nodes[to].what)) {
                Some((What::Artifact(a), What::Artifact(b))) => {
                    let (from, kind, to) = starts::usual_link(&ix, ix.artifact(a), ix.artifact(b));
                    format!("{} {} {}", from.key, ix.kind_label(&kind, false), to.key)
                }
                _ => "Drop it on another artifact".to_string(),
            };
            Relating { from, to, at: self.camera.under(at), words }
        });
        let look = Look {
            ix: &ix,
            domains: self.domains.as_deref(),
            selected: shown.artifact().and_then(node),
            centre: match &self.scope {
                Some(Scope::Around(a)) => ix.find(&a.key),
                _ => None,
            },
            hover: pointed,
            lit: self.glow.node,
            lit_edge: self.glow.edge,
            faded: self.glow.faded,
            found: found.as_ref(),
            unsaved: &unsaved,
            expanded: &store.expanded.get_untracked(),
            drafted: &drafted,
            relating: relating.as_ref(),
            measure: &|t, f| self.measure(t, f),
        };
        let pose = Pose {
            camera: self.camera,
            at: &at,
            edges: if self.motion.is_some() { ((t - 0.55) / 0.45).clamp(0.0, 1.0) } else { 1.0 },
            gone: self.motion.as_ref().map(|(m, _, _)| m.gone.as_slice()).unwrap_or_default(),
            gone_shows: (1.0 - t * 2.5).clamp(0.0, 1.0),
        };
        let artist = Artist { ctx: &self.ctx, paint: &self.paint, window: self.window, ratio: self.ratio };
        artist.draw(scene, &self.paths, &look, &pose);
        self.motion.is_some() || self.glide.is_some() || fading
    }

    /// What lies at a point of the window: a node, or else an edge.
    fn under(&self, p: Point) -> (Option<usize>, Option<usize>) {
        let at = self.camera.under(p);
        match self.scene.node_at(at) {
            Some(n) => (Some(n), None),
            None => (None, self.scene.edge_at(at, 7.0 / self.camera.zoom)),
        }
    }

    /// The artifact whose handle lies at a point: that of the card under the
    /// pointer, or of the one selected.
    fn handle_at(&self, p: Point, selected: Option<&str>) -> Option<usize> {
        if !self.relates || Detail::at(self.camera.zoom) != Detail::Cards {
            return None;
        }
        let at = self.camera.under(p);
        let near = |&n: &usize| {
            let h = handle(&self.scene.nodes[n], self.scene.nodes[n].at);
            (h.x - at.x).hypot(h.y - at.y) <= 11.0f64.max(8.0 / self.camera.zoom)
        };
        let cards = [self.hover, selected.and_then(|k| self.scene.node(k))];
        cards.into_iter().flatten().filter(|&n| matches!(self.scene.nodes[n].what, What::Artifact(_))).find(near)
    }

    /// The node whose button for its neighbours lies at a point.
    fn button_at(&self, p: Point, expanded: &BTreeSet<String>) -> Option<usize> {
        if Detail::at(self.camera.zoom) != Detail::Cards {
            return None;
        }
        let at = self.camera.under(p);
        self.scene.nodes.iter().position(|n| {
            let (x, y, w, h) = more_button(n, n.at);
            matches!(n.what, What::Artifact(_))
                && has_more(n, expanded)
                && (x - 3.0..x + w + 3.0).contains(&at.x)
                && (y - 3.0..y + h + 3.0).contains(&at.y)
        })
    }
}

fn request(stage: Held, store: Store) {
    let asked = stage.try_update_value(|s| s.as_mut().is_some_and(|s| !std::mem::replace(&mut s.waiting, true)));
    if asked == Some(true) {
        request_animation_frame(move || {
            let moving = stage.try_update_value(|s| {
                s.as_mut().is_some_and(|s| {
                    s.waiting = false;
                    s.draw(store)
                })
            });
            if moving == Some(true) {
                request(stage, store);
            }
        });
    }
}

/// Does something to the stage, and draws it again.
fn act<T: 'static>(stage: Held, store: Store, f: impl FnOnce(&mut Stage) -> T) -> Option<T> {
    let out = stage.try_update_value(|s| s.as_mut().map(f)).flatten();
    request(stage, store);
    out
}

/// Does something that may change the canvas's size, and draws at once: the
/// canvas is blank until then.
fn act_now(stage: Held, store: Store, f: impl FnOnce(&mut Stage)) {
    let moving = stage.try_update_value(|s| {
        s.as_mut().is_some_and(|s| {
            f(s);
            s.draw(store)
        })
    });
    if moving == Some(true) {
        request(stage, store);
    }
}

/// What lies under a click.
enum Hit {
    /// The button for an artifact's neighbours.
    More(String),
    Artifact(String),
    Domain(String),
    /// The link between two domains.
    Between(String, String),
    Nothing,
}

impl Stage {
    fn hit(&self, p: Point, store: Store) -> Hit {
        let name = |n: usize| self.scene.nodes[n].key.clone();
        if let Some(n) = store.expanded.with_untracked(|e| self.button_at(p, e)) {
            return Hit::More(name(n));
        }
        if let Some(n) = self.handle_at(p, store.shown.get_untracked().artifact()) {
            return Hit::Artifact(name(n));
        }
        match self.under(p) {
            (Some(n), _) => match self.scene.nodes[n].what {
                What::Artifact(_) => Hit::Artifact(name(n)),
                What::Domain(_) => Hit::Domain(name(n)),
            },
            (None, Some(e)) => {
                let e = &self.scene.edges[e];
                if e.kind.is_none() { Hit::Between(name(e.from), name(e.to)) } else { Hit::Artifact(name(e.from)) }
            }
            (None, None) => match self.scene.frame_at(self.camera.under(p)) {
                Some(f) => Hit::Domain(store.now().domains[self.scene.frames[f].domain].name.clone()),
                None => Hit::Nothing,
            },
        }
    }
}

#[component]
pub fn Graph() -> impl IntoView {
    let store = store();
    let canvas = NodeRef::<html::Canvas>::new();
    let stage: Held = StoredValue::new_local(None);
    let tip = RwSignal::new(None::<Tip>);
    let tip_timer = StoredValue::new_local(None::<TimeoutHandle>);
    let zoom = RwSignal::new(1.0);
    let list = RwSignal::new(false);
    let spoken = RwSignal::new(String::new());

    let no_tip = move || {
        tip_timer.update_value(|t| {
            if let Some(t) = t.take() {
                t.clear();
            }
        });
        if tip.with_untracked(Option::is_some) {
            tip.set(None);
        }
    };
    let sync_zoom = move || {
        let z = stage.try_with_value(|s| s.as_ref().map(|s| s.settled().zoom)).flatten();
        if let Some(z) = z.filter(|z| *z != zoom.get_untracked()) {
            zoom.set(z);
        }
    };

    // The canvas, once the page has it, and each size that it takes.
    Effect::new(move || {
        let Some(c) = canvas.get() else { return };
        stage.set_value(Stage::new(c.clone()));
        let resized = move || {
            let shown = store.shown.get_untracked();
            act_now(stage, store, |s| s.resize(shown.artifact()));
            sync_zoom();
        };
        let watch = Closure::<dyn FnMut()>::new(resized);
        if let Ok(o) = web_sys::ResizeObserver::new(watch.as_ref().unchecked_ref()) {
            o.observe(&c);
            let held = StoredValue::new_local(Some((o, watch)));
            on_cleanup(move || {
                held.update_value(|h| {
                    if let Some((o, _)) = h.take() {
                        o.disconnect();
                    }
                });
            });
        }
        resized();
    });

    // Another scene, whenever the scope, the filters or the files change,
    // with what is selected in view. The map of everything stays whole.
    let due = StoredValue::new_local(false);
    Effect::new(move || {
        store.view.track();
        store.scope.track();
        store.index.track();
        if canvas.get().is_none() || !store.loaded.get() || due.get_value() {
            return;
        }
        no_tip();
        due.set_value(true);
        // In the next frame the page has the size that the change gives it.
        request_animation_frame(move || {
            if due.try_set_value(false).is_some() {
                return;
            }
            let (ix, scope, selected) = (store.now(), store.scope.get_untracked(), store.shown.get_untracked());
            store.view.with_untracked(|shape| {
                act_now(stage, store, |s| {
                    s.change(&ix, &scope, shape, selected.artifact());
                    if let Some(k) = selected.artifact().filter(|_| scope != Scope::Everything) {
                        s.reveal(k);
                    }
                });
            });
            sync_zoom();
        });
    });
    Effect::new(move || {
        let shown = store.shown.get();
        act(stage, store, |s| shown.artifact().map(|k| s.reveal(k)));
        sync_zoom();
    });
    Effect::new(move |before: Option<u32>| {
        let n = store.fit.get();
        if before.is_some_and(|b| b != n) {
            act(stage, store, |s| {
                (s.moved, s.whole) = (false, true);
                s.glide_to(s.fitted());
            });
            sync_zoom();
        }
        n
    });
    // What else a drawing shows.
    Effect::new(move || {
        store.hover.track();
        store.matches.track();
        store.drafts.with(|d| d.iter().for_each(|e| e.draft.track()));
        store.picking.track();
        request(stage, store);
    });
    Effect::new(move |before: Option<bool>| {
        let dark = store.dark();
        if before.is_some_and(|b| b != dark) {
            // The style sheet answers the new theme from the next frame on.
            request_animation_frame(move || {
                act(stage, store, |s| s.paint = Paint::read());
            });
        }
        dark
    });

    let at = move |e: &web_sys::MouseEvent| {
        let r = canvas.get_untracked().map(|c| c.get_bounding_client_rect());
        let (x, y) = r.map(|r| (r.left(), r.top())).unwrap_or_default();
        Point::new(f64::from(e.client_x()) - x, f64::from(e.client_y()) - y)
    };
    let cursor = RwSignal::new("grab");

    let hover = move |p: Point| {
        let picking = store.picking.with_untracked(Option::is_some);
        let shown = store.shown.get_untracked();
        let seen = act(stage, store, |s| {
            let handle = s.handle_at(p, shown.artifact()).filter(|_| !picking);
            let (node, edge) = handle.map(|n| (Some(n), None)).unwrap_or_else(|| s.under(p));
            let same = (node, edge) == (s.hover, s.hover_edge);
            (s.hover, s.hover_edge) = (node, edge);
            let on = node.is_some()
                || edge.is_some()
                || store.expanded.with_untracked(|e| s.button_at(p, e)).is_some()
                || s.scene.frame_at(s.camera.under(p)).is_some();
            let about = match (node.map(|n| s.scene.nodes[n].what), edge) {
                _ if handle.is_some() => Some(About::Handle),
                (Some(What::Artifact(a)), _) => Some(About::Artifact(a)),
                (Some(What::Domain(d)), _) => Some(About::Domain(d)),
                (None, Some(e)) => Some(About::Links(s.scene.edges[e].links.clone())),
                (None, None) => None,
            };
            // What a card says itself needs no words until the pointer
            // rests there.
            let wait = match (&about, Detail::at(s.camera.zoom)) {
                (Some(About::Artifact(_)), Detail::Cards) => 800,
                (Some(About::Domain(_) | About::Handle), _) => 500,
                _ => 160,
            };
            (same, on, handle.is_some(), about, wait)
        });
        let Some((same, on, handle, about, wait)) = seen else { return };
        let now = match (picking, handle, on) {
            (true, ..) => "crosshair",
            (_, true, _) => "alias",
            (_, _, true) => "pointer",
            _ => "grab",
        };
        // The handle belongs to its card, and still says something else.
        let same = same && (now == "alias") == (cursor.get_untracked() == "alias");
        cursor.set(now);
        if same {
            return;
        }
        no_tip();
        if let Some(about) = about {
            let timer = set_timeout_with_handle(
                move || tip.set(Some(Tip { x: p.x, y: p.y, about })),
                Duration::from_millis(wait),
            );
            tip_timer.set_value(timer.ok());
        }
    };
    let leave = move || {
        no_tip();
        act(stage, store, |s| (s.hover, s.hover_edge) = (None, None));
    };

    let down = move |e: ev::PointerEvent| {
        if e.button() != 0 && e.button() != 1 {
            return;
        }
        let p = at(&e);
        if let Some(c) = canvas.get_untracked() {
            let _ = c.set_pointer_capture(e.pointer_id());
        }
        no_tip();
        let picking = store.picking.with_untracked(Option::is_some);
        let shown = store.shown.get_untracked();
        act(stage, store, |s| {
            // A second finger makes a pinch of what the first one started.
            if e.pointer_type() == "touch" && s.fingers.down(e.pointer_id(), p) {
                (s.drag, s.relating) = (None, None);
                return;
            }
            match s.handle_at(p, shown.artifact()) {
                Some(n) if e.button() == 0 && !picking => s.relating = Some((n, p, None)),
                _ => s.drag = Some((p, p, false)),
            }
        });
    };
    let moved = move |e: ev::PointerEvent| {
        let p = at(&e);
        let pinched = act(stage, store, |s| {
            let pinch = s.fingers.moved(e.pointer_id(), p)?;
            s.camera = s.settled().pinched(&pinch, FARTHEST, NEAREST);
            (s.motion, s.glide) = (None, None);
            s.moved = true;
            Some(())
        });
        if pinched.flatten().is_some() {
            return sync_zoom();
        }
        let busy = act(stage, store, |s| {
            if let Some((from, _, _)) = s.relating {
                let over = s.under(p).0.filter(|&n| n != from && matches!(s.scene.nodes[n].what, What::Artifact(_)));
                s.relating = Some((from, p, over));
                (s.hover, s.hover_edge) = (Some(over.unwrap_or(from)), None);
                return Some("alias");
            }
            let (start, last, panning) = s.drag?;
            let far = panning || (p.x - start.x).hypot(p.y - start.y) > 4.0;
            if far {
                s.camera = s.settled();
                (s.motion, s.glide) = (None, None);
                s.camera.x += p.x - last.x;
                s.camera.y += p.y - last.y;
                s.moved = true;
            }
            s.drag = Some((start, if far { p } else { last }, far));
            far.then_some("grabbing")
        });
        match busy.flatten() {
            Some(now) => {
                cursor.set(now);
                no_tip();
            }
            None => hover(p),
        }
    };
    let up = move |e: ev::PointerEvent| {
        let p = at(&e);
        let shown = store.shown.get_untracked();
        let pair = act(stage, store, |s| {
            s.fingers.up(e.pointer_id());
            let relating = s.relating.take();
            // A pinch left nothing to come up, and is no click either.
            let panned = s.drag.take().map_or(relating.is_none(), |(_, _, far)| far);
            // Where it did not leave the handle, it was a click.
            let drawn = relating.filter(|(from, ..)| s.handle_at(p, shown.artifact()) != Some(*from));
            s.panned = panned || drawn.is_some();
            drawn.and_then(|(from, _, to)| Some((s.scene.nodes[from].key.clone(), s.scene.nodes[to?].key.clone())))
        });
        if let Some((from, to)) = pair.flatten() {
            store.relate(&from, &to);
        }
        hover(p);
    };
    let click = move |e: ev::MouseEvent| {
        // The second click of a double one means what the first chose.
        if e.detail() > 1 {
            return;
        }
        let p = at(&e);
        let hit = act(stage, store, |s| {
            if s.panned {
                return Hit::Nothing;
            }
            let hit = s.hit(p, store);
            s.clicked = match &hit {
                Hit::Artifact(k) => Some(k.clone()),
                _ => None,
            };
            // Nothing moves under the pointer because of what it chose.
            s.moved |= s.clicked.is_some();
            hit
        });
        no_tip();
        match hit {
            Some(Hit::More(k)) => store.expand(&k),
            Some(Hit::Artifact(k)) => store.show(&k),
            Some(Hit::Domain(d)) => store.set_scope(Scope::Domain(d)),
            Some(Hit::Between(a, b)) => store.set_shown(Shown::Between(a, b)),
            Some(Hit::Nothing) | None => {}
        }
    };
    let twice = move |_| {
        if let Some(Some(k)) = act(stage, store, |s| s.clicked.take()) {
            store.focus(&k);
        }
    };
    let ask = move |e: ev::MouseEvent| {
        e.prevent_default();
        no_tip();
        // The key for the menu asks about what is selected.
        let keyed = e.button() != 2;
        let shown = store.shown.get_untracked();
        let p = at(&e);
        let found = act(stage, store, |s| {
            (s.drag, s.relating) = (None, None);
            let n = if keyed { shown.artifact().and_then(|k| s.scene.node(k)) } else { s.under(p).0 }?;
            let n = &s.scene.nodes[n];
            let shows = s.camera.show(n.at);
            matches!(n.what, What::Artifact(_)).then(|| (n.key.clone(), if keyed { shows } else { p }))
        });
        if let Some(Some((key, to))) = found {
            let (x, y) = (f64::from(e.client_x()) - p.x + to.x, f64::from(e.client_y()) - p.y + to.y);
            store.menu.set(Some(Menu { key, x, y }));
        }
    };
    let zoom_by = move |p: Option<Point>, factor: f64, glide: bool| {
        no_tip();
        act(stage, store, |s| {
            let p = p.unwrap_or(Point::new(s.window.w / 2.0, s.window.h / 2.0));
            let to = s.settled().zoomed(p, factor);
            s.moved = true;
            if glide {
                s.glide_to(to);
            } else {
                (s.motion, s.glide) = (None, None);
                s.camera = to;
            }
        });
        sync_zoom();
    };
    let wheel = move |e: ev::WheelEvent| {
        e.prevent_default();
        let lines = if e.delta_mode() == web_sys::WheelEvent::DOM_DELTA_LINE { 18.0 } else { 1.0 };
        if e.shift_key() && !e.ctrl_key() {
            let by = (e.delta_x() + e.delta_y()) * lines;
            act(stage, store, |s| {
                s.camera.x -= by;
                s.moved = true;
            });
            return;
        }
        // A pinch on a touch pad comes as a wheel with Ctrl, in small steps.
        let pace = if e.ctrl_key() { 0.01 } else { 0.0016 };
        zoom_by(Some(at(&e)), (-e.delta_y() * lines * pace).clamp(-0.5, 0.5).exp(), false);
    };

    let key = move |e: ev::KeyboardEvent| {
        if e.ctrl_key() || e.meta_key() || e.alt_key() {
            return;
        }
        let way = match e.key().as_str() {
            "ArrowLeft" => Some(Way::Left),
            "ArrowRight" => Some(Way::Right),
            "ArrowUp" => Some(Way::Up),
            "ArrowDown" => Some(Way::Down),
            _ => None,
        };
        let here = store.shown.get_untracked();
        match (way, e.key().as_str()) {
            (Some(way), _) => {
                let next = act(stage, store, |s| {
                    let from = here.artifact().and_then(|k| s.scene.node(k));
                    let name = |n: usize| s.scene.nodes[n].key.clone();
                    let back = s
                        .came
                        .as_ref()
                        .filter(|(_, w, at)| w.opposite() == way && here.artifact() == Some(at))
                        .and_then(|(k, ..)| s.scene.node(k));
                    let to = match from {
                        Some(n) => back.or_else(|| s.scene.step(n, way)),
                        None => (!s.scene.nodes.is_empty()).then_some(0),
                    }?;
                    s.came = from.map(|n| (name(n), way, name(to)));
                    Some((s.scene.nodes[to].what, name(to)))
                });
                match next.flatten() {
                    Some((What::Artifact(a), k)) => {
                        store.show(&k);
                        // The keys go on from here.
                        store.bring(Part::Graph);
                        let ix = store.now();
                        let a = ix.artifact(a);
                        spoken.set(format!("{}, {}, {}", a.id, a.title, a.status));
                    }
                    Some((What::Domain(_), d)) => spoken.set(d),
                    None => {}
                }
            }
            (None, "Enter") => {
                if let Some(k) = here.artifact() {
                    store.focus(k);
                }
            }
            (None, "Escape") => {
                if act(stage, store, |s| s.relating.take()).flatten().is_none() {
                    return;
                }
                e.stop_propagation();
            }
            (None, "+" | "=") => zoom_by(None, 1.3, true),
            (None, "-") => zoom_by(None, 1.0 / 1.3, true),
            (None, "0") => store.fit.update(|n| *n += 1),
            _ => return,
        }
        e.prevent_default();
    };

    let words = move || store.view.with(summary);
    let hidden = Memo::new(move |_| match store.shown.get() {
        Shown::Artifact(k)
            if store.scope.get() != Scope::Domains
                && store.index.with(|ix| ix.find(&k).is_some())
                && !store.holds(&k) =>
        {
            Some(k)
        }
        _ => None,
    });
    let empty =
        move || store.loaded.get() && store.view.with(|v| matches!(v, Shape::Artifacts(v) if v.nodes.is_empty()));
    let window =
        move || stage.try_with_value(|s| s.as_ref().map(|s| s.window)).flatten().unwrap_or(Size { w: 800.0, h: 600.0 });

    view! {
        <section class="graph" class:picking=move || store.picking.with(Option::is_some) aria-label="Graph">
            <Scopes list />
            <Legend />
            <div class="stage">
                <canvas
                    node_ref=canvas
                    tabindex="0"
                    role="img"
                    aria-label=move || {
                        format!("Graph of {}. The arrow keys move through it, Enter centres it.", words())
                    }
                    style:cursor=move || cursor.get()
                    on:pointerdown=down
                    on:pointermove=moved
                    on:pointerup=up
                    on:pointercancel=move |e| {
                        act(
                            stage,
                            store,
                            |s| {
                                s.fingers.up(e.pointer_id());
                                (s.drag, s.relating) = (None, None);
                            },
                        );
                    }
                    on:pointerleave=move |_| leave()
                    on:click=click
                    on:dblclick=twice
                    on:contextmenu=ask
                    on:wheel=wheel
                    on:keydown=key
                />
                <p class="sr" aria-live="polite">
                    {move || spoken.get()}
                </p>
                <Show when=empty>
                    <div class="empty">
                        <p>"Nothing to show here."</p>
                        <Show when=move || store.filter.with(|f| !f.is_empty())>
                            <button class="button" on:click=move |_| store.filter.set(Default::default())>
                                "Show all"
                            </button>
                        </Show>
                    </div>
                </Show>
                <Show
                    when=move || list.get()
                    fallback=move || {
                        view! {
                            <div class="foot">
                                <span class="summary">{words}</span>
                                <span class="spacer"></span>
                                <div class="group" role="group" aria-label="Zoom">
                                    <button
                                        class="tool"
                                        title="Zoom out (−)"
                                        on:click=move |_| zoom_by(None, 1.0 / 1.4, true)
                                    >
                                        <Icon name="minus" />
                                    </button>
                                    <button
                                        class="tool wide"
                                        title="Fit the window (0)"
                                        on:click=move |_| store.fit.update(|n| *n += 1)
                                    >
                                        {move || format!("{:.0}%", zoom.get() * 100.0)}
                                    </button>
                                    <button class="tool" title="Zoom in (+)" on:click=move |_| zoom_by(None, 1.4, true)>
                                        <Icon name="plus" />
                                    </button>
                                </div>
                            </div>
                        }
                    }
                >
                    <Listing />
                </Show>
                <HelpPane />
                <Viewer />
                {move || store.picking.get().map(|p| view! { <PickBanner picking=p /> })}
                {move || {
                    hidden
                        .get()
                        .map(|k| {
                            let name = k.clone();
                            view! {
                                <div class="banner low">
                                    <span>{name} " is not on this graph."</span>
                                    <button class="link" on:click=move |_| store.unhide(&k)>
                                        "Show it"
                                    </button>
                                </div>
                            }
                        })
                }}
                {move || tip.get().map(|t| view! { <TipBox tip=t window=window() /> })}
            </div>
        </section>
    }
}

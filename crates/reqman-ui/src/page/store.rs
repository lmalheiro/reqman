//! What the page knows, and what its user can do: one set of signals that
//! every part of the page reads, and the actions that change them.

// IMP-UI.SHARE-01: satisfy FDS-TENANT.ENTRY-02 step 7: no edit offered to a reader, the role asked for again, and the unsaved edits of each user kept apart; navigator.rs shows who is signed in
// IMP-UI.WORKSPACE-01: satisfy SDS-VIEW.WORKSPACE-06 the store; the address is in route.rs, the list and the bar at the top in navigator.rs, the outline in outline.rs, the middle in graph.rs, overlay.rs, drawing.rs and help.rs, the panel in reader.rs, editor.rs and passage.rs, with the menu of diagrams in body.rs, and the bar of a narrow window and the keys in mod.rs
// IMP-UI.STEPS-01: satisfy FDS-VIEW.RETURN-01 going back and forth, and keeping the pins; places.rs notes the history and holds the pins, and navigator.rs and pins.rs show them
// IMP-UI.NAVIGATE-01: satisfy FDS-VIEW.NAVIGATE-01 steps 1 to 4, 6 and 7, and the failures; step 5 is in scene.rs and graph.rs
// IMP-UI.KEEP-01: satisfy FDS-EDIT.KEEP-01 the keeping; the undoing is in the session of reqman-editor

use super::drawing::Drawings;
use super::net::{self, Failure};
use crate::builds;
use crate::index::{Index, Match};
use crate::marks::Mark;
use crate::places::{Pins, Place, Step, Trail};
use crate::route::{Around, DEPTH, Direction, Route, Scope, Shown};
use crate::starts;
use crate::view::{self, Domains, Filter, View};
use leptos::prelude::*;
use leptos::task::spawn_local;
use reqman_api::{
    Allowed, Build, Checked, Delete, Document, Draft, Field, Link, Move, Now, Pdf, Problem, Refusal, Requested, Save,
    Saved, SectionText, Spec, User,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue};

#[derive(Clone, Copy)]
pub struct Store {
    /// The specification as the files have it.
    pub index: RwSignal<Arc<Index>>,
    /// Whether the server has sent it yet.
    pub loaded: RwSignal<bool>,
    /// Why the server has nothing to say to this page, if it has not.
    pub away: RwSignal<Option<Failure>>,
    /// The PDF that LaTeX made of it, if there is one, and whether the page
    /// is fetching it.
    pub pdf: RwSignal<Option<Pdf>>,
    pub fetching: RwSignal<bool>,
    /// The last build of it that somebody requested, or the one under way.
    pub build: RwSignal<Option<Build>>,
    /// The one that this page requested, until it has told how that ended.
    requested: StoredValue<Option<u64>>,
    /// The last one whose failure the user has dismissed.
    pub dismissed: RwSignal<u64>,

    pub route: RwSignal<Route>,
    /// The notes of the browser's history.
    pub trail: RwSignal<Trail>,
    /// Whether the browser is on its way back or forth for the page's own
    /// buttons, which wait meanwhile.
    stepping: StoredValue<bool>,
    /// The places that the user pinned.
    pub pins: RwSignal<Pins>,
    pub scope: Memo<Scope>,
    pub shown: Memo<Shown>,
    pub filter: RwSignal<Filter>,
    /// The artifacts whose neighbours the user added to the graph.
    pub expanded: RwSignal<BTreeSet<String>>,
    /// What the graph shows.
    pub view: Memo<Shape>,
    /// How the last graph around an artifact reached.
    reach: StoredValue<(u32, Direction)>,

    pub query: RwSignal<String>,
    pub matches: Memo<Arc<Vec<Match>>>,
    /// The artifact or the domain under the pointer, here or in a list.
    pub hover: RwSignal<Option<String>>,

    pub drafts: RwSignal<Vec<Editing>>,
    /// What the next artifact that the user chooses is for.
    pub picking: RwSignal<Option<Picking>>,
    /// The choice for which a relationship was added. It goes again if
    /// nothing is chosen.
    added: StoredValue<Option<Picking>>,
    pub saving: RwSignal<bool>,

    pub drawings: Drawings,
    /// Those of the help, which are drawn as a new specification draws them.
    pub examples: Drawings,
    /// The page of the help that the user read last.
    read: StoredValue<Option<String>>,
    /// The drawing that shows in the place of the graph.
    pub viewing: RwSignal<Option<Viewing>>,
    /// The line of that drawing that the user chose in its picture.
    pub chosen: RwSignal<Option<u32>>,
    /// Whether a drawing shows there as soon as the cursor is in its source,
    /// in the form that is open.
    pub beside: RwSignal<bool>,
    /// Which drawing of its text the cursor goes to in the form that opens.
    pub aim: RwSignal<Option<usize>>,
    /// The text that the user goes to for something in it.
    pub landing: RwSignal<Option<(Shown, Goal)>>,

    /// The artifact that the pointer carries over the outline, and the place
    /// where it would drop it.
    pub carried: RwSignal<Option<Carried>>,
    pub drop: RwSignal<Option<reqman_api::Place>>,

    /// The artifact whose choices are open, and where.
    pub menu: RwSignal<Option<Menu>>,
    /// The part of an artifact's form that should come into view.
    pub turn: RwSignal<Option<Turn>>,
    pub dialog: RwSignal<Option<Dialog>>,
    pub notices: RwSignal<Vec<Notice>>,
    pub tab: RwSignal<Tab>,
    pub theme: RwSignal<Theme>,
    /// Whether the system asks for a dark page.
    system_dark: RwSignal<bool>,
    /// Goes up when the graph should fit the window again.
    pub fit: RwSignal<u32>,
    /// What lies in front in a narrow window, and the list or the graph
    /// behind it.
    over: RwSignal<bool>,
    under: RwSignal<Part>,

    /// The owner of what outlives the part of the page that made it.
    owner: StoredValue<Owner>,
    numbers: StoredValue<u32>,
}

/// A part of the page. A narrow window shows one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The outline of the document, the changes and the problems.
    List,
    /// The graph, or the drawing that shows in its place.
    Graph,
    /// What is open beside the graph.
    Panel,
}

/// The windows that show one part at a time, as `style.css` has it.
const NARROW: &str = "(max-width: 899px)";

pub fn narrow() -> bool {
    window().match_media(NARROW).ok().flatten().is_some_and(|m| m.matches())
}

/// What the graph shows, of either sort.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Domains(Arc<Domains>),
    Artifacts(Arc<View>),
}

impl Shape {
    /// How many artifacts of each type the scope holds.
    pub fn types(&self) -> &[usize] {
        match self {
            Shape::Domains(d) => &d.types,
            Shape::Artifacts(v) => &v.types,
        }
    }
}

/// An artifact open for editing, or a text that a section has of its own.
#[derive(Clone, Copy)]
pub struct Editing {
    /// Where it shows: the artifact, a new one, or the section's text.
    pub shown: RwSignal<Shown>,
    /// What the files held when the edit started.
    pub was: RwSignal<Document>,
    pub draft: RwSignal<Draft>,
    /// What the server last said of the draft, and whether the draft changed
    /// since it was asked.
    pub checked: RwSignal<Option<Checked>>,
    pub stale: RwSignal<bool>,
    /// Whether the user said where it goes, so that no proposal moves it.
    pub placed: RwSignal<bool>,
}

/// An artifact that the pointer carries over the outline, and where that is.
#[derive(Clone, Debug, PartialEq)]
pub struct Carried {
    pub key: String,
    pub x: f64,
    pub y: f64,
}

impl Editing {
    pub fn is(&self, shown: &Shown) -> bool {
        self.shown.with_untracked(|s| s == shown)
    }

    pub fn changed(&self) -> bool {
        self.draft.with(|d| self.was.with(|w| w.draft != *d))
    }

    pub fn changed_now(&self) -> bool {
        self.draft.with_untracked(|d| self.was.with_untracked(|w| w.draft != *d))
    }

    /// How a list names it.
    pub fn name(&self) -> String {
        match self.shown.get() {
            Shown::Artifact(k) => k,
            Shown::Passage(_, None) => "Title of a section".to_string(),
            Shown::Passage(_, Some(_)) => "Text of a section".to_string(),
            _ => self.draft.with(|d| match (d.prefix.as_str(), d.subid.as_str()) {
                ("", _) => "New artifact".to_string(),
                (p, "") => format!("New {p}"),
                (p, s) => format!("{p}-{s}"),
            }),
        }
    }

    /// How a sentence names it.
    pub fn in_words(&self) -> String {
        let section = || self.was.with(|w| w.draft.title.text.clone());
        match self.shown.get() {
            Shown::Passage(_, None) => format!("the title of “{}”", section()),
            Shown::Passage(_, Some(_)) => format!("the text of “{}”", section()),
            _ => self.name(),
        }
    }
}

/// The field that waits for an artifact to be chosen on the graph, or in any
/// list.
#[derive(Clone, Debug, PartialEq)]
pub struct Picking {
    pub shown: Shown,
    pub field: Field,
}

/// A drawing that shows large.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Viewing {
    /// Names the drawing, whatever its source says now.
    pub name: String,
    pub source: String,
    /// The artifact that holds it, and which drawing of its text it is.
    pub key: Option<String>,
    pub at: usize,
    /// The line of it that the cursor is in, while it is edited.
    pub line: Option<u32>,
    /// Where it stands, if the text beside it only refers to it.
    pub cited: Option<Cited>,
    /// Whether it is an example of the help, over which it then shows.
    pub help: bool,
}

/// What the user goes to in a text.
#[derive(Clone, Debug, PartialEq)]
pub enum Goal {
    /// The figure or the table of this label.
    Float(String),
    /// One of the artifact's problems, by its position.
    Problem(usize),
}

/// A field of an artifact's form, and the passage of it if it is the body.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub shown: Shown,
    pub field: Field,
    pub span: Option<(usize, usize)>,
}

/// What a text refers to that stands in another one.
#[derive(Clone, Debug, PartialEq)]
pub struct Cited {
    /// As the server's HTML names it.
    pub label: String,
    pub caption: String,
    pub home: Shown,
}

/// An artifact, and the point of the page where its choices open.
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub key: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    Delete(String),
    /// Where an artifact should go.
    Move(String),
    /// The artifact changed in its file while it was edited.
    Conflict {
        shown: Shown,
        message: String,
        current: Box<Document>,
    },
    Discard(Shown),
    /// Whether LaTeX may draw, or build the PDF, though nothing holds it to its
    /// files, for this reason.
    Allow {
        why: String,
        build: bool,
    },
    /// Edits are not saved, and their user signs out.
    Leave,
    /// The skills for coding agents.
    Skills,
    Keys,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub id: u32,
    pub text: String,
    pub bad: bool,
    /// Whether it offers to undo what it says.
    pub undo: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Sections,
    Changes,
    Problems,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    System,
    Light,
    Dark,
}

/// A draft as the browser keeps it, for a page that was closed.
#[derive(Serialize, Deserialize)]
struct Kept {
    key: Option<String>,
    was: Document,
    draft: Draft,
    #[serde(default)]
    placed: bool,
}

const THEME: &str = "reqman-theme";
/// Where the tab keeps the notes of its history.
const TRAIL: &str = "reqman-trail";

pub fn local_storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

pub fn kept(name: &str) -> Option<String> {
    local_storage()?.get_item(name).ok().flatten()
}

pub fn keep(name: &str, value: &str) {
    if let Some(s) = local_storage() {
        let _ = s.set_item(name, value);
    }
}

/// Has the browser save a file, as it does with one that a link offers.
fn save_as(file: &web_sys::Blob, name: &str) {
    let Ok(address) = web_sys::Url::create_object_url_with_blob(file) else { return };
    if let (Ok(link), Some(body)) = (document().create_element("a"), document().body()) {
        let link: web_sys::HtmlAnchorElement = link.unchecked_into();
        link.set_href(&address);
        link.set_download(name);
        // Some browsers follow only what is in the page.
        let _ = body.append_child(&link);
        link.click();
        link.remove();
    }
    // The browser reads it after this.
    let gone = move || {
        let _ = web_sys::Url::revoke_object_url(&address);
    };
    set_timeout(gone, Duration::from_secs(60));
}

fn refused(why: &str) -> Failure {
    Failure::Refused(Refusal { message: why.to_string(), ..Default::default() })
}

pub fn store() -> Store {
    expect_context::<Store>()
}

/// The number that the page gave the entry of the browser's history that the
/// browser is at.
fn entry_number() -> Option<u64> {
    let state = window().history().ok()?.state().ok()?;
    state.as_f64().filter(|n| n.is_finite() && *n >= 0.0).map(|n| n as u64)
}

/// Gives the entry that the browser is at its number, and keeps its address.
fn number_entry(number: u64) {
    if let Ok(h) = window().history() {
        let _ = h.replace_state_with_url(&JsValue::from_f64(number as f64), "", None);
    }
}

/// Whether the specification holds a place.
fn holds(ix: &Index, place: &Place) -> bool {
    match place {
        Place::Artifact(key) => ix.find(key).is_some(),
        Place::Section(name) => ix.section(name).is_some(),
    }
}

impl Store {
    pub fn new() -> Store {
        let index = RwSignal::new(Arc::new(Index::default()));
        let start = Route::parse(&location().hash().unwrap_or_default());
        // The notes of the history go on where the tab left them, if it is
        // loaded again.
        let kept_trail = window().session_storage().ok().flatten().and_then(|s| s.get_item(TRAIL).ok().flatten());
        let mut trail = kept_trail
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_else(|| Trail::starting_at(js_sys::Date::now() as u64));
        if let Some(n) = trail.begin(entry_number(), Place::of(&start.show)) {
            number_entry(n);
        }
        let route = RwSignal::new(start);
        let scope = Memo::new(move |_| route.with(|r| r.scope.clone()));
        let shown = Memo::new(move |_| route.with(|r| r.show.clone()));
        let filter = RwSignal::new(Filter::default());
        let expanded = RwSignal::new(BTreeSet::new());
        let query = RwSignal::new(String::new());
        let dark = window().match_media("(prefers-color-scheme: dark)").ok().flatten();
        let store = Store {
            index,
            loaded: RwSignal::new(false),
            away: RwSignal::new(None),
            pdf: RwSignal::new(None),
            fetching: RwSignal::new(false),
            build: RwSignal::new(None),
            requested: StoredValue::new(None),
            dismissed: RwSignal::new(0),
            route,
            trail: RwSignal::new(trail),
            stepping: StoredValue::new(false),
            pins: RwSignal::new(Pins::default()),
            scope,
            shown,
            filter,
            expanded,
            view: Memo::new(move |_| {
                let ix = index.get();
                filter.with(|f| match scope.get() {
                    Scope::Domains => Shape::Domains(Arc::new(view::domains(&ix, f))),
                    scope => Shape::Artifacts(Arc::new(view::select(&ix, &scope, f, &expanded.get()))),
                })
            }),
            reach: StoredValue::new((DEPTH, Direction::Both)),
            query,
            matches: Memo::new(move |_| Arc::new(query.with(|q| index.with(|ix| ix.search(q))))),
            hover: RwSignal::new(None),
            drafts: RwSignal::new(Vec::new()),
            picking: RwSignal::new(None),
            added: StoredValue::new(None),
            saving: RwSignal::new(false),
            drawings: Drawings::new(false),
            examples: Drawings::new(true),
            read: StoredValue::new(None),
            viewing: RwSignal::new(None),
            chosen: RwSignal::new(None),
            beside: RwSignal::new(true),
            aim: RwSignal::new(None),
            landing: RwSignal::new(None),
            carried: RwSignal::new(None),
            drop: RwSignal::new(None),
            menu: RwSignal::new(None),
            turn: RwSignal::new(None),
            dialog: RwSignal::new(None),
            notices: RwSignal::new(Vec::new()),
            tab: RwSignal::new(Tab::Sections),
            theme: RwSignal::new(match kept(THEME).as_deref() {
                Some("light") => Theme::Light,
                Some("dark") => Theme::Dark,
                _ => Theme::System,
            }),
            system_dark: RwSignal::new(dark.is_some_and(|m| m.matches())),
            fit: RwSignal::new(0),
            over: RwSignal::new(true),
            under: RwSignal::new(Part::Graph),
            owner: StoredValue::new(Owner::current().unwrap_or_default()),
            numbers: StoredValue::new(0),
        };
        store.keep_trail();
        Effect::new(move || {
            let name = if store.dark() { "dark" } else { "light" };
            if let Some(e) = document().document_element() {
                let _ = e.set_attribute("data-theme", name);
            }
        });
        // An artifact is chosen on the graph or in the list, and the form
        // goes on with it.
        Effect::new(move |before: Option<bool>| {
            let picking = store.picking.with(Option::is_some);
            if before.is_some_and(|b| b != picking) {
                store.bring(if picking { Part::Graph } else { Part::Panel });
            }
            picking
        });
        // An edit that changed nothing ends when the user turns elsewhere.
        Effect::new(move || {
            let shown = store.shown.get();
            let held = |s: Shown| matches!(s, Shown::Artifact(_) | Shown::Passage(..));
            let idle = |e: &Editing| !e.is(&shown) && !e.changed_now() && held(e.shown.get_untracked());
            if store.drafts.with_untracked(|d| d.iter().any(idle)) {
                store.drafts.update(|d| d.retain(|e| !idle(e)));
            }
            // So does the way to something in a text, or in a form.
            if store.landing.with_untracked(|l| l.as_ref().is_some_and(|(home, _)| *home != shown)) {
                store.landing.set(None);
            }
            if store.turn.with_untracked(|t| t.as_ref().is_some_and(|t| t.shown != shown)) {
                store.turn.set(None);
            }
        });
        store
    }

    pub fn now(self) -> Arc<Index> {
        self.index.get_untracked()
    }

    /// Whether the page offers its user to edit the specification, which
    /// takes the server's word.
    pub fn writes(self) -> bool {
        self.loaded.get() && self.index.with(|ix| ix.writes())
    }

    pub fn number(self) -> u32 {
        self.numbers.update_value(|n| *n += 1);
        self.numbers.get_value()
    }

    // The theme.

    pub fn dark(self) -> bool {
        match self.theme.get() {
            Theme::System => self.system_dark.get(),
            t => t == Theme::Dark,
        }
    }

    pub fn system_turned(self, dark: bool) {
        self.system_dark.set(dark);
    }

    pub fn turn_theme(self) {
        let theme = if self.dark() { Theme::Light } else { Theme::Dark };
        keep(THEME, if theme == Theme::Dark { "dark" } else { "light" });
        self.theme.set(theme);
    }

    // Where the user is.

    /// Brings a part of the page to the front, where the window shows one at
    /// a time.
    pub fn bring(self, part: Part) {
        if part != Part::Panel {
            self.under.set(part);
        }
        self.over.set(part == Part::Panel);
    }

    /// The part in front. Closing the panel leads back to what it came over.
    pub fn front(self) -> Part {
        if self.over.get() && self.shown.with(|s| *s != Shown::Nothing) { Part::Panel } else { self.under.get() }
    }

    /// Goes to a place, and leaves the last one to the browser's back button.
    pub fn go(self, route: Route) {
        self.turn_to(route, true);
    }

    /// Goes to a place in the last one's stead.
    pub fn replace(self, route: Route) {
        self.turn_to(route, false);
    }

    fn turn_to(self, route: Route, push: bool) {
        let route =
            self.index.with_untracked(|ix| route.renamed(|k| ix.renamed(k).map(str::to_string))).unwrap_or(route);
        if self.route.with_untracked(|r| *r == route) {
            return;
        }
        let address = format!("#{route}");
        // Each entry that the page adds carries its number, with which the
        // notes know it again when the browser comes back to it.
        let place = Place::of(&route.show);
        let mut number = 0;
        self.trail.update(|t| number = if push { t.add(place) } else { t.replace(place) });
        if let Ok(h) = window().history() {
            let number = JsValue::from_f64(number as f64);
            let _ = if push {
                h.push_state_with_url(&number, "", Some(&address))
            } else {
                h.replace_state_with_url(&number, "", Some(&address))
            };
        }
        self.keep_trail();
        self.arrive(route);
    }

    /// Follows the address that the browser went to.
    pub fn follow_address(self) {
        let route = Route::parse(&location().hash().unwrap_or_default());
        let mut typed = None;
        self.trail.update(|t| typed = t.arrive(entry_number(), Place::of(&route.show)));
        if let Some(n) = typed {
            number_entry(n);
        }
        self.keep_trail();
        self.stepping.set_value(false);
        let opens = self.shown.with_untracked(|s| *s != route.show);
        self.bring(if opens { Part::Panel } else { Part::Graph });
        // An address of before a rename goes on to the artifact's new key.
        match self.index.with_untracked(|ix| route.renamed(|k| ix.renamed(k).map(str::to_string))) {
            Some(now) => self.replace(now),
            None => self.arrive(route),
        }
    }

    fn keep_trail(self) {
        if let Some(s) = window().session_storage().ok().flatten() {
            let _ = self.trail.with_untracked(|t| serde_json::to_string(t).map(|text| s.set_item(TRAIL, &text)));
        }
    }

    /// Where the page's button that goes back, or forward, leads.
    pub fn way(self, forward: bool) -> Option<Step> {
        let ix = self.index.get();
        self.trail.with(|t| {
            let holds = |p: &Place| holds(&ix, p);
            if forward { t.forward(holds) } else { t.back(holds) }
        })
    }

    /// Goes back to the place before, or forward to the one after, along the
    /// browser's history.
    pub fn step(self, forward: bool) {
        if self.stepping.get_value() {
            return;
        }
        let Some(step) = untrack(|| self.way(forward)) else { return };
        self.stepping.set_value(true);
        // Where the browser no longer has the entry, it goes nowhere.
        set_timeout(move || self.stepping.set_value(false), Duration::from_secs(1));
        if let Ok(h) = window().history() {
            let _ = h.go_with_delta(step.by);
        }
    }

    /// Displays a place, as a list does.
    pub fn visit(self, place: &Place) {
        match place {
            Place::Artifact(key) => self.show(key),
            Place::Section(_) => self.set_shown(place.shown()),
        }
    }

    /// Pins a place after the others, or unpins it if it is pinned.
    pub fn toggle_pin(self, place: Place) {
        self.pins.update(|p| p.toggle(place));
        self.keep_pins();
    }

    pub fn unpin(self, place: &Place) {
        self.pins.update(|p| p.remove(place));
        self.keep_pins();
    }

    fn keep_pins(self) {
        let Some(s) = local_storage() else { return };
        let shelf = self.shelf_of("pins");
        let _ = self
            .pins
            .with_untracked(|p| if p.is_empty() { s.remove_item(&shelf) } else { s.set_item(&shelf, &p.write()) });
    }

    fn arrive(self, route: Route) {
        if let Scope::Around(a) = &route.scope {
            self.reach.set_value((a.depth, a.direction));
        }
        if self.route.with_untracked(|r| r.scope != route.scope) && !self.expanded.with_untracked(BTreeSet::is_empty) {
            self.expanded.set(BTreeSet::new());
        }
        if self.route.with_untracked(|r| *r != route) {
            self.route.set(route);
        }
    }

    pub fn set_scope(self, scope: Scope) {
        self.bring(Part::Graph);
        let show = self.shown.get_untracked();
        self.go(Route { scope, show, help: None });
    }

    // The help, which shows in the place of the graph.

    /// The page of the help that shows, by its name.
    pub fn help(self) -> Option<String> {
        self.route.with(|r| r.help.clone())
    }

    /// Opens a page of the help. What is open beside it stays.
    pub fn open_help(self, page: &str) {
        self.read.set_value(Some(page.to_string()));
        self.bring(Part::Graph);
        self.go(Route { help: Some(page.to_string()), ..self.route.get_untracked() });
    }

    /// Opens the help at the page read last, or else at its first.
    pub fn open_help_again(self) {
        let first = || self.index.with_untracked(|ix| ix.spec.help.pages.first().map(|p| p.name.clone()));
        let page = untrack(|| self.help()).or_else(|| self.read.get_value()).or_else(first);
        if let Some(page) = page {
            self.open_help(&page);
        }
    }

    /// Gives its place back to the graph.
    pub fn close_help(self) {
        self.go(Route { help: None, ..self.route.get_untracked() });
        if self.shown.with_untracked(|s| *s != Shown::Nothing) {
            self.bring(Part::Panel);
        }
    }

    /// Closes the help for a drawing that takes its place.
    pub fn leave_help(self) {
        if self.route.with_untracked(|r| r.help.is_some()) {
            self.replace(Route { help: None, ..self.route.get_untracked() });
        }
    }

    /// Whether a drawing shows large. The help lies over one of a text.
    pub fn enlarges(self) -> bool {
        let help = self.route.with_untracked(|r| r.help.is_some());
        self.viewing.with_untracked(|v| v.as_ref().is_some_and(|v| v.help == help))
    }

    /// Opens something beside the graph.
    pub fn set_shown(self, show: Shown) {
        if show != Shown::Nothing {
            self.bring(Part::Panel);
        }
        self.go(Route { show, ..self.route.get_untracked() });
    }

    /// The same in the stead of what is open there.
    fn replace_shown(self, show: Shown) {
        self.replace(Route { show, ..self.route.get_untracked() });
    }

    /// Whether the graph shows an artifact.
    pub fn holds(self, key: &str) -> bool {
        let Some(i) = self.now().find(key) else { return false };
        self.view.with(|v| match v {
            Shape::Domains(_) => false,
            Shape::Artifacts(v) => v.nodes.binary_search_by_key(&i, |n| n.artifact).is_ok(),
        })
    }

    /// Opens an artifact beside the graph, and turns the graph to it if it
    /// shows another part of the specification. Where a field waits for an
    /// artifact, it takes this one instead.
    pub fn show(self, key: &str) {
        if self.pick(key) {
            return;
        }
        self.bring(Part::Panel);
        let mut route = self.route.get_untracked();
        route.show = Shown::Artifact(key.to_string());
        if let (Some(a), false) = (self.now().get(key), untrack(|| self.holds(key))) {
            route.scope = match route.scope {
                Scope::Around(around) => Scope::Around(Around { key: key.to_string(), ..around }),
                Scope::Everything => Scope::Everything,
                _ => Scope::Domain(a.domain.clone()),
            };
        }
        self.go(route);
    }

    /// Opens the text that holds a figure or a table, with that in view.
    pub fn land(self, at: &Cited) {
        if at.home.artifact().is_some_and(|key| self.pick(key)) {
            return;
        }
        self.landing.set(Some((at.home.clone(), Goal::Float(at.label.clone()))));
        match &at.home {
            Shown::Artifact(key) => self.show(key),
            home => self.set_shown(home.clone()),
        }
    }

    /// Opens an artifact with one of its problems in view: in its form, if
    /// that is open.
    pub fn show_problem(self, key: &str, at: usize) {
        if self.pick(key) {
            return;
        }
        let shown = Shown::Artifact(key.to_string());
        match (untrack(|| self.editing(&shown)), self.now().get(key).and_then(|a| a.problems.get(at))) {
            (Some(_), Some(p)) => self.turn.set(Some(Turn { shown, field: p.field, span: p.span })),
            _ => self.landing.set(Some((shown, Goal::Problem(at)))),
        }
        self.show(key);
    }

    /// Turns the graph to an artifact and those around it.
    pub fn focus(self, key: &str) {
        self.bring(Part::Graph);
        let (depth, direction) = self.reach.get_value();
        self.go(Route {
            scope: Scope::Around(Around { key: key.to_string(), depth, direction }),
            show: match self.shown.get_untracked() {
                // What is being edited stays open.
                s @ (Shown::New(_) | Shown::Passage(..)) => s,
                _ => Shown::Artifact(key.to_string()),
            },
            help: None,
        });
    }

    /// Adds the neighbours of an artifact to the graph, or takes them away.
    pub fn expand(self, key: &str) {
        self.expanded.update(|e| {
            if !e.remove(key) {
                e.insert(key.to_string());
            }
        });
    }

    /// Goes to the next artifact that the search found, or to the one before.
    pub fn step_match(self, forward: bool) {
        let ix = self.now();
        let found = self.matches.get_untracked();
        if found.is_empty() {
            return;
        }
        let here = self.shown.get_untracked();
        let at = here.artifact().and_then(|k| ix.find(k)).and_then(|i| found.iter().position(|m| m.artifact == i));
        let next = match (at, forward) {
            (Some(i), true) => (i + 1) % found.len(),
            (Some(i), false) => (i + found.len() - 1) % found.len(),
            (None, _) => 0,
        };
        self.show(&ix.artifact(found[next].artifact).key);
    }

    /// Lets the filters through what hides an artifact.
    pub fn unhide(self, key: &str) {
        let Some(prefix) = self.now().get(key).map(|a| a.prefix.clone()) else { return };
        self.filter.update(|f| {
            f.types.remove(&prefix);
            f.mark = None;
        });
        if !untrack(|| self.holds(key)) {
            self.focus(key);
        }
    }

    pub fn set_mark(self, mark: Option<Mark>) {
        self.filter.update(|f| f.mark = mark);
    }

    // What the server knows.

    pub fn load(self) {
        spawn_local(async move {
            match net::get::<Spec>("spec").await {
                Ok(spec) => self.take(spec),
                Err(e) => self.lost(e),
            }
        });
    }

    pub fn reload(self) {
        spawn_local(async move {
            match net::get::<Spec>("spec/fresh").await {
                Ok(spec) => {
                    self.take(spec);
                    self.notify("The files were read again.");
                }
                Err(e) => self.lost(e),
            }
        });
    }

    /// Asks whether the files changed, or what the user may do with them, and
    /// takes what they say now.
    pub fn poll(self) {
        if document().hidden() || self.saving.get_untracked() {
            return;
        }
        spawn_local(async move {
            match net::get::<Now>("revision").await {
                Ok(now) => {
                    self.found();
                    self.knows_pdf(&now.pdf);
                    self.knows_build(&now.build);
                    let ix = self.now();
                    let name = |u: &Option<User>| u.as_ref().map(|u| u.name.clone());
                    if self.loaded.get_untracked() && name(&now.user) != name(&ix.spec.user) {
                        // Somebody else signed in, in another tab. What is
                        // open here is not theirs.
                        let _ = location().reload();
                    } else if (now.revision, &now.user) != (ix.spec.revision, &ix.spec.user) {
                        self.load();
                    }
                }
                Err(e) => self.lost(e),
            }
        });
    }

    fn knows_pdf(self, pdf: &Option<Pdf>) {
        if self.pdf.with_untracked(|p| p != pdf) {
            self.pdf.set(pdf.clone());
        }
    }

    // IMP-UI.BUILD-01: satisfy FDS-VIEW.BUILD-01 partial: of step 1, the request; the notice at the end, and the end of the build under way; builds.rs has the words, and navigator.rs shows them
    /// Has the PDF built from the files as they are now.
    pub fn build_pdf(self) {
        spawn_local(async move {
            match net::post::<_, Requested>("build", &()).await {
                Ok(Requested::Build(build)) => {
                    self.requested.set_value(Some(build.number));
                    self.knows_build(&Some(build));
                }
                Ok(Requested::Asks(why)) => self.dialog.set(Some(Dialog::Allow { why, build: true })),
                Err(e) => self.failed(&e),
            }
        });
    }

    /// Ends the build that is under way.
    pub fn stop_build(self) {
        spawn_local(async move {
            match net::post::<_, Option<Build>>("build/stop", &()).await {
                Ok(build) => self.knows_build(&build),
                Err(e) => self.failed(&e),
            }
        });
    }

    fn knows_build(self, build: &Option<Build>) {
        if self.build.with_untracked(|b| b != build) {
            self.build.set(build.clone());
        }
        // Whoever requested it reads how it ended.
        let requested = self.requested.get_value();
        let mine = build.as_ref().filter(|b| requested == Some(b.number));
        if let Some((words, mends)) = mine.and_then(|b| builds::outcome(&b.stage)) {
            self.requested.set_value(None);
            self.say(words, mends, false);
        }
    }

    /// Asks the desktop client around the page for another specification, or
    /// none, through the channel of its web view. The client replaces the
    /// page, so what is not saved is kept first.
    pub fn ask_desktop(self, ask: &reqman_api::Ask) {
        self.keep_drafts();
        let Ok(text) = serde_json::to_string(ask) else { return };
        let ipc = js_sys::Reflect::get(&window(), &JsValue::from_str("ipc")).ok().filter(|i| i.is_object());
        let post = ipc.as_ref().and_then(|i| js_sys::Reflect::get(i, &JsValue::from_str("postMessage")).ok());
        match (ipc, post.and_then(|p| p.dyn_into::<js_sys::Function>().ok())) {
            (Some(ipc), Some(post)) if post.call1(&ipc, &JsValue::from_str(&text)).is_ok() => {}
            _ => self.say("The window around this page did not take the request.".to_string(), true, false),
        }
    }

    /// Fetches the PDF, and has the browser save it.
    pub fn download(self) {
        let Some(pdf) = self.pdf.get_untracked() else { return };
        if self.fetching.get_untracked() {
            return;
        }
        self.fetching.set(true);
        spawn_local(async move {
            let got = net::file("pdf").await;
            self.fetching.set(false);
            match got {
                Ok(file) => save_as(&file, &pdf.name),
                Err(e) => self.failed(&e),
            }
        });
    }

    fn lost(self, e: Failure) {
        if self.away.with_untracked(|a| a.as_ref() != Some(&e)) {
            self.away.set(Some(e));
        }
    }

    fn found(self) {
        if self.away.with_untracked(Option::is_some) {
            self.away.set(None);
        }
    }

    /// Signs the user out, after a question if edits are not saved.
    pub fn sign_out(self) {
        if self.unsaved().is_empty() { self.leave(true) } else { self.dialog.set(Some(Dialog::Leave)) }
    }

    /// Signs the user out. The browser keeps the edits that are not saved for
    /// when they come back, or forgets them.
    pub fn leave(self, keep: bool) {
        spawn_local(async move {
            match net::post::<_, ()>("leave", &()).await {
                // Whose session ended meanwhile is out already.
                Ok(()) | Err(Failure::SignedOut) => {
                    if !keep {
                        self.drafts.set(Vec::new());
                    }
                    self.keep_drafts();
                    let _ = location().replace("/");
                }
                Err(e) => self.failed(&e),
            }
        });
    }

    fn take(self, spec: Spec) {
        self.found();
        document().set_title(&format!("{} · reqman", spec.title));
        let wrote = self.loaded.get_untracked().then(|| self.now().writes());
        self.knows_pdf(&spec.pdf);
        self.knows_build(&spec.build);
        self.index.set(Arc::new(Index::new(spec)));
        if wrote.is_none() {
            self.pins.set(kept(&self.shelf_of("pins")).map(|t| Pins::read(&t)).unwrap_or_default());
            self.loaded.set(true);
        }
        // What names an artifact by a key of before a rename follows it.
        let ix = self.now();
        let renamed = |k: &str| ix.renamed(k).map(str::to_string);
        let mut pins = self.pins.get_untracked();
        let place = |p: &Place| match p {
            Place::Artifact(k) => renamed(k).map(Place::Artifact),
            Place::Section(_) => None,
        };
        if pins.follow(place) {
            self.pins.set(pins);
            self.keep_pins();
        }
        if let Some(now) = self.route.with_untracked(|r| r.renamed(renamed)) {
            self.replace(now);
        }
        // A reader who becomes an author finds what they left as one.
        let again = wrote == Some(false) && self.now().writes() && self.drafts.with_untracked(Vec::is_empty);
        if wrote.is_none() || again {
            self.restore();
        }
    }

    // Edits.

    pub fn editing(self, shown: &Shown) -> Option<Editing> {
        self.drafts.with(|d| d.iter().find(|e| e.is(shown)).copied())
    }

    fn open(self, shown: Shown, was: Document, draft: Draft) -> Editing {
        let e = self.owner.with_value(|o| {
            o.with(|| Editing {
                shown: RwSignal::new(shown.clone()),
                was: RwSignal::new(was),
                draft: RwSignal::new(draft),
                checked: RwSignal::new(None),
                stale: RwSignal::new(true),
                placed: RwSignal::new(false),
            })
        });
        self.drafts.update(|d| {
            d.retain(|e| !e.is(&shown));
            d.push(e);
        });
        e
    }

    /// The edit of an artifact, or of a section's own text, opened if it is
    /// not.
    async fn opened(self, shown: &Shown) -> Option<Editing> {
        // No key that a reader presses opens a form.
        if !self.now().writes() {
            return None;
        }
        if let Some(e) = untrack(|| self.editing(shown)) {
            return Some(e);
        }
        let got = match shown {
            Shown::Artifact(key) => net::get::<Document>(&format!("artifact/{key}")).await,
            Shown::Passage(section, at) => {
                net::get::<SectionText>(&format!("section/{section}")).await.and_then(|mut text| match at {
                    None => Ok(text.heading),
                    Some(n) if *n < text.passages.len() => text.passages.swap_remove(*n).document.ok_or_else(|| {
                        refused("Something else stands in this text, such as an artifact: edit it in its file.")
                    }),
                    Some(_) => Err(refused("The section no longer holds this text.")),
                })
            }
            _ => return None,
        };
        match got {
            Ok(doc) => {
                let draft = doc.draft.clone();
                Some(self.open(shown.clone(), doc, draft))
            }
            Err(e) => {
                self.failed(&e);
                None
            }
        }
    }

    /// Opens an artifact for editing.
    pub fn edit(self, key: &str) {
        self.edit_with(key, |_| {});
    }

    /// Opens an artifact for editing, with the cursor at one of its drawings.
    pub fn edit_drawing(self, key: &str, at: usize) {
        self.aim.set(Some(at));
        self.beside.set(true);
        self.edit(key);
    }

    /// Opens an artifact for editing, where a problem lies.
    pub fn edit_problem(self, key: &str, p: &Problem) {
        self.turn.set(Some(Turn { shown: Shown::Artifact(key.to_string()), field: p.field, span: p.span }));
        self.edit(key);
    }

    /// Gives its place back to the graph.
    pub fn close_drawing(self) {
        if self.viewing.with_untracked(|v| v.as_ref().is_some_and(|v| v.line.is_some())) {
            self.beside.set(false);
        }
        let help = self.viewing.with_untracked(|v| v.as_ref().is_some_and(|v| v.help));
        self.viewing.set(None);
        self.bring(if help { Part::Graph } else { Part::Panel });
    }

    /// Shows a drawing in the place of the graph, or the graph again if it
    /// shows already.
    pub fn view_drawing(self, v: Viewing) {
        let again = self.viewing.with_untracked(|now| now.as_ref().is_some_and(|now| now.name == v.name));
        if !v.help {
            self.leave_help();
        }
        // In a narrow window, it was behind.
        let close = again && !narrow();
        self.viewing.set((!close).then_some(v));
        self.bring(Part::Graph);
    }

    /// Opens a text that a section has of its own for editing: a passage, or
    /// its title.
    pub fn edit_own(self, section: &str, passage: Option<usize>) {
        self.edit_at(Shown::Passage(section.to_string(), passage), |_| {});
    }

    /// Opens the first text of a section for editing.
    pub fn edit_section(self, section: &str) {
        if !self.now().writes() {
            return;
        }
        let section = section.to_string();
        spawn_local(async move {
            match net::get::<SectionText>(&format!("section/{section}")).await {
                Ok(text) => self.edit_own(&section, text.passages.iter().position(|p| p.document.is_some())),
                Err(e) => self.failed(&e),
            }
        });
    }

    /// Opens an artifact for editing, with a change made to it already.
    pub fn edit_with(self, key: &str, change: impl FnOnce(&mut Draft) + 'static) {
        self.edit_at(Shown::Artifact(key.to_string()), change);
    }

    fn edit_at(self, shown: Shown, change: impl FnOnce(&mut Draft) + 'static) {
        self.menu.set(None);
        spawn_local(async move {
            if let Some(e) = self.opened(&shown).await {
                let mut draft = e.draft.get_untracked();
                change(&mut draft);
                if e.draft.with_untracked(|d| *d != draft) {
                    e.draft.set(draft);
                }
                self.stop_picking();
                match &shown {
                    Shown::Artifact(key) => self.show(key),
                    _ => self.set_shown(shown),
                }
            } else {
                self.aim.set(None);
                self.turn.set(None);
            }
        });
    }

    /// Joins two artifacts as those of their types usually are: opens the one
    /// that points at the other, with the relationship in its draft.
    pub fn relate(self, a: &str, b: &str) {
        let ix = self.now();
        let (Some(a), Some(b)) = (ix.get(a), ix.get(b)) else { return };
        let (from, kind, to) = starts::usual_link(&ix, a, b);
        let held = |l: &Link, kind: &str, to: &str| l.kind == kind && l.to == to;
        if from.links.iter().any(|l| held(l, &kind, &to.key)) {
            self.notify(&format!("{} {} {} already.", from.id, ix.kind_label(&kind, false), to.id));
            return self.show(&from.key);
        }
        let link = Link { kind, to: to.key.clone(), id: to.id.clone() };
        self.turn_to_links(Shown::Artifact(from.key.clone()));
        self.edit_with(&from.key, move |d| {
            if !d.relationships.iter().any(|l| held(l, &link.kind, &link.to)) {
                d.relationships.push(link);
            }
        });
    }

    fn turn_to_links(self, shown: Shown) {
        self.turn.set(Some(Turn { shown, field: Field::Relationships, span: None }));
    }

    /// Opens an artifact with a relationship that waits for what it points
    /// at, to be chosen on the graph or in a list.
    pub fn relate_to(self, key: &str) {
        let key = key.to_string();
        self.menu.set(None);
        spawn_local(async move {
            let shown = Shown::Artifact(key.clone());
            let Some(e) = self.opened(&shown).await else { return };
            self.stop_picking();
            let ix = self.now();
            let mut at = 0;
            e.draft.update(|d| {
                at = d.relationships.len();
                let kind = starts::usual_kind(&ix, &d.prefix).or_else(|| ix.spec.kinds.first().map(|k| k.name.clone()));
                d.relationships.push(Link { kind: kind.unwrap_or_default(), ..Default::default() });
            });
            self.turn_to_links(shown.clone());
            self.show(&key);
            let picking = Picking { shown, field: Field::Relationship(at) };
            self.added.set_value(Some(picking.clone()));
            self.picking.set(Some(picking));
        });
    }

    /// Ends the choice of an artifact without one.
    pub fn stop_picking(self) {
        let Some(p) = self.picking.get_untracked() else { return };
        self.picking.set(None);
        if self.added.get_value().as_ref() != Some(&p) {
            return;
        }
        if let (Some(e), Field::Relationship(i)) = (untrack(|| self.editing(&p.shown)), p.field)
            && e.draft.with_untracked(|d| d.relationships.get(i).is_some_and(|l| l.id.is_empty()))
        {
            e.draft.update(|d| {
                d.relationships.remove(i);
            });
        }
    }

    pub fn copy(self, text: &str) {
        let _ = window().navigator().clipboard().write_text(text);
        self.notify(&format!("Copied {text}"));
    }

    /// Starts an artifact that the files do not hold.
    pub fn start(self, draft: Draft) {
        self.begin(draft, false);
    }

    /// Starts an artifact at the end of a section.
    pub fn start_in(self, section: &str) {
        self.begin(starts::within(&self.now(), section), true);
    }

    fn begin(self, draft: Draft, placed: bool) {
        if !self.now().writes() {
            return;
        }
        let shown = Shown::New(self.number());
        let was = Document { draft: draft.clone(), ..Default::default() };
        self.open(shown.clone(), was, draft).placed.set(placed);
        self.set_shown(shown);
    }

    /// Starts an artifact in the section that is open, or of the type and the
    /// domain at hand.
    pub fn start_blank(self) {
        if let Some(section) = self.shown.get_untracked().section() {
            return self.start_in(section);
        }
        let ix = self.now();
        let here =
            self.shown.get_untracked().artifact().and_then(|k| ix.get(k)).map(|a| (a.prefix.clone(), a.domain.clone()));
        let (prefix, domain) = here.unwrap_or_else(|| {
            let first = ix.spec.types.first().map(|t| t.prefix.clone()).unwrap_or_default();
            match self.scope.get_untracked() {
                Scope::Domain(d) => (first, d),
                _ => (first, String::new()),
            }
        });
        let subid = if domain.is_empty() { domain } else { domain + "." };
        self.start(starts::blank(&ix, &prefix, &subid));
    }

    /// Ends an edit, and forgets it.
    pub fn discard(self, shown: &Shown) {
        self.stop_picking();
        self.drafts.update(|d| d.retain(|e| !e.is(shown)));
        self.keep_drafts();
        if self.shown.with_untracked(|s| s == shown) {
            match shown {
                Shown::New(_) => self.replace_shown(Shown::Nothing),
                Shown::Passage(section, _) => self.replace_shown(Shown::Section(section.clone())),
                _ => {}
            }
        }
    }

    /// Ends an edit, after a question if that loses anything.
    pub fn close(self, e: Editing) {
        let shown = e.shown.get_untracked();
        if e.changed_now() {
            self.dialog.set(Some(Dialog::Discard(shown)));
        } else {
            self.discard(&shown);
        }
    }

    /// The identifier that the artifact in a form has in the files.
    pub fn held(self, e: Editing) -> Option<String> {
        self.index.with(|ix| e.shown.with(|s| s.artifact().and_then(|k| ix.get(k)).map(|a| a.id.clone())))
    }

    /// Whether saving gives the artifact its next version though its form may
    /// hold no change: its text was altered elsewhere, and its version left.
    pub fn takes_version(self, e: Editing) -> bool {
        let next = |h: String| e.checked.with(|c| c.as_ref().is_some_and(|c| !c.id.is_empty() && c.id != h));
        self.held(e).is_some_and(next)
    }

    pub fn save(self, e: Editing) {
        if self.saving.get_untracked() {
            return;
        }
        let same = !e.changed_now() && !untrack(|| self.takes_version(e));
        if same && !matches!(e.shown.get_untracked(), Shown::New(_)) {
            return self.notify("Nothing is changed yet.");
        }
        self.saving.set(true);
        self.picking.set(None);
        spawn_local(async move {
            let shown = e.shown.get_untracked();
            let save = Save { draft: e.draft.get_untracked(), stamp: e.was.with_untracked(|w| w.stamp.clone()) };
            match net::post::<_, Saved>("save", &save).await {
                Ok(saved) => {
                    // What was typed while the server wrote starts the next
                    // edit.
                    let more = e.draft.with_untracked(|d| *d != save.draft).then(|| e.draft.get_untracked());
                    self.drafts.update(|d| d.retain(|e| !e.is(&shown)));
                    let to = match (&saved.key, &saved.section, &shown) {
                        (Some(key), ..) => Some(Shown::Artifact(key.clone())),
                        (None, Some(name), Shown::Passage(_, at)) => Some(Shown::Passage(name.clone(), *at)),
                        _ => None,
                    };
                    self.took(saved);
                    if let (Some(draft), Some(to)) = (more, to) {
                        self.edit_at(to, move |d| {
                            // It has its place now, and a passage the title
                            // that its section has.
                            let titled = d.within.as_ref().is_some_and(|w| w.passage.is_some());
                            let title = if titled { d.title.clone() } else { draft.title.clone() };
                            *d = Draft { key: d.key.clone(), within: d.within.clone(), place: None, title, ..draft }
                        });
                    }
                    self.keep_drafts();
                }
                Err(Failure::Refused(Refusal { message, current: Some(current), .. })) => {
                    self.dialog.set(Some(Dialog::Conflict { shown, message, current }))
                }
                Err(e) => self.failed(&e),
            }
            self.saving.set(false);
        });
    }

    pub fn delete(self, key: &str) {
        let key = key.to_string();
        self.saving.set(true);
        spawn_local(async move {
            let done = async {
                let doc = net::get::<Document>(&format!("artifact/{key}")).await?;
                net::post::<_, Saved>("delete", &Delete { key: key.clone(), stamp: doc.stamp }).await
            };
            match done.await {
                Ok(saved) => {
                    self.drafts.update(|d| d.retain(|e| !e.is(&Shown::Artifact(key.clone()))));
                    self.keep_drafts();
                    self.took(saved);
                }
                Err(e) => self.failed(&e),
            }
            self.saving.set(false);
        });
    }

    /// Asks where an artifact should go.
    pub fn ask_place(self, key: &str) {
        if self.now().writes() {
            self.menu.set(None);
            self.dialog.set(Some(Dialog::Move(key.to_string())));
        }
    }

    /// Moves an artifact to another place of the document.
    pub fn move_to(self, key: &str, to: reqman_api::Place) {
        if self.saving.get_untracked() {
            return self.notify("The last change is still being written.");
        }
        self.saving.set(true);
        self.stop_picking();
        let to = Move { key: key.to_string(), to };
        spawn_local(async move {
            match net::post::<_, Saved>("move", &to).await {
                Ok(saved) => self.took(saved),
                Err(e) => self.failed(&e),
            }
            self.saving.set(false);
        });
    }

    /// Ends the carrying of an artifact, wherever it is.
    pub fn put_down(self) {
        if self.carried.with_untracked(Option::is_some) {
            self.carried.set(None);
            self.drop.set(None);
        }
    }

    /// Undoes the last save, or redoes the last one undone.
    pub fn step_back(self, redo: bool) {
        if self.saving.get_untracked() {
            return;
        }
        self.saving.set(true);
        spawn_local(async move {
            match net::post::<_, Saved>(if redo { "redo" } else { "undo" }, &()).await {
                Ok(saved) => self.took(saved),
                Err(e) => self.failed(&e),
            }
            self.saving.set(false);
        });
    }

    /// Takes what the files say after a save, and shows what it was about.
    fn took(self, saved: Saved) {
        self.follow_titles(&saved.renamed);
        self.take(saved.spec);
        self.say(saved.message, false, saved.undoable);
        match (saved.key, saved.section) {
            (Some(key), _) => self.show(&key),
            (None, Some(name)) => {
                let edited = self.shown.with_untracked(|s| matches!(s, Shown::Passage(n, _) if *n == name));
                let to = Shown::Section(name);
                if edited { self.replace_shown(to) } else { self.set_shown(to) }
            }
            (None, None) => {
                let gone = self.shown.with_untracked(|s| s.artifact().is_some_and(|k| self.now().find(k).is_none()));
                let mut route = self.route.get_untracked();
                if gone {
                    route.show = Shown::Nothing;
                }
                if let Scope::Around(a) = &route.scope
                    && self.now().find(&a.key).is_none()
                {
                    route.scope = match a.key.split(['-', '.']).nth(1).filter(|d| self.now().domain(d).is_some()) {
                        Some(d) => Scope::Domain(d.to_string()),
                        None => Scope::Domains,
                    };
                }
                self.replace(route);
            }
        }
    }

    /// Names the sections anew that took another name with their titles,
    /// wherever the page names one.
    fn follow_titles(self, renamed: &[(String, String)]) {
        if renamed.is_empty() {
            return;
        }
        let mut pins = self.pins.get_untracked();
        if pins.follow(|p| Place::of(&p.shown().retitled(renamed)?)) {
            self.pins.set(pins);
            self.keep_pins();
        }
        let now = |name: &str| renamed.iter().find(|(from, _)| from == name).map(|(_, to)| to.clone());
        let follow = |d: &mut Draft| {
            if let Some(w) = &mut d.within
                && let Some(to) = now(&w.section)
            {
                w.section = to;
            }
            if let Some(reqman_api::Place::In(section)) = &mut d.place
                && let Some(to) = now(section)
            {
                *section = to;
            }
        };
        for e in self.drafts.get_untracked() {
            if let Some(to) = e.shown.with_untracked(|s| s.retitled(renamed)) {
                e.shown.set(to);
            }
            e.was.update(|w| follow(&mut w.draft));
            e.draft.update(follow);
        }
        if let Some(show) = self.shown.with_untracked(|s| s.retitled(renamed)) {
            self.replace_shown(show);
        }
    }

    /// Asks what a draft would do. The answer to an older draft is dropped.
    pub fn check(self, e: Editing) {
        let draft = e.draft.get_untracked();
        spawn_local(async move {
            match net::post::<_, Checked>("check", &draft).await {
                Ok(c) => {
                    if e.draft.try_with_untracked(|d| *d == draft) == Some(true) {
                        e.checked.set(Some(c));
                        e.stale.set(false);
                    }
                }
                Err(f) => self.failed(&f),
            }
        });
    }

    /// The place in the browser where the drafts of this specification are
    /// kept.
    fn shelf(self) -> String {
        self.shelf_of("drafts")
    }

    /// The place in the browser where something of the user's is kept for
    /// this specification.
    fn shelf_of(self, what: &str) -> String {
        self.index.with_untracked(|ix| {
            let whose = ix.spec.user.as_ref().map(|u| format!("{}:", u.name)).unwrap_or_default();
            format!("reqman-{what}:{whose}{}/{}", ix.spec.root, ix.spec.main)
        })
    }

    /// The edits that the files do not hold.
    pub fn unsaved(self) -> Vec<Editing> {
        let open = |e: &&Editing| e.changed_now() || matches!(e.shown.get_untracked(), Shown::New(_));
        self.drafts.with_untracked(|d| d.iter().filter(open).copied().collect())
    }

    pub fn keep_drafts(self) {
        // Those of an author who became a reader stay as they were.
        if !self.now().writes() {
            return;
        }
        let keep = |e: Editing| Kept {
            key: e.shown.get_untracked().artifact().map(str::to_string),
            was: e.was.get_untracked(),
            draft: e.draft.get_untracked(),
            placed: e.placed.get_untracked(),
        };
        let kept: Vec<Kept> = self.unsaved().into_iter().map(keep).collect();
        if let Some(s) = local_storage() {
            let _ = match serde_json::to_string(&kept) {
                Ok(text) if !kept.is_empty() => s.set_item(&self.shelf(), &text),
                _ => s.remove_item(&self.shelf()),
            };
        }
    }

    /// Opens the drafts that the browser kept when the page was last closed.
    fn restore(self) {
        let text = if self.now().writes() { kept(&self.shelf()) } else { None };
        let kept: Vec<Kept> = text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let mut opened = 0;
        for k in kept {
            let shown = match (k.key, &k.draft.within) {
                (_, Some(w)) => Shown::Passage(w.section.clone(), w.passage),
                (Some(key), None) if self.now().find(&key).is_some() => Shown::Artifact(key),
                // Its artifact is gone: it can only become a new one.
                (_, None) => Shown::New(self.number()),
            };
            let mut draft = k.draft;
            if matches!(shown, Shown::New(_)) {
                draft.key = None;
            }
            self.open(shown, k.was, draft).placed.set(k.placed);
            opened += 1;
        }
        if opened > 0 {
            self.notify(&format!(
                "{} from before {} still open.",
                super::count(opened, "unsaved edit", "unsaved edits"),
                if opened == 1 { "is" } else { "are" }
            ));
        }
        // A new artifact that the address names may have gone.
        if let s @ Shown::New(_) = self.shown.get_untracked()
            && untrack(|| self.editing(&s)).is_none()
        {
            self.replace_shown(Shown::Nothing);
        }
    }

    /// Gives an artifact to the field that waits for one, if one does.
    pub fn pick(self, key: &str) -> bool {
        let Some(p) = self.picking.get_untracked() else { return false };
        let Some(id) = self.now().get(key).map(|a| a.id.clone()) else { return false };
        self.picking.set(None);
        let Some(e) = untrack(|| self.editing(&p.shown)) else { return false };
        let key = key.to_string();
        e.draft.update(|d| match p.field {
            Field::Relationship(i) => {
                if let Some(l) = d.relationships.get_mut(i) {
                    l.id = id;
                    l.to = key;
                }
            }
            Field::Obligation(i) => {
                if let Some(o) = d.obligations.get_mut(i) {
                    o.target = id;
                }
            }
            _ => {}
        });
        if self.shown.with_untracked(|s| *s != p.shown) {
            self.set_shown(p.shown);
        }
        true
    }

    /// Lets LaTeX draw this specification, and build its PDF, which it does at
    /// once if `build` says so: its user answers for the macros.
    pub fn allow(self, build: bool) {
        spawn_local(async move {
            match net::post::<_, Allowed>("allow", &()).await {
                Ok(allowed) => {
                    self.drawings.allow();
                    if build {
                        self.build_pdf();
                    }
                    if let Some(why) = allowed.lost {
                        let text =
                            format!("The next start of the editor asks again, since it cannot keep that: {why}.");
                        self.say(text, true, false);
                    }
                }
                Err(e) => self.failed(&e),
            }
        });
    }

    // What the page tells the user.

    fn say(self, text: String, bad: bool, undo: bool) {
        let id = self.number();
        // What went well last takes the place of what did before.
        self.notices.update(|n| {
            n.retain(|n| n.bad && (!bad || n.text != text));
            n.push(Notice { id, text, bad, undo });
        });
        set_timeout(move || self.dismiss(id), Duration::from_secs(if bad { 14 } else { 7 }));
    }

    pub fn dismiss(self, id: u32) {
        self.notices.update(|n| n.retain(|n| n.id != id));
    }

    pub fn notify(self, text: &str) {
        self.say(text.to_string(), false, false);
    }

    pub fn failed(self, e: &Failure) {
        match e {
            Failure::Refused(_) => self.say(e.message(), true, false),
            // The bar at the top says so for as long as it lasts.
            Failure::SignedOut | Failure::Away => self.lost(e.clone()),
        }
    }
}

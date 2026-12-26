//! Drawings on the page: what the server makes of their LaTeX, the picture
//! that stands for one in a text, and the view that shows one large, in the
//! place of the graph. While a text is edited, that view follows the cursor.

// IMP-UI.DRAWING-01: satisfy ADR-EDIT.EDITOR-02 partial: the drawings of the preview, as the document has them, and the one that the cursor is in beside its code, as it is typed
// IMP-UI.PREVIEW-01: satisfy FDS-EDIT.PREVIEW-01 steps 2 to 5, the reading and the failures; step 1 is the check of the session of reqman-editor
// IMP-UI.CONSENT-01: satisfy FDS-VIEW.CONSENT-01 partial: step 2, and of step 3 that what shows is asked for again; the question itself is in dialogs.rs

use super::icons::{Icon, MarkIcon};
use super::net;
use super::phrase;
use super::store::{Dialog, Editing, Store, Viewing, narrow, store};
use crate::drawing::{self, CLOSEST, Queue, Wanted};
use crate::marks::Mark;
use crate::route;
use crate::scene::{Camera, Fingers};
use leptos::ev;
use leptos::html;
use leptos::mount::{UnmountHandle, mount_to};
use leptos::prelude::*;
use leptos::task::spawn_local;
use reqman_api::{Draw, Drawing, Part, Picture, Sketch};
use reqman_layout::{Point, Size};
use std::any::Any;
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use wasm_bindgen::prelude::*;

/// How many answers the page keeps.
const KEPT: usize = 150;

/// What became of a drawing.
enum Outcome {
    Picture(Shown),
    /// LaTeX stopped at an error, on this line of it.
    Stopped(String, Option<u32>),
    Unable(String),
    /// It waits for the user to let LaTeX draw, for this reason.
    Asks(String),
}

/// Two are the same only if they came with the same answer.
impl PartialEq for Outcome {
    fn eq(&self, other: &Outcome) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Outcome {
    /// Whether another answer says the same.
    fn says(&self, other: &Outcome) -> bool {
        match (self, other) {
            (Outcome::Picture(a), Outcome::Picture(b)) => a.digest == b.digest,
            (Outcome::Stopped(a, n), Outcome::Stopped(b, m)) => (a, n) == (b, m),
            (Outcome::Unable(a), Outcome::Unable(b)) | (Outcome::Asks(a), Outcome::Asks(b)) => a == b,
            _ => false,
        }
    }
}

/// A picture, under an address of this page that goes with it.
struct Shown {
    source: String,
    digest: u64,
    address: String,
    size: Size,
    parts: Vec<Part>,
}

impl Shown {
    fn new(source: String, p: Picture) -> Option<Shown> {
        let kind = web_sys::BlobPropertyBag::new();
        kind.set_type("image/svg+xml");
        let text = js_sys::Array::of1(&p.svg.as_str().into());
        let blob = web_sys::Blob::new_with_str_sequence_and_options(&text, &kind).ok()?;
        let address = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
        let mut digest = DefaultHasher::new();
        p.svg.hash(&mut digest);
        let size = Size { w: p.width, h: p.height };
        Some(Shown { source, digest: digest.finish(), address, size, parts: p.parts })
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        let _ = web_sys::Url::revoke_object_url(&self.address);
    }
}

type Answer = ArcRwSignal<Option<Arc<Outcome>>>;

struct Known {
    answer: Answer,
    /// The state of the files that the answer is for. The preamble that a
    /// drawing starts from is theirs.
    revision: Option<u64>,
    used: u64,
}

#[derive(Default)]
struct Desk {
    known: HashMap<String, Known>,
    queue: Queue,
    /// The state of the files as the page knows it.
    revision: u64,
    used: u64,
    /// Whether they are the examples of the help.
    help: bool,
}

impl Desk {
    fn of(&mut self, source: &str) -> &mut Known {
        self.used += 1;
        if self.known.len() >= KEPT && !self.known.contains_key(source) {
            let idle = self.known.iter().filter(|(s, _)| !self.queue.holds(s));
            if let Some(oldest) = idle.min_by_key(|(_, k)| k.used).map(|(s, _)| s.clone()) {
                self.known.remove(&oldest);
            }
        }
        let fresh = || Known { answer: ArcRwSignal::new(None), revision: None, used: 0 };
        let known = self.known.entry(source.to_string()).or_insert_with(fresh);
        known.used = self.used;
        known
    }
}

/// The drawings that the page has asked for, by their LaTeX.
#[derive(Clone, Copy)]
pub struct Drawings {
    desk: StoredValue<Desk, LocalStorage>,
    /// How often the user has let LaTeX draw.
    allowed: RwSignal<u32>,
}

impl Drawings {
    /// Those of the specification, or else of the help.
    pub fn new(help: bool) -> Drawings {
        Drawings { desk: StoredValue::new_local(Desk { help, ..Desk::default() }), allowed: RwSignal::new(0) }
    }

    /// What became of a drawing, once the server has said.
    fn of(self, source: &str) -> Answer {
        self.desk.try_update_value(|d| d.of(source).answer.clone()).unwrap_or_else(|| ArcRwSignal::new(None))
    }

    /// Whether there is nothing to look at, whatever its source says.
    fn unable(self, source: &str) -> bool {
        self.of(source).with(|o| matches!(o.as_deref(), Some(Outcome::Unable(_) | Outcome::Asks(_))))
    }

    /// Asks again for what is on display, now that the user lets LaTeX draw.
    pub fn allow(self) {
        let answers = self.desk.with_value(|d| d.known.values().map(|k| k.answer.clone()).collect::<Vec<_>>());
        for answer in answers {
            if answer.with_untracked(|a| matches!(a.as_deref(), Some(Outcome::Asks(_)))) {
                answer.set(None);
            }
        }
        self.allowed.update(|n| *n += 1);
    }

    /// Asks for a drawing, unless the page has it as the files are now.
    fn want(self, wanted: Wanted, revision: u64) {
        self.desk.update_value(|d| {
            d.revision = revision;
            if d.of(&wanted.source).revision != Some(revision) {
                d.queue.want(wanted);
            }
        });
        self.ask();
    }

    fn ask(self) {
        let next = |d: &mut Desk| Some((d.queue.ask()?, d.revision));
        while let Some((wanted, revision)) = self.desk.try_update_value(next).flatten() {
            spawn_local(self.answer(wanted, revision));
        }
    }

    async fn answer(self, wanted: Wanted, revision: u64) {
        let source = wanted.source;
        let help = self.desk.with_value(|d| d.help);
        let (outcome, known) =
            match net::post::<_, Drawing>("drawing", &Draw { source: source.clone(), key: wanted.key, help }).await {
                Ok(Drawing::Picture(p)) => match Shown::new(source.clone(), p) {
                    Some(shown) => (Outcome::Picture(shown), true),
                    None => (Outcome::Unable("The browser cannot show its picture.".to_string()), true),
                },
                Ok(Drawing::Stopped { message, line }) => (Outcome::Stopped(message, line), true),
                // It may do better the next time: LaTeX is there by then, or
                // what a package lacked.
                Ok(Drawing::Unable(why)) => (Outcome::Unable(why), false),
                Ok(Drawing::Asks(why)) => (Outcome::Asks(why), false),
                Err(e) => (Outcome::Unable(e.message()), false),
            };
        let answer = self.desk.try_update_value(|d| {
            d.queue.done(&source);
            let k = d.of(&source);
            k.revision = known.then_some(revision);
            k.answer.clone()
        });
        let Some(answer) = answer else { return };
        // The same picture again changes nothing on the page.
        if !answer.with_untracked(|a| a.as_ref().is_some_and(|a| a.says(&outcome))) {
            answer.set(Some(Arc::new(outcome)));
        }
        self.ask();
    }
}

/// A drawing whose source may change while it shows.
#[derive(Clone, Copy)]
struct Followed {
    /// What became of the source as it is now.
    now: Memo<Option<Arc<Outcome>>>,
    /// The last picture that there was.
    last: Memo<Option<Arc<Outcome>>>,
    /// What stopped LaTeX, and where. It stays until there is an answer to
    /// the next state.
    trouble: Memo<Option<(String, Option<u32>)>>,
}

impl Followed {
    /// Asks for the drawing, again when its source or the files change, or
    /// when the user lets LaTeX draw. No file changes one of the help.
    fn new(source: Signal<String>, key: Signal<Option<String>>, help: bool) -> Followed {
        let store = store();
        let place = store.number();
        let drawings = if help { store.examples } else { store.drawings };
        Effect::new(move || {
            drawings.allowed.track();
            let revision = if help { 0 } else { store.index.with(|ix| ix.spec.revision) };
            drawings.want(Wanted { source: source.get(), key: key.get(), place }, revision);
        });
        let now = Memo::new(move |_| {
            store.index.track();
            drawings.of(&source.get()).get()
        });
        let last = Memo::new(move |before: Option<&Option<Arc<Outcome>>>| match now.get() {
            Some(o) if matches!(*o, Outcome::Picture(_)) => Some(o),
            _ => before.cloned().flatten(),
        });
        let trouble = Memo::new(move |before: Option<&Option<(String, Option<u32>)>>| {
            now.with(|n| match n.as_deref() {
                Some(Outcome::Stopped(message, line)) => Some((message.clone(), *line)),
                Some(_) => None,
                None => before.cloned().flatten(),
            })
        });
        Followed { now, last, trouble }
    }

    fn picture<T>(self, f: impl FnOnce(&Shown) -> T) -> Option<T> {
        self.last.with(|p| match p.as_deref() {
            Some(Outcome::Picture(p)) => Some(f(p)),
            _ => None,
        })
    }

    /// Whether the picture is that of an earlier source.
    fn old(self) -> bool {
        self.now.with(|n| !matches!(n.as_deref(), Some(Outcome::Picture(_))))
    }

    fn waits(self) -> bool {
        self.now.with(Option::is_none)
    }

    fn unable(self) -> Option<String> {
        self.now.with(|n| match n.as_deref() {
            Some(Outcome::Unable(why)) => Some(why.clone()),
            _ => None,
        })
    }

    /// Why it waits for the user's word, if it does.
    fn asks(self) -> Option<String> {
        self.now.with(|n| match n.as_deref() {
            Some(Outcome::Asks(why)) => Some(why.clone()),
            _ => None,
        })
    }
}

/// The figures of a rendered text. They outlive the HTML that they stand in,
/// so that a picture stays while the text around it is rendered anew.
pub struct Figures {
    held: Vec<Held>,
    owner: Owner,
    /// The artifact whose text it is.
    key: Option<String>,
    /// What a click on a picture does, given the figure and the line of its
    /// source. Without it, the picture shows large.
    choose: Option<Callback<(usize, u32)>>,
    /// Whether it is a text of the help.
    help: bool,
}

struct Held {
    drawn: Drawn,
    element: web_sys::HtmlElement,
    _view: Box<dyn Any>,
}

/// A drawing of a text, whatever its source says now.
#[derive(Clone)]
struct Drawn {
    name: String,
    source: RwSignal<String>,
    /// Which figure of the text it is.
    at: RwSignal<usize>,
    key: Option<String>,
    choose: Option<Callback<(usize, u32)>>,
    help: bool,
}

impl Drawn {
    /// Whether it shows large.
    fn shows(&self, store: Store) -> bool {
        store.viewing.with_untracked(|v| v.as_ref().is_some_and(|v| v.name == self.name))
    }

    /// Does what a click on the picture does, at this line of the source.
    fn press(&self, store: Store, line: u32) {
        if let Some(choose) = self.choose {
            return choose.run((self.at.get_untracked(), line));
        }
        store.view_drawing(Viewing {
            name: self.name.clone(),
            source: self.source.get_untracked(),
            key: self.key.clone(),
            at: self.at.get_untracked(),
            help: self.help,
            ..Default::default()
        });
    }
}

impl Figures {
    /// To be made by the component that shows the text, and to go with it.
    pub fn new(key: Option<String>, choose: Option<Callback<(usize, u32)>>) -> Figures {
        Figures { held: Vec::new(), owner: Owner::current().unwrap_or_default(), key, choose, help: false }
    }

    /// Those of a page of the help.
    pub fn of_help() -> Figures {
        Figures { help: true, ..Figures::new(None, None) }
    }

    /// Puts a figure in the place of each drawing of a text.
    pub fn place(&mut self, text: &web_sys::Element) {
        let Ok(blocks) = text.query_selector_all("pre.drawing") else { return };
        let blocks: Vec<web_sys::Element> =
            (0..blocks.length()).filter_map(|i| blocks.get(i)?.dyn_into().ok()).collect();
        let source = |b: &web_sys::Element| b.text_content().unwrap_or_default().trim_end_matches('\n').to_string();
        let sources: Vec<String> = blocks.iter().map(source).collect();
        // A figure stays with its drawing, or else with the one that came in
        // its stead.
        let mut old: Vec<Option<Held>> = std::mem::take(&mut self.held).into_iter().map(Some).collect();
        let same = |h: &Option<Held>, s: &str| h.as_ref().is_some_and(|h| h.drawn.source.with_untracked(|o| o == s));
        let mut new: Vec<Option<Held>> =
            sources.iter().map(|s| old.iter_mut().find(|h| same(h, s)).and_then(Option::take)).collect();
        for (i, (block, source)) in blocks.iter().zip(sources).enumerate() {
            let held = match new[i].take().or_else(|| old.iter_mut().find_map(Option::take)) {
                Some(h) => {
                    if h.drawn.source.with_untracked(|o| *o != source) {
                        h.drawn.source.set(source);
                    }
                    h.drawn.at.set(i);
                    h
                }
                None => match self.figure(source, i) {
                    Some(h) => h,
                    None => continue,
                },
            };
            let _ = block.replace_with_with_node_1(&held.element);
            self.held.push(held);
        }
    }

    /// Does what a click on a figure does, if that has a picture. A figure
    /// that shows large closes only if what is pressed opened it.
    pub fn press(&self, store: Store, at: usize, again: bool) -> bool {
        let figure = self.held.iter().find(|h| h.drawn.at.get_untracked() == at);
        let pictured = figure.filter(|h| h.element.query_selector(".picture").is_ok_and(|p| p.is_some()));
        pictured
            .map(|h| {
                if again || narrow() || !h.drawn.shows(store) {
                    h.drawn.press(store, 1)
                }
            })
            .is_some()
    }

    fn figure(&self, source: String, i: usize) -> Option<Held> {
        let element: web_sys::HtmlElement = document().create_element("figure").ok()?.unchecked_into();
        element.set_class_name("drawing");
        let (key, choose, help) = (self.key.clone(), self.choose, self.help);
        let (drawn, view) = self.owner.with(|| {
            let name = format!("figure {}", store().number());
            let drawn = Drawn { name, source: RwSignal::new(source), at: RwSignal::new(i), key, choose, help };
            let shown = drawn.clone();
            let view: UnmountHandle<_> = mount_to(element.clone(), move || view! { <Figure drawn=shown /> }.into_any());
            (drawn, view)
        });
        Some(Held { drawn, element, _view: Box::new(view) })
    }
}

/// A drawing in a text: its picture, or its LaTeX as long as there is none.
#[component]
fn Figure(drawn: Drawn) -> impl IntoView {
    let store = store();
    let Drawn { source, at, key, choose, help, .. } = drawn.clone();
    let f = Followed::new(source.into(), Signal::stored(key), help);
    let image = NodeRef::<html::Img>::new();
    // What shows large follows the text, and goes with it.
    let mine = drawn.clone();
    Effect::new(move |before: Option<()>| {
        let now = (source.get(), at.get());
        if before.is_some() && mine.shows(store) {
            store.viewing.update(|v| {
                if let Some(v) = v {
                    (v.source, v.at) = now;
                }
            });
        }
    });
    let mine = drawn.clone();
    on_cleanup(move || {
        // Unless the form that opens goes on with it.
        if store.aim.with_untracked(Option::is_none) && mine.shows(store) {
            store.viewing.set(None);
        }
    });
    let click = move |e: ev::MouseEvent| {
        // A key that presses the button means no place of the picture.
        let line = image.get_untracked().filter(|_| e.detail() > 0).and_then(|img| {
            let r = img.get_bounding_client_rect();
            untrack(|| {
                f.picture(|p| {
                    let scale = p.size.w / r.width().max(1.0);
                    let (x, y) = (f64::from(e.client_x()) - r.left(), f64::from(e.client_y()) - r.top());
                    drawing::part_at(&p.parts, x * scale, y * scale).map(|p| p.line)
                })
            })
            .flatten()
        });
        drawn.press(store, line.unwrap_or(1));
    };
    let click = StoredValue::new_local(click);
    let any = Memo::new(move |_| f.picture(|_| ()).is_some());
    let size = move || f.picture(|p| p.size).unwrap_or(Size { w: 0.0, h: 0.0 });
    view! {
        <Show when=move || any.get()>
            <button
                type="button"
                class="picture"
                class:old=move || f.old()
                title=if choose.is_some() { "Go to what draws it" } else { "Enlarge" }
                // The text keeps the focus.
                on:mousedown=move |e| e.prevent_default()
                on:click=move |e| click.with_value(|c| c(e))
            >
                <img
                    node_ref=image
                    src=move || f.picture(|p| p.address.clone())
                    alt="Drawing"
                    width=move || format!("{:.0}", size().w)
                    height=move || format!("{:.0}", size().h)
                    draggable="false"
                />
            </button>
        </Show>
        <Show when=move || !any.get() && f.waits()>
            <p class="waits">"Drawing…"</p>
        </Show>
        {move || f.trouble.get().map(|(message, _)| view! { <Trouble message /> })}
        {move || f.unable().map(|why| view! { <p class="note">{phrase(&why)}</p> })}
        {move || {
            f.asks()
                .map(|why| {
                    view! {
                        <p class="note">
                            <Asks why />
                        </p>
                    }
                })
        }}
        <Show when=move || !any.get() && !f.waits()>
            <pre>
                <code>{move || source.get()}</code>
            </pre>
        </Show>
    }
}

/// Leads from a drawing that waits for the user's word to the question.
#[component]
fn Asks(why: String) -> impl IntoView {
    let store = store();
    let ask = move |_| store.dialog.set(Some(Dialog::Allow { why: why.clone(), build: false }));
    view! {
        "Not drawn yet: reqman asks you first. "
        <button type="button" class="link" on:click=ask>
            "Draw the diagrams…"
        </button>
    }
}

/// What stopped LaTeX.
#[component]
fn Trouble(message: String) -> impl IntoView {
    view! {
        <span class="trouble">
            <MarkIcon mark=Mark::Breach />
            <span class="grow">"Not drawn: " {phrase(&message)}</span>
        </span>
    }
}

/// Where LaTeX stops in a text.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    /// Which drawing of the text it is, and the line of it.
    drawing: usize,
    inside: u32,
    /// The line of the text, counted from 1.
    pub line: u32,
    pub message: String,
}

/// The drawings of a text that is edited. The one that the cursor is in shows
/// large beside the text.
#[derive(Clone, Copy)]
pub struct Sketched {
    e: Editing,
    reveal: RwSignal<Option<(usize, usize)>>,
    /// The line of the text that the cursor is in, as long as the user is at
    /// the text or at the picture.
    pub cursor: RwSignal<Option<u32>>,
    /// Where LaTeX stops.
    pub stopped: Memo<Vec<Stop>>,
    /// What a click on one of the pictures in the preview does.
    pub choose: Callback<(usize, u32)>,
}

impl Sketched {
    /// To be made by the form, which shows `reveal` in its text.
    pub fn new(e: Editing, reveal: RwSignal<Option<(usize, usize)>>) -> Sketched {
        let store = store();
        let cursor = RwSignal::new(None);
        let go = move |line: u32| {
            if let Some((from, _)) = e.draft.with_untracked(|d| drawing::passage(&d.body, line)) {
                reveal.set(Some((from, from)));
            }
        };
        // The line where a drawing starts.
        let start = move |i: usize| e.checked.with_untracked(|c| c.as_ref()?.sketches.get(i).map(|s| s.line));

        // The drawing at the cursor, the line of it, and its source. Between
        // a change and what the server says of it, the lines are not known.
        let held = Memo::new(move |before: Option<&Option<(usize, u32, String)>>| {
            let line = cursor.get()?;
            let before = before.cloned().flatten();
            if e.stale.get() {
                return before;
            }
            e.checked.with(|c| {
                let c = c.as_ref()?;
                let (i, line) = drawing::holding(&c.sketches, line)?;
                let source = match before {
                    // A text that cannot be read has no new picture.
                    Some((j, _, source)) if i == j && c.html.is_none() => source,
                    _ => c.sketches[i].source.clone(),
                };
                Some((i, line, source))
            })
        });
        let name = format!("form {}/", store.number());
        let leave = {
            let name = name.clone();
            move || {
                if store.viewing.with_untracked(|v| v.as_ref().is_some_and(|v| v.name.starts_with(&name))) {
                    store.viewing.set(None);
                }
            }
        };
        on_cleanup(leave.clone());
        Effect::new(move || {
            let shows = |source: &str| store.beside.get() && !store.drawings.unable(source);
            match held.get().filter(|(_, _, source)| shows(source)) {
                Some((at, line, source)) => {
                    let key = e.shown.with(|s| s.artifact().map(str::to_string));
                    let name = format!("{name}{at}");
                    store.viewing.set(Some(Viewing { name, source, key, at, line: Some(line), ..Default::default() }));
                }
                None => leave(),
            }
        });
        // The user leaves the drawing by turning to another part of the page,
        // not to another window.
        let left = window_event_listener(ev::focusin, move |ev| {
            let at = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
            let stays = at.is_some_and(|e| e.closest(".body-editor, .viewer").ok().flatten().is_some());
            if !stays && cursor.with_untracked(Option::is_some) {
                cursor.set(None);
            }
        });
        on_cleanup(move || left.remove());

        // The line of a text that the user clicked in the picture.
        Effect::new(move || {
            let Some(line) = store.chosen.get() else { return };
            store.chosen.set(None);
            if let Some(first) = held.with_untracked(|h| h.as_ref().and_then(|(i, ..)| start(*i))) {
                go(first + line - 1);
            }
        });
        // The drawing that the user opened the form for.
        Effect::new(move || {
            if e.stale.get() {
                return;
            }
            let Some(aim) = store.aim.get() else { return };
            store.aim.set(None);
            match start(aim) {
                Some(line) => go(line),
                None => store.viewing.set(None),
            }
        });

        let stopped = Memo::new(move |before: Option<&Vec<Stop>>| {
            let before = before.cloned().unwrap_or_default();
            if e.stale.get() {
                return before;
            }
            let stop = |(i, s): (usize, &Sketch)| {
                let (inside, message) = store.drawings.of(&s.source).with(|o| match o.as_deref() {
                    Some(Outcome::Stopped(message, line)) => Some((line.unwrap_or(1), message.clone())),
                    Some(_) => None,
                    // It stays until there is an answer to the next state.
                    None => before.iter().find(|b| b.drawing == i).map(|b| (b.inside, b.message.clone())),
                })?;
                Some(Stop { drawing: i, inside, line: s.line + inside - 1, message })
            };
            e.checked.with(|c| {
                let read = c.as_ref().filter(|c| c.html.is_some());
                read.map(|c| c.sketches.iter().enumerate().filter_map(stop).collect()).unwrap_or_default()
            })
        });
        let choose = Callback::new(move |(i, line): (usize, u32)| {
            if let Some(first) = start(i) {
                store.beside.set(true);
                go(first + line - 1);
            }
        });
        Sketched { e, reveal, cursor, stopped, choose }
    }
}

/// Shows the drawing at the cursor beside the text, or no longer.
#[component]
pub fn DrawingButton(sketched: Sketched) -> impl IntoView {
    let store = store();
    let e = sketched.e;
    let any = Memo::new(move |_| {
        e.checked.with(|c| c.iter().flat_map(|c| &c.sketches).any(|s| !store.drawings.unable(&s.source)))
    });
    let on = Memo::new(move |_| store.viewing.with(|v| v.as_ref().is_some_and(|v| v.line.is_some())));
    let turn = move |_| {
        if on.get_untracked() {
            return store.close_drawing();
        }
        store.beside.set(true);
        // It is the one at the cursor, or else the next.
        let here = sketched.cursor.get_untracked().unwrap_or(1);
        let line = e.checked.with_untracked(|c| {
            let sketches = &c.as_ref()?.sketches;
            if drawing::holding(sketches, here).is_some() {
                return Some(here);
            }
            sketches.iter().map(|s| s.line).find(|l| *l > here).or(sketches.first().map(|s| s.line))
        });
        if let Some((from, _)) = line.and_then(|l| e.draft.with_untracked(|d| drawing::passage(&d.body, l))) {
            sketched.reveal.set(Some((from, from)));
        }
    };
    view! {
        <Show when=move || any.get()>
            <button
                type="button"
                class="tool wide"
                title="Show the drawing at the cursor beside the text"
                aria-pressed=move || on.get().to_string()
                on:click=turn
            >
                <Icon name="picture" />
                "Drawing"
            </button>
        </Show>
    }
}

/// The place of the graph, while a drawing shows there.
#[component]
pub fn Viewer() -> impl IntoView {
    let store = store();
    // What the user chooses on the graph comes first, and then the help, over
    // which only its own drawings show.
    let name = Memo::new(move |_| {
        let help = store.help().is_some();
        let shown = store.viewing.with(|v| v.as_ref().filter(|v| v.help == help).map(|v| v.name.clone()));
        shown.filter(|_| store.picking.with(Option::is_none))
    });
    // So does another part of the graph.
    Effect::new(move |before: Option<_>| {
        let now = store.scope.get();
        if before.is_some_and(|b| b != now) && store.aim.with_untracked(Option::is_none) {
            store.viewing.set(None);
        }
        now
    });
    view! { <For each=move || name.get() key=String::clone children=|_| view! { <Large /> } /> }
}

/// How far the pointer moves before a press is a drag.
const DRAG: f64 = 4.0;
const FARTHEST: f64 = 0.1;

/// A drawing in a window of its own, which the user zooms and pans as they do
/// the graph.
#[component]
fn Large() -> impl IntoView {
    let store = store();
    // It still shows while it closes.
    let viewing =
        Memo::new(move |before: Option<&Viewing>| store.viewing.get().or_else(|| before.cloned()).unwrap_or_default());
    let source = Memo::new(move |_| viewing.with(|v| v.source.clone()));
    let key = Memo::new(move |_| viewing.with(|v| v.key.clone()));
    let editing = viewing.with_untracked(|v| v.line.is_some());
    let help = viewing.with_untracked(|v| v.help);
    let f = Followed::new(source.into(), key.into(), help);

    let window = NodeRef::<html::Div>::new();
    let room = RwSignal::new(Size { w: 0.0, h: 0.0 });
    Effect::new(move || {
        let Some(div) = window.get() else { return };
        // Its keys work at once. While a text is edited, the text keeps them.
        if !editing {
            let quiet = web_sys::FocusOptions::new();
            let _ = js_sys::Reflect::set(&quiet, &"focusVisible".into(), &false.into());
            let _ = div.focus_with_options(&quiet);
        }
        let measure = {
            let div = div.clone();
            move || {
                let _ = room.try_set(Size { w: f64::from(div.client_width()), h: f64::from(div.client_height()) });
            }
        };
        measure();
        let watch = Closure::<dyn FnMut()>::new(measure);
        if let Ok(o) = web_sys::ResizeObserver::new(watch.as_ref().unchecked_ref()) {
            o.observe(&div);
            let held = StoredValue::new_local(Some((o, watch)));
            on_cleanup(move || {
                if let Some((o, _)) = held.try_update_value(Option::take).flatten() {
                    o.disconnect();
                }
            });
        }
    });

    // The picture whole, until the user looks closer.
    let camera = RwSignal::new(Camera::default());
    let near = RwSignal::new(false);
    let size = Memo::new(move |_| f.picture(|p| p.size));
    Effect::new(move |before: Option<Option<Size>>| {
        let room = room.get();
        let size = size.get().filter(|_| room.w > 0.0)?;
        if !near.get_untracked() {
            camera.set(match before.flatten() {
                Some(b) if b == room => drawing::whole_again(camera.get_untracked(), size, room),
                _ => drawing::whole(size, room),
            });
        }
        Some(room)
    });
    let whole = move || {
        near.set(false);
        if let Some(size) = size.get_untracked() {
            camera.set(drawing::whole(size, room.get_untracked()));
        }
    };
    let zoom_by = move |p: Option<Point>, factor: f64| {
        let room = room.get_untracked();
        let p = p.unwrap_or(Point::new(room.w / 2.0, room.h / 2.0));
        near.set(true);
        camera.update(|c| *c = c.zoomed_to(p, (c.zoom * factor).clamp(FARTHEST, CLOSEST)));
    };

    // What the line at the cursor draws, which stays in view.
    let lit = Memo::new(move |_| {
        let Some(line) = viewing.with(|v| v.line) else { return Vec::new() };
        let written = |p: &Shown| drawing::written(&p.parts, &p.source, line).into_iter().cloned().collect();
        f.picture(written).unwrap_or_default()
    });
    Effect::new(move || {
        let found = lit.with(|l| {
            let first = l.first()?;
            let (mut left, mut top) = (first.x, first.y);
            let (mut right, mut foot) = (left, top);
            for p in l {
                (left, top) = (left.min(p.x), top.min(p.y));
                (right, foot) = (right.max(p.x + p.width), foot.max(p.y + p.height));
            }
            Some((Point::new((left + right) / 2.0, (top + foot) / 2.0), Size { w: right - left, h: foot - top }))
        });
        if let (Some((at, size)), true) = (found, near.get_untracked()) {
            camera.update(|c| *c = c.reaching(at, size, room.get_untracked(), 24.0));
        }
    });

    // The pointer moves the picture. While the text is edited, it also finds
    // the line of what it clicks.
    let at = move |e: &web_sys::MouseEvent| {
        let r = window.get_untracked().map(|w| w.get_bounding_client_rect());
        let (x, y) = r.map(|r| (r.left(), r.top())).unwrap_or_default();
        Point::new(f64::from(e.client_x()) - x, f64::from(e.client_y()) - y)
    };
    let over = RwSignal::new(None::<Part>);
    let drag = StoredValue::new(None::<(Point, Point, bool)>);
    let dragged = StoredValue::new(false);
    let grabbed = RwSignal::new(false);
    let fingers = StoredValue::new(Fingers::default());
    let find = move |p: Point| {
        let p = camera.get_untracked().under(p);
        untrack(|| f.picture(|shown| drawing::part_at(&shown.parts, p.x, p.y).cloned())).flatten()
    };
    let down = move |e: ev::PointerEvent| {
        if e.button() > 1 {
            return;
        }
        if let Some(w) = window.get_untracked() {
            let _ = w.set_pointer_capture(e.pointer_id());
        }
        let p = at(&e);
        // A second finger makes a pinch of what the first one started.
        let more =
            e.pointer_type() == "touch" && fingers.try_update_value(|f| f.down(e.pointer_id(), p)).unwrap_or_default();
        drag.set_value((!more).then_some((p, p, false)));
        dragged.set_value(false);
    };
    let moved = move |e: ev::PointerEvent| {
        let p = at(&e);
        if let Some(pinch) = fingers.try_update_value(|f| f.moved(e.pointer_id(), p)).flatten() {
            near.set(true);
            return camera.update(|c| *c = c.pinched(&pinch, FARTHEST, CLOSEST));
        }
        let Some((start, last, moving)) = drag.get_value() else {
            let now = find(p).filter(|_| editing);
            if over.with_untracked(|o| *o != now) {
                over.set(now);
            }
            return;
        };
        if moving || (p.x - start.x).hypot(p.y - start.y) > DRAG {
            near.set(true);
            grabbed.set(true);
            over.set(None);
            camera.update(|c| (c.x, c.y) = (c.x + p.x - last.x, c.y + p.y - last.y));
            drag.set_value(Some((start, p, true)));
        }
    };
    let up = move |e: ev::PointerEvent| {
        fingers.try_update_value(|f| f.up(e.pointer_id()));
        // A pinch left nothing to come up, and is no click either.
        dragged.set_value(drag.get_value().is_none_or(|(_, _, moving)| moving));
        drag.set_value(None);
        grabbed.set(false);
    };
    let click = move |e: ev::MouseEvent| {
        if editing
            && !dragged.get_value()
            && let Some(part) = find(at(&e))
        {
            store.chosen.set(Some(part.line));
        }
    };
    let wheel = move |e: ev::WheelEvent| {
        e.prevent_default();
        let lines = if e.delta_mode() == web_sys::WheelEvent::DOM_DELTA_LINE { 18.0 } else { 1.0 };
        if e.shift_key() && !e.ctrl_key() {
            near.set(true);
            return camera.update(|c| c.x -= (e.delta_x() + e.delta_y()) * lines);
        }
        // As the graph does.
        let pace = if e.ctrl_key() { 0.01 } else { 0.0016 };
        zoom_by(Some(at(&e)), (-e.delta_y() * lines * pace).clamp(-0.5, 0.5).exp());
    };
    let keys = move |e: ev::KeyboardEvent| {
        if e.ctrl_key() || e.meta_key() || e.alt_key() {
            return;
        }
        let by = |x: f64, y: f64| {
            near.set(true);
            camera.update(|c| (c.x, c.y) = (c.x + x, c.y + y));
        };
        match e.key().as_str() {
            "+" | "=" => zoom_by(None, 1.3),
            "-" => zoom_by(None, 1.0 / 1.3),
            "0" => whole(),
            "ArrowLeft" => by(60.0, 0.0),
            "ArrowRight" => by(-60.0, 0.0),
            "ArrowUp" => by(0.0, 60.0),
            "ArrowDown" => by(0.0, -60.0),
            _ => return,
        }
        e.prevent_default();
        e.stop_propagation();
    };

    let place = move || {
        let (c, s) = (camera.get(), size.get().unwrap_or(Size { w: 0.0, h: 0.0 }));
        format!("left:{:.2}px;top:{:.2}px;width:{:.2}px;height:{:.2}px", c.x, c.y, s.w * c.zoom, s.h * c.zoom)
    };
    // In parts of the picture, so that a box keeps its place at any zoom.
    let spot = move |p: &Part, class: &'static str| {
        let s = size.get().unwrap_or(Size { w: 1.0, h: 1.0 });
        let [x, w] = [p.x, p.width].map(|n| n / s.w * 100.0);
        let [y, h] = [p.y, p.height].map(|n| n / s.h * 100.0);
        view! { <i class=class style=format!("left:{x:.3}%;top:{y:.3}%;width:{w:.3}%;height:{h:.3}%")></i> }
    };
    let cited = Memo::new(move |_| viewing.with(|v| v.cited.clone()));
    let says = move || {
        if editing {
            return "Click a text in it to go to its line.".into_any();
        }
        if help {
            return "An example of the help".into_any();
        }
        let home = match cited.get() {
            Some(at) => at.home,
            None => key.get().map(route::Shown::Artifact).unwrap_or_default(),
        };
        let name = store.index.with(|ix| match &home {
            route::Shown::Artifact(k) => ix.get(k).map(|a| format!("{} {}", a.id, a.title)),
            route::Shown::Section(n) => Some(ix.section(n).map_or(&ix.spec.title, |s| &s.title).clone()),
            _ => None,
        });
        let name = phrase(&name.unwrap_or_default());
        match cited.get() {
            Some(at) => view! {
                "In "
                <button type="button" class="link" title="Go to where it stands" on:click=move |_| store.land(&at)>
                    {name}
                </button>
            }
            .into_any(),
            None => name,
        }
    };
    let edit = move |_| {
        if let Some(key) = key.get_untracked() {
            store.edit_drawing(&key, viewing.with_untracked(|v| v.at));
        }
    };
    view! {
        <section
            class="viewer"
            aria-label="Drawing"
            on:mousedown=move |e| {
                if editing {
                    e.prevent_default();
                }
            }
            on:keydown=keys
        >
            <header>
                <b>"Drawing"</b>
                <span class="quiet cut grow">{says}</span>
                <div class="group" role="group" aria-label="Zoom">
                    <button
                        type="button"
                        class="tool"
                        title="Zoom out (−)"
                        on:click=move |_| zoom_by(None, 1.0 / 1.4)
                    >
                        <Icon name="minus" />
                    </button>
                    <button type="button" class="tool wide" title="Show all of it (0)" on:click=move |_| whole()>
                        {move || format!("{:.0}%", camera.with(|c| c.zoom) * 100.0)}
                    </button>
                    <button type="button" class="tool" title="Zoom in (+)" on:click=move |_| zoom_by(None, 1.4)>
                        <Icon name="plus" />
                    </button>
                </div>
                <Show when=move || !editing && key.with(Option::is_some) && store.writes()>
                    <button
                        type="button"
                        class="button small"
                        title="Edit the text, with the cursor at this drawing"
                        on:click=edit
                    >
                        <Icon name="edit" />
                        "Edit"
                    </button>
                </Show>
                <button
                    type="button"
                    class="tool"
                    title=if help { "Back to the help (Esc)" } else { "Back to the graph (Esc)" }
                    on:click=move |_| store.close_drawing()
                >
                    <Icon name="close" />
                </button>
            </header>
            <div
                node_ref=window
                class="window"
                class:grabbed=move || grabbed.get()
                class:finds=move || over.with(Option::is_some)
                tabindex="0"
                on:pointerdown=down
                on:pointermove=moved
                on:pointerup=up
                on:pointercancel=up
                on:pointerleave=move |_| over.set(None)
                on:click=click
                on:wheel=wheel
            >
                <Show when=move || size.get().is_some()>
                    <div class="paper" class:old=move || f.old() style=place>
                        <img src=move || f.picture(|p| p.address.clone()) alt="Drawing" draggable="false" />
                        {move || lit.get().iter().map(|p| spot(p, "here")).collect_view()}
                        {move || over.get().map(|p| spot(&p, "over"))}
                    </div>
                </Show>
                <Show when=move || size.get().is_none() && f.waits()>
                    <p class="waits">"Drawing…"</p>
                </Show>
            </div>
            {move || {
                f.trouble
                    .get()
                    .map(|(message, line)| {
                        let go = move |_| store.chosen.set(Some(line.unwrap_or(1)));
                        if editing {
                            view! {
                                <button type="button" class="stops" title="Go to the line" on:click=go>
                                    <Trouble message />
                                </button>
                            }
                                .into_any()
                        } else {
                            view! {
                                <p class="stops">
                                    <Trouble message />
                                </p>
                            }
                                .into_any()
                        }
                    })
            }}
            {move || f.unable().map(|why| view! { <p class="stops note">{phrase(&why)}</p> })}
            {move || {
                f.asks()
                    .map(|why| {
                        view! {
                            <p class="stops note">
                                <Asks why />
                            </p>
                        }
                    })
            }}
            {move || cited.get().map(|at| view! { <p class="stops caption">{phrase(&at.caption)}</p> })}
        </section>
    }
}

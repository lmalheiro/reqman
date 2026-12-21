//! The outline of the document: its sections, each open to its artifacts. It is
//! where an artifact gets its place: a new one starts in a section, and one
//! that is dragged moves to where it is dropped. The fields that name a place
//! do the same without a pointer.

// IMP-UI.ARRANGE-01: satisfy FDS-EDIT.ARRANGE-01 partial: steps 4 to 6 and what the fields offer; starts.rs knows the places, and the session of reqman-editor moves the lines

use super::editor::Choice;
use super::icons::{Icon, Swatch};
use super::navigator::row;
use super::phrase;
use super::picker::into_view;
use super::store::{Carried, Store, store};
use crate::index::Index;
use crate::route::Shown;
use crate::starts;
use leptos::ev;
use leptos::prelude::*;
use reqman_api::Place;
use std::collections::BTreeSet;
use wasm_bindgen::JsCast;

/// How far the pointer goes with an artifact before it carries it, in pixels.
/// Below that, it is a click.
const LIFT: f64 = 6.0;
/// How near to the edge of the list the pointer makes it scroll, in pixels.
const EDGE: f64 = 40.0;
/// How long the pointer holds an artifact over a closed section before that
/// opens, in milliseconds.
const REST: f64 = 600.0;

/// The outline. A section opens to show its artifacts.
#[component]
pub fn Outline() -> impl IntoView {
    let store = store();
    // The sections open, and what is closed below a closed one.
    let open = RwSignal::new(BTreeSet::<String>::new());
    // The selected artifact's section opens, and the row comes into view.
    Effect::new(move || {
        let shown = store.shown.get();
        let ix = store.index.get();
        let section = match &shown {
            Shown::Artifact(k) => ix.get(k).map(|a| a.section.clone()),
            Shown::Section(s) => Some(s.clone()),
            _ => None,
        };
        let Some(section) = section else { return };
        let above: Vec<String> = ix.section_path(&section).iter().map(|s| s.name.clone()).collect();
        if above.iter().any(|n| !open.with_untracked(|o| o.contains(n))) {
            open.update(|o| o.extend(above));
        }
        request_animation_frame(|| into_view(".navigator .scroll .chosen"));
    });
    carrying(store, open);
    let rows = move || {
        let ix = store.index.get();
        let opened = open.get();
        let writes = ix.writes();
        let mut closed_at = usize::MAX;
        let mut out = Vec::new();
        for (i, s) in ix.spec.sections.iter().enumerate() {
            if s.depth > closed_at {
                continue;
            }
            closed_at = usize::MAX;
            let deeper = ix.spec.sections.get(i + 1).is_some_and(|n| n.depth > s.depth);
            let is_open = opened.contains(&s.name);
            if !is_open {
                closed_at = s.depth;
            }
            let below = ix.below(&s.name).count();
            let leaf = !deeper && s.artifacts.is_empty();
            let name = || s.name.clone();
            let (fold, read, chosen, into, add) = (name(), name(), name(), Place::In(name()), name());
            let prose = s.prose;
            out.push(
                view! {
                    <div
                        class=format!("section d{}", s.depth)
                        class:chosen=move || store.shown.with(|s| *s == Shown::Section(chosen.clone()))
                        class:into=move || store.drop.with(|d| d.as_ref() == Some(&into))
                        data-section=name()
                    >
                        <button
                            class="fold"
                            aria-expanded=(!leaf).then(|| is_open.to_string())
                            on:click=move |_| {
                                if leaf {
                                    store.set_shown(Shown::Section(fold.clone()));
                                } else {
                                    open.update(|o| {
                                        if !o.remove(&fold) {
                                            o.insert(fold.clone());
                                        }
                                    });
                                }
                            }
                        >
                            {if leaf {
                                view! { <Icon name="file" /> }.into_any()
                            } else {
                                view! { <Icon name="chevron" /> }.into_any()
                            }}
                            <span class="grow">{phrase(&s.title)}</span>
                        </button>
                        {writes
                            .then(|| {
                                let words = format!("New artifact in “{}”", s.title.replace('`', ""));
                                view! {
                                    <button
                                        class="tool"
                                        title=words.clone()
                                        aria-label=words
                                        on:click=move |_| store.start_in(&add)
                                    >
                                        <Icon name="plus" />
                                    </button>
                                }
                            })}
                        {(prose && !leaf)
                            .then(|| {
                                view! {
                                    <button
                                        class="tool"
                                        title="Read the section's own text"
                                        on:click=move |_| store.set_shown(Shown::Section(read.clone()))
                                    >
                                        <Icon name="file" />
                                    </button>
                                }
                            })}
                        {(below > 0).then(|| view! { <span class="n">{below}</span> })}
                    </div>
                }
                .into_any(),
            );
            if is_open {
                out.extend(s.artifacts.iter().filter_map(|k| ix.find(k).map(|i| (k, i))).map(|(k, i)| {
                    let (above, under) = (Place::Before(k.clone()), Place::After(k.clone()));
                    let carried = k.clone();
                    view! {
                        <div
                            class="stands"
                            class:above=move || store.drop.with(|d| d.as_ref() == Some(&above))
                            class:under=move || store.drop.with(|d| d.as_ref() == Some(&under))
                            class:lifted=move || {
                                store.carried.with(|c| c.as_ref().is_some_and(|c| c.key == carried))
                            }
                            data-artifact=k.clone()
                        >
                            {row(store, &ix, i, None)}
                        </div>
                    }
                    .into_any()
                }));
            }
        }
        out.collect_view()
    };
    let label = move || {
        let c = store.carried.get()?;
        let ix = store.now();
        let a = ix.get(&c.key)?;
        let to = store.drop.get();
        Some(view! {
            <div class="carried" style=format!("left:{:.0}px;top:{:.0}px", c.x + 14.0, c.y + 10.0)>
                <span class="line">
                    <Swatch at=ix.type_at(&a.prefix) />
                    <b>{a.id.clone()}</b>
                </span>
                <span class="second">{to.map_or("Drop it where it goes".to_string(), |to| words_for(&ix, &to))}</span>
            </div>
        })
    };
    view! {
        <div class="sections" class:carrying=move || store.carried.with(Option::is_some)>
            {rows}
        </div>
        {label}
    }
}

/// How the page names a place.
fn words_for(ix: &Index, place: &Place) -> String {
    let id = |k: &str| ix.get(k).map_or(k, |a| &a.id).to_string();
    match place {
        Place::Before(k) => format!("before {}", id(k)),
        Place::After(k) => format!("after {}", id(k)),
        Place::In(s) => format!("to the end of “{}”", title_of(ix, s)),
    }
}

fn title_of(ix: &Index, section: &str) -> String {
    ix.section(section).map_or(section, |s| &s.title).replace('`', "")
}

/// Lets the mouse carry an artifact of the outline to another place. A finger
/// scrolls the list instead, and has the fields.
fn carrying(store: Store, open: RwSignal<BTreeSet<String>>) {
    // What the pointer went down on, and where, until it carries that.
    let held = StoredValue::new(None::<(String, f64, f64)>);
    // The closed section that it rests on, and since when.
    let rests = StoredValue::new(None::<(String, f64)>);
    let let_go = move || {
        held.set_value(None);
        rests.set_value(None);
        store.put_down();
    };
    let down = window_event_listener(ev::pointerdown, move |e| {
        held.set_value(None);
        let on = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let row = on.and_then(|t| t.closest(".sections [data-artifact]").ok().flatten());
        if e.button() == 0 && e.pointer_type() == "mouse" && store.now().writes() {
            let key = row.and_then(|r| r.get_attribute("data-artifact"));
            held.set_value(key.map(|k| (k, f64::from(e.client_x()), f64::from(e.client_y()))));
        }
    });
    let moved = window_event_listener(ev::pointermove, move |e| {
        let (carried, held_now) = (store.carried.get_untracked(), held.get_value());
        if carried.is_none() && held_now.is_none() {
            return;
        }
        // It was let go outside of the window.
        if e.buttons() & 1 == 0 {
            return let_go();
        }
        let (x, y) = (f64::from(e.client_x()), f64::from(e.client_y()));
        match (carried, held_now) {
            (Some(c), _) => {
                store.carried.set(Some(Carried { x, y, ..c }));
                aim(store);
            }
            (None, Some((key, from_x, from_y))) if (x - from_x).hypot(y - from_y) >= LIFT => {
                held.set_value(None);
                store.carried.set(Some(Carried { key, x, y }));
                follow(store, open, rests);
            }
            _ => {}
        }
    });
    let up = window_event_listener(ev::pointerup, move |_| {
        let to = store.carried.get_untracked().zip(store.drop.get_untracked());
        let_go();
        if let Some((c, to)) = to {
            store.move_to(&c.key, to);
        }
    });
    let lost = window_event_listener(ev::pointercancel, move |_| let_go());
    on_cleanup(move || {
        [down, moved, up, lost].into_iter().for_each(|l| l.remove());
        store.put_down();
    });
}

/// Finds the place under the pointer.
fn aim(store: Store) {
    let Some(c) = store.carried.get_untracked() else { return };
    let under = document().element_from_point(c.x as f32, c.y as f32);
    let holder = |name: &str| {
        let e = under.as_ref()?.closest(&format!(".sections [{name}]")).ok().flatten()?;
        Some((e.get_attribute(name)?, e.get_bounding_client_rect()))
    };
    let to = match (holder("data-artifact"), holder("data-section")) {
        (Some((key, at)), _) if c.y < at.top() + at.height() / 2.0 => Some(Place::Before(key)),
        (Some((key, _)), _) => Some(Place::After(key)),
        (None, section) => section.map(|(name, _)| Place::In(name)),
    };
    let to = to.filter(|to| starts::moves(&store.now(), &c.key, to));
    if store.drop.with_untracked(|d| *d != to) {
        store.drop.set(to);
    }
}

/// While an artifact is carried: scrolls the list near its edges, opens the
/// section that it rests on, and keeps the place under the pointer in step.
fn follow(store: Store, open: RwSignal<BTreeSet<String>>, rests: StoredValue<Option<(String, f64)>>) {
    let Some(c) = store.carried.try_get_untracked().flatten() else { return };
    if let Ok(Some(list)) = document().query_selector(".navigator .scroll") {
        let at = list.get_bounding_client_rect();
        if c.x >= at.left() && c.x <= at.right() {
            let near = |distance: f64| ((EDGE - distance) / 4.0).clamp(0.0, 12.0);
            list.scroll_by_with_x_and_y(0.0, near(at.bottom() - c.y) - near(c.y - at.top()));
        }
    }
    aim(store);
    let now = window().performance().map_or(0.0, |p| p.now());
    let closed = store.drop.with_untracked(|d| match d {
        Some(Place::In(s)) if !open.with_untracked(|o| o.contains(s)) => Some(s.clone()),
        _ => None,
    });
    let since = rests.get_value().filter(|(s, _)| Some(s) == closed.as_ref()).map_or(now, |(_, since)| since);
    if let Some(s) = &closed
        && now - since > REST
    {
        open.update(|o| {
            o.insert(s.clone());
        });
    }
    rests.set_value(closed.map(|s| (s, since)));
    request_animation_frame(move || follow(store, open, rests));
}

/// The place of an artifact in the document, in two fields: the section, and
/// where in it. Every section is there to choose, under those that hold it.
#[component]
pub fn PlaceFields(
    /// What tells the fields of one form from those of another.
    ids: (&'static str, &'static str),
    /// The place chosen, or None.
    #[prop(into)]
    value: Signal<Option<Place>>,
    set: Callback<Option<Place>>,
    /// The artifact that moves. It starts where it stands.
    #[prop(optional, into)]
    moving: Option<String>,
) -> impl IntoView {
    let store = store();
    let moving = StoredValue::new(moving);
    let own = Memo::new(move |_| {
        store.index.with(|ix| moving.with_value(|m| m.as_ref().and_then(|k| ix.get(k)).map(|a| a.section.clone())))
    });
    let section = Memo::new(move |_| match value.get() {
        Some(place) => store.index.with(|ix| starts::section_of(ix, &place)),
        None => own.get(),
    });
    let sections = Signal::derive(move || {
        store.index.with(|ix| {
            let none = section.with(Option::is_none).then(|| (String::new(), "Choose a section…".to_string()));
            let all = ix.spec.sections.iter().map(|s| {
                let name = format!("{}{}", "\u{2003}".repeat(s.depth.saturating_sub(1)), s.title.replace('`', ""));
                (s.name.clone(), name)
            });
            none.into_iter().chain(all).collect::<Vec<_>>()
        })
    });
    // The places in the section, by their positions in the field.
    let places = Memo::new(move |_| {
        let Some(s) = section.get() else { return Vec::new() };
        let stays = (own.get().as_ref() == Some(&s)).then_some(None);
        let beside = store.index.with(|ix| moving.with_value(|m| starts::beside(ix, &s, m.as_deref())));
        stays.into_iter().chain([Some(Place::In(s))]).chain(beside.into_iter().map(Some)).collect::<Vec<_>>()
    });
    let among = Signal::derive(move || {
        let name = |ix: &Index, k: &str| match ix.get(k) {
            Some(a) => format!("{} {}", a.id, a.title.replace('`', "")),
            None => k.to_string(),
        };
        let words = |ix: &Index, place: &Option<Place>| match place {
            None => "Where it stands".to_string(),
            Some(Place::In(_)) => "At its end".to_string(),
            Some(Place::Before(k)) => format!("Before {}", name(ix, k)),
            Some(Place::After(k)) => format!("After {}", name(ix, k)),
        };
        store.index.with(|ix| {
            places.with(|p| p.iter().enumerate().map(|(i, p)| (i.to_string(), words(ix, p))).collect::<Vec<_>>())
        })
    });
    let at = Signal::derive(move || {
        let here = value.get();
        places.with(|p| p.iter().position(|p| *p == here)).map(|i| i.to_string()).unwrap_or_default()
    });
    // A section of the same name may be in another chapter.
    let path = move || {
        let s = section.get()?;
        let path = store.index.with(|ix| {
            let above: Vec<String> = ix.section_path(&s).iter().map(|s| s.title.replace('`', "")).collect();
            (above.len() > 1).then(|| above.join(" › "))
        })?;
        Some(view! { <p class="quiet path">"In "{path}</p> })
    };
    view! {
        <div class="naming place">
            <div class="row-field">
                <label for=ids.0>"Section"</label>
                <Choice
                    id=ids.0
                    value=Signal::derive(move || section.get().unwrap_or_default())
                    among=sections
                    set=Callback::new(move |name: String| {
                        let back = own.get_untracked().as_ref() == Some(&name);
                        set.run((!back && !name.is_empty()).then_some(Place::In(name)));
                    })
                />
            </div>
            <div class="row-field">
                <label for=ids.1>"Place in it"</label>
                <Choice
                    id=ids.1
                    value=at
                    among=among
                    off=Signal::derive(move || section.with(Option::is_none))
                    set=Callback::new(move |i: String| {
                        let place = i.parse().ok().and_then(|i: usize| places.with_untracked(|p| p.get(i).cloned()));
                        if let Some(place) = place {
                            set.run(place);
                        }
                    })
                />
            </div>
        </div>
        {path}
    }
}

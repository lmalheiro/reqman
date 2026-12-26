//! The page: what the browser shows and how it answers its user.

// IMP-UI.CLIENT-01: satisfy SDS-ARCH.CLIENT-01 partial: the front end in Leptos, compiled to WebAssembly, over a server on the user's machine; not yet in Tauri's shell

mod body;
mod choices;
mod dialogs;
mod draw;
mod drawing;
mod editor;
mod graph;
mod help;
mod icons;
mod navigator;
mod net;
mod outline;
mod overlay;
mod passage;
mod picker;
mod pins;
mod reader;
mod skills;
mod store;

use crate::index::Index;
use crate::places::Place;
use crate::route::Shown;
use icons::Swatch;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use reqman_api::{Problem, Spot};
use std::sync::Arc;
use std::time::Duration;
use store::{Menu, Part, Store, keep, kept};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&info.to_string().into());
        // Nothing answers any more after a panic. Say so, whatever is left
        // of the page.
        if let Some(e) = document().get_element_by_id("stopped") {
            let _ = e.remove_attribute("hidden");
        }
    }));
    net::take_key();
    if let Some(e) = document().get_element_by_id("starting") {
        e.remove();
    }
    leptos::mount::mount_to_body(App);
}

/// A number with the word for what it counts.
fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// A message or a title, whose passages in backticks are code.
fn phrase(text: &str) -> AnyView {
    spelled(text, &|words| words.to_string().into_any())
}

/// A message, with links to the artifacts that it names.
fn message(store: Store, ix: &Arc<Index>, text: &str) -> AnyView {
    spelled(text, &|words| {
        let piece = |(words, at): (String, Option<usize>)| match at {
            Some(i) => artifact_link(store, ix, i, words),
            None => words.into_any(),
        };
        ix.named(words).into_iter().map(piece).collect_view().into_any()
    })
}

/// A message in a list that leads elsewhere, with the artifacts that it names
/// set apart.
fn message_in_list(ix: &Index, text: &str) -> AnyView {
    spelled(text, &|words| {
        let piece = |(words, at): (String, Option<usize>)| match at {
            Some(_) => view! { <b class="named">{words}</b> }.into_any(),
            None => words.into_any(),
        };
        ix.named(words).into_iter().map(piece).collect_view().into_any()
    })
}

/// A text whose passages in backticks are code, and what becomes of the rest.
fn spelled(text: &str, rest: &dyn Fn(&str) -> AnyView) -> AnyView {
    let parts: Vec<&str> = text.split('`').collect();
    // A backtick without its pair stands for itself.
    if parts.len().is_multiple_of(2) {
        return rest(text);
    }
    let part = |(i, p): (usize, &str)| {
        if i % 2 == 1 { view! { <code>{p.to_string()}</code> }.into_any() } else { rest(p) }
    };
    parts.into_iter().enumerate().filter(|(_, p)| !p.is_empty()).map(part).collect_view().into_any()
}

/// An artifact within a sentence, as the texts show one, to go to.
fn artifact_link(store: Store, ix: &Index, i: usize, words: String) -> AnyView {
    let a = ix.artifact(i);
    let (open, over) = (a.key.clone(), a.key.clone());
    view! {
        <a
            class="artifact"
            href=format!("#{}", a.key)
            title=a.title.replace('`', "")
            on:click=move |e| {
                e.prevent_default();
                store.show(&open);
            }
            on:mouseenter=move |_| store.hover.set(Some(over.clone()))
            on:mouseleave=move |_| store.hover.set(None)
        >
            {words}
        </a>
    }
    .into_any()
}

/// What a problem lies on, to go to.
fn spot(store: Store, ix: &Arc<Index>, p: &Problem) -> AnyView {
    let name = p.place.clone();
    match &p.spot {
        Spot::Artifact(key) => artifact_name(store, ix, key),
        Spot::Section(section) => {
            let to = Shown::Section(section.clone());
            view! {
                <button class="link" title="Read it" on:click=move |_| store.set_shown(to.clone())>
                    {name}
                </button>
            }
            .into_any()
        }
        Spot::File(path, line) => source_place(ix, path, line.unwrap_or(1), Some("link"), name.into_any()),
        Spot::Here => view! { <b>{name}</b> }.into_any(),
    }
}

/// Words for a place in a source file. They open it in the user's code
/// editor, unless the files are on another machine.
fn source_place(ix: &Index, file: &str, line: u32, class: Option<&'static str>, words: AnyView) -> AnyView {
    let Some(at) = ix.code_link(file, line) else {
        return view! { <span class="afar">{words}</span> }.into_any();
    };
    view! {
        <a class=class href=at title="Open in Visual Studio Code">
            {words}
        </a>
    }
    .into_any()
}

/// An artifact by its identifier and its title, to read.
fn artifact_chip(ix: &Arc<Index>, key: &str) -> AnyView {
    match ix.get(key) {
        Some(a) => view! {
            <span class="name">
                <Swatch at=ix.type_at(&a.prefix) />
                <b>{a.id.clone()}</b>
                " "
                {phrase(&a.title)}
            </span>
        }
        .into_any(),
        None => view! {
            <span class="name missing">
                <Swatch at=None />
                <b>{key.to_string()}</b>
                " does not exist"
            </span>
        }
        .into_any(),
    }
}

/// An artifact by its identifier and its title, to go to.
fn artifact_name(store: Store, ix: &Arc<Index>, key: &str) -> AnyView {
    if ix.find(key).is_none() {
        return artifact_chip(ix, key);
    }
    let (open, over, focus, menu) = (key.to_string(), key.to_string(), key.to_string(), key.to_string());
    view! {
        <button
            class="name"
            on:contextmenu=move |e| open_menu(store, &menu, &e)
            on:click=move |_| store.show(&open)
            on:dblclick=move |_| store.focus(&focus)
            on:mouseenter=move |_| store.hover.set(Some(over.clone()))
            on:mouseleave=move |_| store.hover.set(None)
        >
            {artifact_chip(ix, key)}
        </button>
    }
    .into_any()
}

/// Opens the choices for an artifact of a list.
fn open_menu(store: Store, key: &str, e: &ev::MouseEvent) {
    e.prevent_default();
    store.menu.set(Some(Menu { key: key.to_string(), x: f64::from(e.client_x()), y: f64::from(e.client_y()) }));
}

#[component]
fn App() -> impl IntoView {
    let store = Store::new();
    provide_context(store);
    store.load();
    set_interval(move || store.poll(), Duration::from_secs(2));
    window_event_listener(ev::focus, move |_| store.poll());
    window_event_listener(ev::popstate, move |_| store.follow_address());
    window_event_listener(ev::keydown, move |e| shortcut(store, &e));
    // A menu closes when the pointer goes down elsewhere.
    window_event_listener(ev::pointerdown, move |e| close_menus(store, e.target()));
    // The event does not rise from the menu, but the window sees it on its way down.
    let toggled = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| title_closed(&e));
    let _ = window().add_event_listener_with_callback_and_bool("toggle", toggled.as_ref().unchecked_ref(), true);
    toggled.forget();
    window_event_listener(ev::blur, move |_| store.menu.set(None));
    window_event_listener(ev::beforeunload, move |e| {
        store.keep_drafts();
        if store.drafts.with_untracked(|d| d.iter().any(|e| e.changed_now())) && local_storage_fails() {
            e.prevent_default();
        }
    });
    if let Ok(Some(m)) = window().match_media("(prefers-color-scheme: dark)") {
        let turned = Closure::<dyn FnMut(web_sys::MediaQueryListEvent)>::new(move |e: web_sys::MediaQueryListEvent| {
            store.system_turned(e.matches())
        });
        let _ = m.add_event_listener_with_callback("change", turned.as_ref().unchecked_ref());
        turned.forget();
    }
    // Drafts are kept a moment after each change.
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    Effect::new(move || {
        store.drafts.with(|d| d.iter().for_each(|e| e.draft.track()));
        timer.update_value(|t| {
            if let Some(t) = t.take() {
                t.clear();
            }
            *t = set_timeout_with_handle(move || store.keep_drafts(), Duration::from_millis(500)).ok();
        });
    });

    let panel = Memo::new(move |_| {
        let shown = store.shown.get();
        let editing = store.editing(&shown).is_some();
        (shown, editing)
    });
    // The links of rendered texts carry the colour of their artifact's type.
    let colours = move || {
        store.index.with(|ix| {
            let types = ix.spec.types.iter().enumerate();
            types
                .map(|(i, t)| {
                    format!(
                        "a.artifact[href^=\"#{}-\"]::before{{background:var(--t{})!important}}",
                        t.prefix,
                        i.min(draw::COLOURS)
                    )
                })
                .collect::<String>()
        })
    };
    let open = move || panel.with(|(s, _)| *s != Shown::Nothing);
    let editing = move || panel.with(|(_, e)| *e);
    view! {
        <style>{colours}</style>
        <navigator::TopBar />
        <main
            class="panes"
            class:editing=editing
            data-part=move || match store.front() {
                Part::List => "list",
                Part::Graph => "graph",
                Part::Panel => "panel",
            }
        >
            <Show
                when=move || store.loaded.get()
                fallback=move || {
                    view! {
                        <p class="starting">
                            {move || if store.away.get().is_none() { "Reading the specification…" } else { "" }}
                        </p>
                    }
                }
            >
                <Pane name="navigator" side=Side::Left first=292.0 least=200.0>
                    <navigator::Navigator />
                </Pane>
                <graph::Graph />
                <Show when=open>
                    <Pane
                        name=if editing() { "editor" } else { "reader" }
                        side=Side::Right
                        first=if editing() { EDITOR } else { 440.0 }
                        least=320.0
                    >
                        <section class="panel" aria-label="Artifact">
                            {move || {
                                let (shown, _) = panel.get();
                                match (store.editing(&shown), shown) {
                                    (Some(e), Shown::Passage(..)) => {
                                        view! { <passage::PassageEditor editing=e /> }.into_any()
                                    }
                                    (Some(e), _) => view! { <editor::Editor editing=e /> }.into_any(),
                                    (None, Shown::Artifact(key)) => view! { <reader::Reader key /> }.into_any(),
                                    (None, Shown::Section(name) | Shown::Passage(name, _)) => {
                                        view! { <reader::SectionReader name /> }.into_any()
                                    }
                                    (None, Shown::Between(a, b)) => view! { <navigator::Between a b /> }.into_any(),
                                    (None, Shown::New(_) | Shown::Nothing) => ().into_any(),
                                }
                            }}
                        </section>
                    </Pane>
                </Show>
            </Show>
        </main>
        <Parts />
        {move || store.menu.get().map(|m| view! { <overlay::CardMenu menu=m /> })}
        <dialogs::Dialogs />
        <dialogs::Notices />
    }
}

/// The parts of the page, to choose from where the window shows one at a time.
#[component]
fn Parts() -> impl IntoView {
    let store = store::store();
    let part = move |part: Part, name: Signal<String>| {
        view! {
            <button
                class="tab"
                aria-current=move || (store.front() == part).then_some("page")
                on:click=move |_| store.bring(part)
            >
                <span class="cut">{move || name.get()}</span>
            </button>
        }
    };
    // A drawing takes the graph's place, and so does a page of the help.
    let graph = move || {
        match (store.help(), store.viewing.with(Option::is_some)) {
            (Some(_), _) => "Help",
            (None, true) => "Drawing",
            (None, false) => "Graph",
        }
        .to_string()
    };
    let open = Signal::derive(move || match store.shown.get() {
        Shown::Nothing => String::new(),
        Shown::Artifact(key) => key,
        Shown::New(_) => "New artifact".to_string(),
        Shown::Section(name) | Shown::Passage(name, _) => {
            store.index.with(|ix| ix.section(&name).map_or(&ix.spec.title, |s| &s.title).replace('`', ""))
        }
        Shown::Between(a, b) => format!("{a} and {b}"),
    });
    view! {
        <nav class="parts" aria-label="Parts of the page">
            {part(Part::List, Signal::stored("List".to_string()))}
            {part(Part::Graph, Signal::derive(graph))}
            <Show when=move || !open.with(String::is_empty)>{part(Part::Panel, open)}</Show>
        </nav>
    }
}

/// Whether the browser keeps nothing for this page, so that closing it loses
/// what is not saved.
fn local_storage_fails() -> bool {
    store::local_storage().is_none_or(|s| s.set_item("reqman-probe", "1").is_err())
}

fn close_menus(store: Store, target: Option<web_sys::EventTarget>) {
    let inside = target.and_then(|t| t.dyn_into::<web_sys::Node>().ok());
    let card = document().query_selector(".card-menu").ok().flatten();
    if card.is_some_and(|m| !m.contains(inside.as_ref())) {
        store.menu.set(None);
    }
    let Ok(open) = document().query_selector_all("details.menu[open]") else { return };
    for i in 0..open.length() {
        if let Some(menu) = open.get(i).filter(|m| !m.contains(inside.as_ref())) {
            let _ = menu.unchecked_into::<web_sys::Element>().remove_attribute("open");
        }
    }
}

/// Gives the button of a menu its title only while the menu is closed. GTK's
/// web view shows the title again once the pointer moves on the button, and
/// would cover the first entries with it.
fn title_closed(toggled: &web_sys::Event) {
    let menu = toggled.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
    let Some(menu) = menu.filter(|m| m.matches("details.menu").unwrap_or(false)) else { return };
    let Some(button) = menu.query_selector("summary").ok().flatten() else { return };
    let (from, to) = if menu.has_attribute("open") { ("title", "data-title") } else { ("data-title", "title") };
    if let Some(words) = button.get_attribute(from) {
        let _ = button.set_attribute(to, &words);
        let _ = button.remove_attribute(from);
    }
}

/// Whether the user is typing in a field.
fn typing() -> bool {
    let Some(e) = document().active_element() else { return false };
    matches!(e.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT") || e.closest(".cm-editor").ok().flatten().is_some()
}

/// The keys that work anywhere on the page.
fn shortcut(store: Store, e: &ev::KeyboardEvent) {
    let command = e.ctrl_key() || e.meta_key();
    let key = e.key();
    let editing = || untrack(|| store.editing(&store.shown.get()));
    let search = || {
        let go = || {
            if let Some(i) = document().get_element_by_id("search") {
                let i: web_sys::HtmlInputElement = i.unchecked_into();
                let _ = i.focus();
                i.select();
            }
        };
        if store::narrow() {
            // It is there once the list is in front.
            store.bring(Part::List);
            request_animation_frame(go);
        } else {
            go();
        }
    };
    match (command, key.as_str()) {
        (true, "k") => search(),
        (true, "s") => {
            if let Some(e) = editing() {
                store.save(e);
            }
        }
        (false, "Escape") => {
            if store.dialog.with_untracked(Option::is_some) {
                return;
            }
            if store.carried.with_untracked(Option::is_some) {
                store.put_down();
            } else if store.picking.with_untracked(Option::is_some) {
                store.stop_picking();
            } else if store.enlarges() && !e.default_prevented() {
                store.close_drawing();
            } else if untrack(|| store.help()).is_some() && !e.default_prevented() {
                store.close_help();
            } else if !typing() && editing().is_none() {
                store.set_shown(Shown::Nothing);
            } else {
                return;
            }
        }
        (false, "F1") if store.dialog.with_untracked(Option::is_none) => store.open_help_again(),
        (false, _) if typing() || e.alt_key() || store.dialog.with_untracked(Option::is_some) => return,
        (false, "/") => search(),
        (false, "e") => match store.shown.get_untracked() {
            Shown::Artifact(k) => store.edit(&k),
            Shown::Section(name) => store.edit_section(&name),
            _ => return,
        },
        (false, "n") => store.start_blank(),
        (false, "f") => match store.shown.get_untracked() {
            Shown::Artifact(k) => store.focus(&k),
            _ => return,
        },
        (false, "m") => match store.shown.get_untracked() {
            Shown::Artifact(k) if editing().is_none() => store.ask_place(&k),
            _ => return,
        },
        (false, "p") => match Place::of(&store.shown.get_untracked()) {
            Some(p) => store.toggle_pin(p),
            None => return,
        },
        (false, "[" | "]") => {
            let here = store.shown.get_untracked();
            let next = here.artifact().and_then(|k| store.now().beside(k, key == "]").map(str::to_string));
            match next {
                Some(k) => store.show(&k),
                None => return,
            }
        }
        (false, "?") => store.dialog.set(Some(store::Dialog::Keys)),
        _ => return,
    }
    e.prevent_default();
}

/// Wide enough for the text editor to show the sources' lines as they are.
const EDITOR: f64 = 664.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

/// A part of the page whose width the user sets, and the browser keeps.
#[component]
fn Pane(name: &'static str, side: Side, first: f64, least: f64, children: Children) -> impl IntoView {
    let shelf = format!("reqman-width:{name}");
    let width = RwSignal::new(kept(&shelf).and_then(|w| w.parse().ok()).unwrap_or(first));
    let dragging = RwSignal::new(None::<(f64, f64)>);
    let (pane, grip) = (NodeRef::<html::Div>::new(), NodeRef::<html::Div>::new());
    // The window may leave it less than the user asked for.
    let taken =
        move || pane.get_untracked().map(|p| p.get_bounding_client_rect().width()).unwrap_or(width.get_untracked());
    let set = move |w: f64| {
        let most = window().inner_width().ok().and_then(|w| w.as_f64()).unwrap_or(1200.0) - 420.0;
        width.set(w.clamp(least, most.max(least)));
    };
    let shelf = StoredValue::new(shelf);
    let store_width = move || shelf.with_value(|s| keep(s, &format!("{:.0}", width.get_untracked())));
    let down = move |e: ev::PointerEvent| {
        if let Some(g) = grip.get_untracked() {
            let _ = g.set_pointer_capture(e.pointer_id());
        }
        dragging.set(Some((f64::from(e.client_x()), taken())));
        e.prevent_default();
    };
    let moved = move |e: ev::PointerEvent| {
        if let Some((x, w)) = dragging.get_untracked() {
            let by = f64::from(e.client_x()) - x;
            set(if side == Side::Left { w + by } else { w - by });
        }
    };
    let up = move |_| {
        if dragging.get_untracked().is_some() {
            dragging.set(None);
            store_width();
        }
    };
    let key = move |e: ev::KeyboardEvent| {
        let by = match e.key().as_str() {
            "ArrowLeft" => -24.0,
            "ArrowRight" => 24.0,
            _ => return,
        };
        set(taken() + if side == Side::Left { by } else { -by });
        store_width();
        e.prevent_default();
    };
    let grip = view! {
        <div
            node_ref=grip
            class="grip"
            class:dragging=move || dragging.get().is_some()
            role="separator"
            aria-orientation="vertical"
            aria-label="Width"
            tabindex="0"
            on:pointerdown=down
            on:pointermove=moved
            on:pointerup=up
            on:keydown=key
            on:dblclick=move |_| {
                set(first);
                store_width();
            }
        ></div>
    };
    let body = view! {
        <div node_ref=pane class="pane" style:width=move || format!("{:.0}px", width.get())>
            {children()}
        </div>
    };
    if side == Side::Left {
        view! {
            {body}
            {grip}
        }
        .into_any()
    } else {
        view! {
            {grip}
            {body}
        }
        .into_any()
    }
}

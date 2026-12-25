//! The help on the page: its menu in the bar at the top, and a page of it in
//! the middle, in the place of the graph. What is open beside it, an edit
//! too, stays as it is.

// IMP-UI.HELP-01: satisfy FDS-EDIT.HELP-01 partial: steps 2, 3, 5 and 7, the pictures of step 6, and the failures; help.rs of reqman-editor gives the pages and draws their examples

use super::drawing::Figures;
use super::icons::Icon;
use super::net;
use super::picker::into_view;
use super::store::{Dialog, Store, store};
use super::{close_menus, reader::link_at};
use crate::route;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use reqman_api::HelpPage;
use wasm_bindgen::JsCast;

/// The menu of help, in the bar at the top.
#[component]
pub fn HelpMenu() -> impl IntoView {
    let store = store();
    let pages = move || {
        let pages = store.index.with(|ix| ix.spec.help.pages.clone());
        let page = |p: reqman_api::Topic| {
            let name = p.name;
            view! {
                <button
                    class="choice"
                    on:click=move |_| {
                        close_menus(store, None);
                        store.open_help(&name);
                    }
                >
                    <Icon name="file" />
                    <span class="grow">{p.title}</span>
                </button>
            }
        };
        pages.into_iter().map(page).collect_view()
    };
    view! {
        <details class="menu helps">
            <summary class="button" title="Help on reqman and its LaTeX (F1)">
                <Icon name="help" />
                <span class="word">"Help"</span>
                <Icon name="down" />
            </summary>
            <div class="sheet">
                {pages} <div class="apart" role="separator"></div>
                <button
                    class="choice"
                    on:click=move |_| {
                        close_menus(store, None);
                        store.dialog.set(Some(Dialog::Keys));
                    }
                >
                    <Icon name="keys" />
                    <span class="grow">"Keys and mouse"</span>
                    <kbd>"?"</kbd>
                </button> <div class="apart" role="separator"></div>
                <p class="note release">{move || release(store)}</p>
            </div>
        </details>
    }
}

/// The name and the version of the release.
fn release(store: Store) -> String {
    store.index.with(|ix| format!("reqman {}", ix.spec.help.release))
}

/// The page of help that the address names, unless the user is choosing an
/// artifact on the graph.
#[component]
pub fn HelpPane() -> impl IntoView {
    let store = store();
    let open = Memo::new(move |_| store.help().is_some() && store.picking.with(Option::is_none));
    view! {
        <Show when=move || open.get()>
            <Help />
        </Show>
    }
}

/// What has the keys, to have them back when the help closes.
fn focused() -> Option<web_sys::HtmlElement> {
    document().active_element()?.dyn_into().ok()
}

#[component]
fn Help() -> impl IntoView {
    let store = store();
    let text = NodeRef::<html::Div>::new();
    let shell = NodeRef::<html::Section>::new();
    // The help still shows its page while it closes.
    let name = Memo::new(move |before: Option<&String>| store.help().or_else(|| before.cloned()).unwrap_or_default());
    let page = RwSignal::new(None::<Result<HelpPage, String>>);
    // The headings of the page, to go to.
    let parts = RwSignal::new(Vec::<String>::new());
    let before = StoredValue::new_local(focused());
    on_cleanup(move || {
        let inside = shell.get_untracked().is_some_and(|s| focused().is_none_or(|f| s.contains(Some(&f))));
        let back = before.try_get_value().flatten().filter(|b| b.is_connected());
        if let (true, Some(back)) = (inside, back) {
            // Once the help is gone.
            request_animation_frame(move || {
                let _ = back.focus();
            });
        }
    });
    Effect::new(move || {
        let wanted = name.get();
        spawn_local(async move {
            let got = net::get::<HelpPage>(&format!("help/{wanted}")).await;
            // Another page was chosen meanwhile, or none.
            if name.try_get_untracked().is_some_and(|n| n == wanted) {
                page.try_set(Some(got.map_err(|e| e.message())));
            }
        });
    });
    let figures = StoredValue::new_local(Figures::of_help());
    Effect::new(move || {
        let Some(div) = text.get() else { return };
        let html = page.with(|p| match p {
            Some(Ok(p)) => p.html.clone(),
            _ => String::new(),
        });
        let Ok(fresh) = document().create_element("div") else { return };
        fresh.set_inner_html(&html);
        figures.update_value(|f| f.place(&fresh));
        div.set_text_content(None);
        while let Some(child) = fresh.first_child() {
            let _ = div.append_child(&child);
        }
        parts.set(headings(&div).iter().map(|h| h.text_content().unwrap_or_default()).collect());
        // A narrow window lists the pages in one line, which scrolls.
        into_view(".book nav [aria-current]");
        if let Some(scroll) = div.parent_element() {
            scroll.set_scroll_top(0);
            // The keys scroll the page, and tell no outline of it.
            let quiet = web_sys::FocusOptions::new();
            let _ = js_sys::Reflect::set(&quiet, &"focusVisible".into(), &false.into());
            quiet.set_prevent_scroll(true);
            let _ = scroll.unchecked_into::<web_sys::HtmlElement>().focus_with_options(&quiet);
        }
    });
    let go = move |n: usize| {
        if let Some(h) = text.get_untracked().and_then(|t| headings(&t).into_iter().nth(n)) {
            h.scroll_into_view();
        }
    };
    let click = move |e: leptos::ev::MouseEvent| {
        let Some((_, href)) = link_at(e.target()) else { return };
        e.prevent_default();
        match route::help_at(&href) {
            Some(page) => store.open_help(page),
            None => {
                let _ = window().open_with_url_and_target_and_features(&href, "_blank", "noopener");
            }
        }
    };
    let contents = move || {
        let pages = store.index.with(|ix| ix.spec.help.pages.clone());
        let entry = |p: reqman_api::Topic| {
            let (here, to) = (p.name.clone(), p.name.clone());
            let here = Memo::new(move |_| name.with(|n| *n == here));
            let below = move || {
                let part = |(n, words): (usize, String)| {
                    view! {
                        <button class="part" on:click=move |_| go(n)>
                            {words}
                        </button>
                    }
                };
                here.get().then(|| parts.get().into_iter().enumerate().map(part).collect_view())
            };
            view! {
                <button
                    class="page"
                    aria-current=move || here.get().then_some("page")
                    on:click=move |_| store.open_help(&to)
                >
                    {p.title}
                </button>
                {below}
            }
        };
        pages.into_iter().map(entry).collect_view()
    };
    view! {
        <section node_ref=shell class="help" aria-label="Help">
            <header>
                <b>"Help"</b>
                <span class="quiet cut grow">{move || release(store)}</span>
                <button type="button" class="tool" title="Close the help (Esc)" on:click=move |_| store.close_help()>
                    <Icon name="close" />
                </button>
            </header>
            <div class="book">
                <nav aria-label="Pages of the help">{contents}</nav>
                <div class="scroll" tabindex="-1">
                    {move || match page.get() {
                        Some(Ok(p)) => view! { <h2>{p.title}</h2> }.into_any(),
                        Some(Err(why)) => view! { <p class="note">{why}</p> }.into_any(),
                        None => view! { <p class="note">"Opening the page…"</p> }.into_any(),
                    }}
                    <div node_ref=text class="prose section-text" on:click=click></div>
                </div>
            </div>
        </section>
    }
}

/// The headings of a page, without those in its examples.
fn headings(text: &web_sys::Element) -> Vec<web_sys::Element> {
    let Ok(found) = text.query_selector_all(":scope > h2") else { return Vec::new() };
    (0..found.length()).filter_map(|i| found.get(i)?.dyn_into().ok()).collect()
}

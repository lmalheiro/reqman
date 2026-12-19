//! A field that holds an artifact: the user types some of its identifier or
//! its title and chooses among those that hold it, or chooses it on the
//! graph.

// IMP-UI.PICKER-01: satisfy FRE-EDIT.OFFER-01

use super::icons::{Icon, Swatch};
use super::store::{Picking, store};
use leptos::ev;
use leptos::html;
use leptos::prelude::*;

/// The most artifacts offered at a time. A longer text narrows them.
const OFFERED: usize = 40;

/// Scrolls the least that shows an element.
pub fn into_view(selector: &str) {
    if let Ok(Some(e)) = document().query_selector(selector) {
        let to = web_sys::ScrollIntoViewOptions::new();
        to.set_block(web_sys::ScrollLogicalPosition::Nearest);
        e.scroll_into_view_with_scroll_into_view_options(&to);
    }
}

#[component]
pub fn ArtifactField(
    /// The identifier that the field holds.
    #[prop(into)]
    value: Signal<String>,
    /// Takes the identifier and the key of the artifact chosen. The key is
    /// empty for one that does not exist.
    set: Callback<(String, String)>,
    /// The field that the graph would fill.
    picking: Picking,
    label: &'static str,
    /// Whether it may name an artifact that nobody has written yet.
    #[prop(optional)]
    ahead: bool,
    /// Whether the user is typing in it. It takes the keys at once if this
    /// is so from the start.
    #[prop(optional)]
    open: RwSignal<bool>,
    /// Puts the likely ones first.
    #[prop(optional)]
    order: Option<Callback<Vec<usize>, Vec<usize>>>,
) -> impl IntoView {
    let store = store();
    let picking = StoredValue::new(picking);
    let input = NodeRef::<html::Input>::new();
    let text = RwSignal::new(String::new());
    let at = RwSignal::new(0usize);
    let offers = Memo::new(move |_| {
        if !open.get() {
            return Vec::new();
        }
        let mut found = store.index.with(|ix| text.with(|t| ix.offer(t)));
        if let Some(order) = order {
            found = order.run(found);
        }
        found.truncate(OFFERED);
        found
    });
    // The identifier typed, where it may come before its artifact.
    let typed = Memo::new(move |_| {
        let t = text.get().trim().to_uppercase();
        let whole = t.matches('-').count() == 2
            && t.rsplit('-').next().is_some_and(|v| v.len() >= 2 && v.bytes().all(|b| b.is_ascii_digit()));
        let known = t.rsplit_once('-').is_some_and(|(k, _)| store.index.with(|ix| ix.find(k).is_some()));
        (ahead && whole && !known).then_some(t)
    });
    let begin = move || {
        text.set(String::new());
        at.set(0);
        open.set(true);
        request_animation_frame(move || {
            if let Some(i) = input.get_untracked() {
                let _ = i.focus();
            }
            // With what it offers in view.
            request_animation_frame(|| into_view(".offers"));
        });
    };
    if open.get_untracked() {
        begin();
    }
    let end = move || {
        open.try_set(false);
    };
    let choose = move |n: usize| {
        let ix = store.now();
        let found = offers.get_untracked();
        if let Some(&i) = found.get(n) {
            let a = ix.artifact(i);
            set.run((a.id.clone(), a.key.clone()));
        } else if let Some(id) = typed.get_untracked() {
            set.run((id, String::new()));
        } else {
            return;
        }
        end();
    };
    let key = move |e: ev::KeyboardEvent| {
        let last =
            (offers.with_untracked(Vec::len) + usize::from(typed.with_untracked(Option::is_some))).saturating_sub(1);
        match e.key().as_str() {
            "ArrowDown" => at.update(|a| *a = (*a + 1).min(last)),
            "ArrowUp" => at.update(|a| *a = a.saturating_sub(1)),
            "Enter" => choose(at.get_untracked()),
            "Escape" => end(),
            _ => return,
        }
        e.prevent_default();
        e.stop_propagation();
        request_animation_frame(|| into_view(".offers [aria-selected=true]"));
    };
    let held = move || {
        let id = value.get();
        let ix = store.index.get();
        let artifact = id.rsplit_once('-').and_then(|(k, _)| ix.get(k));
        match (id.is_empty(), artifact) {
            (true, _) => view! { <span class="quiet">"Choose an artifact"</span> }.into_any(),
            (_, Some(a)) => view! {
                <Swatch at=ix.type_at(&a.prefix) />
                <b>{a.id.clone()}</b>
                <span class="cut">{a.title.clone()}</span>
            }
            .into_any(),
            (_, None) => view! {
                <Swatch at=ix.type_at(id.split('-').next().unwrap_or_default()) />
                <b>{id}</b>
                <span class="quiet">{if ahead { "not written yet" } else { "does not exist" }}</span>
            }
            .into_any(),
        }
    };
    let waiting = move || store.picking.with(|p| picking.with_value(|mine| p.as_ref() == Some(mine)));
    view! {
        <div class="artifact-field" class:open=move || open.get() class:waiting=waiting>
            <Show
                when=move || open.get()
                fallback=move || {
                    view! {
                        <button
                            type="button"
                            class="field held"
                            aria-label=label
                            title=move || value.get()
                            on:click=move |_| begin()
                        >
                            {held}
                        </button>
                    }
                }
            >
                <input
                    node_ref=input
                    class="field"
                    aria-label=label
                    role="combobox"
                    aria-expanded="true"
                    placeholder="Some of its identifier or title"
                    autocomplete="off"
                    spellcheck="false"
                    prop:value=move || text.get()
                    on:input=move |e| {
                        text.set(event_target_value(&e));
                        at.set(0);
                    }
                    on:keydown=key
                    // After the click on an offer, which takes the focus away.
                    on:blur=move |_| set_timeout(end, std::time::Duration::from_millis(160))
                />
                <div class="offers" role="listbox">
                    {move || {
                        let ix = store.index.get();
                        let found = offers.get();
                        let n = found.len();
                        let rows = found
                            .into_iter()
                            .enumerate()
                            .map(|(n, i)| {
                                let a = ix.artifact(i);
                                view! {
                                    <div
                                        class="offer"
                                        role="option"
                                        aria-selected=move || (at.get() == n).to_string()
                                        on:mousedown=move |e| {
                                            e.prevent_default();
                                            choose(n);
                                        }
                                    >
                                        <Swatch at=ix.type_at(&a.prefix) />
                                        <b>{a.id.clone()}</b>
                                        <span class="cut">{a.title.clone()}</span>
                                        <span class="quiet">{a.status.clone()}</span>
                                    </div>
                                }
                            })
                            .collect_view();
                        let new = typed
                            .get()
                            .map(|id| {
                                view! {
                                    <div
                                        class="offer"
                                        role="option"
                                        aria-selected=move || (at.get() == n).to_string()
                                        on:mousedown=move |e| {
                                            e.prevent_default();
                                            choose(n);
                                        }
                                    >
                                        <Icon name="plus" />
                                        <b>{id}</b>
                                        <span class="quiet">"not written yet"</span>
                                    </div>
                                }
                            });
                        let none = (n == 0 && new.is_none())
                            .then(|| {
                                view! {
                                    <p class="note">
                                        {if ahead {
                                            "No artifact holds that text. Write a whole identifier to expect one that is not written yet."
                                        } else {
                                            "No artifact holds that text."
                                        }}
                                    </p>
                                }
                            });
                        view! {
                            {rows}
                            {new}
                            {none}
                        }
                    }}
                </div>
            </Show>
            <button
                type="button"
                class="tool"
                title="Choose it on the graph"
                aria-pressed=move || waiting().to_string()
                on:click=move |_| store.picking.set(if waiting() { None } else { Some(picking.get_value()) })
            >
                <Icon name="target" />
            </button>
        </div>
    }
}

//! Over the graph: what it shows, the types with their colours, and the
//! filters.

use super::count;
use super::icons::{Icon, MarkIcon, Swatch};
use super::store::store;
use crate::marks::Mark;
use crate::route::{Around, DEEPEST, Direction, Scope};
use leptos::prelude::*;
use std::collections::BTreeMap;

/// The choice of what the graph shows.
#[component]
pub fn Scopes(list: RwSignal<bool>) -> impl IntoView {
    let store = store();
    let shown = move || store.shown.get().artifact().map(str::to_string);
    let around = Memo::new(move |_| match store.scope.get() {
        Scope::Around(a) => Some(a),
        _ => None,
    });
    let set = move |change: fn(&mut Around, Direction), direction: Direction| {
        if let Some(mut a) = around.get_untracked() {
            change(&mut a, direction);
            store.set_scope(Scope::Around(a));
        }
    };
    // The domain that the second tab leads to: that of the graph, or else of
    // what is open beside it.
    let domain = Memo::new(move |_| {
        let of = |k: String| store.index.with(|ix| ix.get(&k).map(|a| a.domain.clone()));
        match store.scope.get() {
            Scope::Domain(d) => Some(d),
            Scope::Around(a) => of(a.key),
            _ => shown().and_then(of),
        }
    });
    let focus = Memo::new(move |_| around.get().map(|a| a.key).or_else(shown));
    let is = move |scope: fn(&Scope) -> bool| move || store.scope.with(scope).then_some("page");
    let in_domain = is(|s| matches!(s, Scope::Domain(_)));
    let direction = move |name: &'static str, icon: &'static str, title: &'static str, d: Direction| {
        view! {
            <button
                class="tool wide"
                title=title
                aria-pressed=move || (around.get().is_some_and(|a| a.direction == d)).to_string()
                on:click=move |_| set(|a, d| a.direction = d, d)
            >
                <Icon name=icon />
                <span class="word">{name}</span>
            </button>
        }
    };
    view! {
        <header class="scopes">
            <nav class="tabs" aria-label="What the graph shows">
                <button
                    class="tab"
                    aria-current=is(|s| *s == Scope::Domains)
                    on:click=move |_| store.set_scope(Scope::Domains)
                >
                    "Domains"
                </button>
                {move || {
                    domain
                        .get()
                        .map(|d| {
                            let to = d.clone();
                            view! {
                                <button
                                    class="tab"
                                    aria-current=in_domain
                                    title="The artifacts of this domain"
                                    on:click=move |_| store.set_scope(Scope::Domain(to.clone()))
                                >
                                    {d}
                                </button>
                            }
                        })
                }}
                {move || {
                    focus
                        .get()
                        .map(|k| {
                            let to = k.clone();
                            view! {
                                <button
                                    class="tab"
                                    aria-current=move || around.with(Option::is_some).then_some("page")
                                    title="Only this artifact and those around it (double-click a card)"
                                    on:click=move |_| store.focus(&to)
                                >
                                    <span class="quiet">"Around "</span>
                                    <span class="cut">{k}</span>
                                </button>
                            }
                        })
                }}
                <button
                    class="tab"
                    aria-current=is(|s| *s == Scope::Everything)
                    on:click=move |_| store.set_scope(Scope::Everything)
                >
                    "Everything"
                </button>
            </nav>
            <span class="spacer"></span>
            <Show when=move || around.with(Option::is_some)>
                <div class="group direction" role="group" aria-label="Direction">
                    {direction("Up", "left", "What it derives from, refines, satisfies or verifies", Direction::Up)}
                    {direction("Both", "both", "Both ways", Direction::Both)}
                    {direction(
                        "Down",
                        "right",
                        "What derives from it, refines, satisfies or verifies it",
                        Direction::Down,
                    )}
                </div>
                <div class="group" role="group" aria-label="Depth">
                    <button
                        class="tool"
                        title="One step less"
                        disabled=move || around.get().is_none_or(|a| a.depth <= 1)
                        on:click=move |_| set(|a, _| a.depth -= 1, Direction::Both)
                    >
                        <Icon name="minus" />
                    </button>
                    <span class="value" title="How many relationships away">
                        {move || around.get().map(|a| count(a.depth as usize, "step", "steps"))}
                    </span>
                    <button
                        class="tool"
                        title="One step more"
                        disabled=move || around.get().is_none_or(|a| a.depth >= DEEPEST)
                        on:click=move |_| set(|a, _| a.depth += 1, Direction::Both)
                    >
                        <Icon name="plus" />
                    </button>
                </div>
            </Show>
            <button
                class="tool framed"
                title="The same as a table"
                aria-pressed=move || list.get().to_string()
                on:click=move |_| list.update(|l| *l = !*l)
            >
                <Icon name="table" />
            </button>
        </header>
    }
}

/// The types with their colours, which also hide and show them, and the
/// filters of marks and kinds.
#[component]
pub fn Legend() -> impl IntoView {
    let store = store();
    let types = move || {
        let ix = store.index.get();
        let counts = store.view.with(|v| v.types().to_vec());
        ix.spec
            .types
            .iter()
            .enumerate()
            .filter(|(i, _)| counts.get(*i).is_some_and(|n| *n > 0))
            .map(|(i, t)| {
                let prefix = t.prefix.clone();
                let (pressed, toggled, alone) = (prefix.clone(), prefix.clone(), prefix.clone());
                let all: Vec<String> = ix.spec.types.iter().map(|t| t.prefix.clone()).collect();
                let every = all.clone();
                view! {
                    <button
                        class="type"
                        title=format!(
                            "{}. Click to hide or show them, Shift+click or double-click to see them alone.",
                            t.description.trim_end_matches('.'),
                        )
                        aria-pressed=move || store.filter.with(|f| !f.types.contains(&pressed)).to_string()
                        on:click=move |ev| {
                            store
                                .filter
                                .update(|f| {
                                    if ev.shift_key() {
                                        f.alone(&toggled, &every);
                                    } else if !f.types.remove(&toggled) {
                                        f.types.insert(toggled.clone());
                                    }
                                })
                        }
                        on:dblclick=move |_| store.filter.update(|f| f.alone(&alone, &all))
                    >
                        <Swatch at=Some(i) />
                        {prefix}
                        <span class="n">{counts[i]}</span>
                    </button>
                }
            })
            .collect_view()
    };
    let kinds = move || {
        let ix = store.index.get();
        let mut used: BTreeMap<String, usize> = BTreeMap::new();
        for l in ix.spec.artifacts.iter().flat_map(|a| &a.links) {
            *used.entry(l.kind.clone()).or_default() += 1;
        }
        ix.spec
            .kinds
            .iter()
            .filter_map(|k| Some((k.clone(), *used.get(&k.name)?)))
            .map(|(k, n)| {
                let (checked, toggled) = (k.name.clone(), k.name.clone());
                view! {
                    <label class="choice">
                        <input
                            type="checkbox"
                            prop:checked=move || store.filter.with(|f| !f.kinds.contains(&checked))
                            on:change=move |_| {
                                store
                                    .filter
                                    .update(|f| {
                                        if !f.kinds.remove(&toggled) {
                                            f.kinds.insert(toggled.clone());
                                        }
                                    })
                            }
                        />
                        <KindLine kind=k.name.clone() />
                        <span class="grow">{k.name.clone()}</span>
                        <span class="n">{n}</span>
                    </label>
                }
            })
            .collect_view()
    };
    let mark = move || store.filter.with(|f| f.mark.clone());
    let marks = move || {
        let ix = store.index.get();
        let statuses = ix.spec.statuses.iter().map(|s| Mark::Status(s.clone()));
        Mark::SHOWN
            .iter()
            .cloned()
            .chain(statuses)
            .filter_map(|m| {
                let n = (0..ix.spec.artifacts.len()).filter(|&i| ix.marked(i, &m)).count();
                (n > 0).then_some((m, n))
            })
            .map(|(m, n)| {
                let (chosen, choose) = (m.clone(), m.clone());
                view! {
                    <label class="choice" title=m.meaning()>
                        <input
                            type="radio"
                            name="mark"
                            prop:checked=move || mark().as_ref() == Some(&chosen)
                            on:change=move |_| store.set_mark(Some(choose.clone()))
                        />
                        <span class="sign" aria-hidden="true">
                            <MarkIcon mark=m.clone() />
                        </span>
                        <span class="grow capital">{m.word().to_string()}</span>
                        <span class="n">{n}</span>
                    </label>
                }
            })
            .collect_view()
    };
    let words = move || {
        store.filter.with(|f| {
            let mark = f.mark.as_ref().map(|m| format!("Only {}", m.word()));
            let kinds = (!f.kinds.is_empty()).then(|| format!("{} hidden", count(f.kinds.len(), "kind", "kinds")));
            let words: Vec<String> = mark.into_iter().chain(kinds).collect();
            if words.is_empty() { "Filter".to_string() } else { words.join(", ") }
        })
    };
    let on = move || store.filter.with(|f| f.mark.is_some() || !f.kinds.is_empty());
    view! {
        <div class="legend">
            {types} <span class="spacer"></span> <Show when=move || store.filter.with(|f| !f.is_empty())>
                <button class="link" on:click=move |_| store.filter.set(Default::default())>
                    "Show all"
                </button>
            </Show> <details class="menu">
                <summary class="button small" class:on=on title="Choose by mark, status or kind">
                    <Icon name="filter" />
                    <span class="word">{words}</span>
                    <Icon name="down" />
                </summary>
                <div class="sheet right">
                    <h4>"Artifacts"</h4>
                    <label class="choice">
                        <input
                            type="radio"
                            name="mark"
                            prop:checked=move || mark().is_none()
                            on:change=move |_| store.set_mark(None)
                        />
                        <span class="sign"></span>
                        <span class="grow">"All of them"</span>
                    </label>
                    {marks}
                    <h4>"Relationships"</h4>
                    {kinds}
                </div>
            </details>
        </div>
    }
}

/// How the graph draws the relationships of a kind.
#[component]
pub fn KindLine(kind: String) -> impl IntoView {
    let (dash, tone) = match kind.as_str() {
        "deriveReqt" | "refine" => ("5 3", ""),
        "trace" => ("1.5 3", ""),
        "copies" => ("7 2 1.5 2", ""),
        "conflictsWith" => ("", "serious"),
        _ => ("", ""),
    };
    view! {
        <svg class=format!("kind-line {tone}") viewBox="0 0 30 10" width="30" height="10" aria-hidden="true">
            <path d="M6 5H30" stroke-dasharray=dash fill="none" />
            {(kind != "conflictsWith").then(|| view! { <path class="tip" d="M0 5L7 2V8Z" /> })}
        </svg>
    }
}

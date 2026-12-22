//! What shows over the graph: the same as a table, the words about what the
//! pointer rests on, and what can be done with an artifact.

use super::choices::KindLine;
use super::icons::{Icon, MarkIcon, Swatch};
use super::store::{Menu, Picking, Shape, store};
use super::{artifact_chip, count, message_in_list};
use crate::marks::Mark;
use crate::route::Scope;
use crate::starts;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use reqman_api::Field;
use reqman_layout::Size;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

/// What the pointer rests on, and where the words about it go.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    pub x: f64,
    pub y: f64,
    pub about: About,
}

#[derive(Clone, Debug, PartialEq)]
pub enum About {
    Artifact(usize),
    Domain(usize),
    Links(Vec<(usize, usize)>),
    /// The handle from which a relationship is drawn.
    Handle,
}

/// What the graph shows, in words.
pub fn summary(shape: &Shape) -> String {
    let relationships = |n: usize| count(n, "relationship", "relationships");
    match shape {
        Shape::Domains(d) => {
            let links = d.edges.iter().map(|e| e.links.len()).sum();
            format!("{}, {} between them", count(d.nodes.len(), "domain", "domains"), relationships(links))
        }
        Shape::Artifacts(v) => {
            format!("{}, {}", count(v.nodes.len(), "artifact", "artifacts"), relationships(v.edges.len()))
        }
    }
}

/// What the graph shows, as a table.
#[component]
pub fn Listing() -> impl IntoView {
    let store = store();
    let rows = move || {
        let ix = store.index.get();
        store.view.with(|v| match v {
            Shape::Domains(d) => d
                .nodes
                .iter()
                .enumerate()
                .map(|(i, counts)| {
                    let name = ix.domains[i].name.clone();
                    let to = name.clone();
                    let types = ix
                        .spec
                        .types
                        .iter()
                        .zip(counts)
                        .filter(|(_, n)| **n > 0)
                        .map(|(t, n)| format!("{n} {}", t.prefix))
                        .collect::<Vec<_>>()
                        .join(", ");
                    view! {
                        <tr on:click=move |_| store.set_scope(Scope::Domain(to.clone()))>
                            <td>
                                <button>
                                    <b>{name}</b>
                                </button>
                            </td>
                            <td>{ix.domains[i].title.clone()}</td>
                            <td class="number">{counts.iter().sum::<usize>()}</td>
                            <td colspan="2">{types}</td>
                        </tr>
                    }
                    .into_any()
                })
                .collect_view(),
            Shape::Artifacts(v) => v
                .nodes
                .iter()
                .map(|n| {
                    let a = ix.artifact(n.artifact);
                    let (key, open) = (a.key.clone(), a.key.clone());
                    let met = a.obligations.iter().filter(|o| o.met).count();
                    let covered = if a.obligations.is_empty() {
                        "–".to_string()
                    } else {
                        format!("{met} of {}", a.obligations.len())
                    };
                    view! {
                        <tr
                            class:chosen=move || store.shown.with(|s| s.artifact() == Some(&key))
                            on:click=move |_| store.show(&open)
                        >
                            <td class="id">
                                <button>
                                    <Swatch at=ix.type_at(&a.prefix) />
                                    {a.id.clone()}
                                </button>
                            </td>
                            <td>{a.title.clone()}</td>
                            <td>{a.status.clone()}</td>
                            <td>{covered}</td>
                            <td>
                                {ix
                                    .marks(n.artifact)
                                    .into_iter()
                                    .map(|m| view! { <MarkIcon mark=m word=true /> })
                                    .collect_view()}
                            </td>
                        </tr>
                    }
                    .into_any()
                })
                .collect_view(),
        })
    };
    let heads = move || match store.view.with(|v| matches!(v, Shape::Domains(_))) {
        true => ["Domain", "Title", "Artifacts", "Types", ""],
        false => ["Identifier", "Title", "Status", "Covered", "Marks"],
    };
    view! {
        <div class="listing">
            <table>
                <thead>
                    <tr>{move || heads().into_iter().map(|h| view! { <th>{h}</th> }).collect_view()}</tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
            <p class="note">{move || store.view.with(summary)}</p>
        </div>
    }
}

/// Says which field waits for an artifact.
#[component]
pub fn PickBanner(picking: Picking) -> impl IntoView {
    let store = store();
    let words = match untrack(|| store.editing(&picking.shown)) {
        Some(e) => {
            let name = untrack(|| e.name());
            e.draft.with_untracked(|d| match picking.field {
                Field::Relationship(i) => {
                    let kind = d.relationships.get(i).map(|l| l.kind.clone()).unwrap_or_default();
                    format!("Choose what {name} {}", store.now().kind_label(&kind, false))
                }
                _ => format!("Choose the artifact that {name} expects"),
            })
        }
        None => "Choose an artifact".to_string(),
    };
    view! {
        <div class="banner">
            <Icon name="target" />
            <span>
                <b>{words}</b>
                ": click it on the graph, or in any list."
            </span>
            <button class="link" on:click=move |_| store.stop_picking()>
                "Cancel"
            </button>
        </div>
    }
}

#[component]
pub fn TipBox(tip: Tip, window: Size) -> impl IntoView {
    let ix = store().now();
    let left = tip.x > window.w * 0.6;
    let above = tip.y > window.h * 0.62;
    let style = format!(
        "{};{}",
        if left { format!("right:{:.0}px", window.w - tip.x + 14.0) } else { format!("left:{:.0}px", tip.x + 14.0) },
        if above { format!("bottom:{:.0}px", window.h - tip.y + 14.0) } else { format!("top:{:.0}px", tip.y + 16.0) },
    );
    let by_kind = |links: &[(usize, usize)]| {
        let mut kinds: BTreeMap<usize, (String, usize)> = BTreeMap::new();
        for &(s, l) in links {
            let kind = &ix.artifact(s).links[l].kind;
            kinds.entry(ix.kind_at(kind)).or_insert_with(|| (kind.clone(), 0)).1 += 1;
        }
        kinds
            .into_values()
            .map(|(k, n)| {
                view! {
                    <li>
                        <KindLine kind=k.clone() />
                        <span class="grow">{k}</span>
                        <span class="n">{n}</span>
                    </li>
                }
            })
            .collect_view()
    };
    let body = match &tip.about {
        About::Handle => view! { <p>"Drag from here to another artifact to relate the two."</p> }.into_any(),
        About::Artifact(i) => {
            let a = ix.artifact(*i);
            let statement: String = a.text.split("\n\n").next().unwrap_or_default().chars().take(220).collect();
            let dots = if statement.chars().count() == 220 { "…" } else { "" };
            // What the one sign of the coverage on the card stands for.
            let met = a.obligations.iter().filter(|o| o.met).count();
            let covered = (!a.obligations.is_empty())
                .then(|| format!("{met} of {} met", count(a.obligations.len(), "obligation", "obligations")));
            view! {
                <p class="id">
                    <Swatch at=ix.type_at(&a.prefix) />
                    {a.id.clone()}
                    <span class="quiet">{a.status.clone()}</span>
                </p>
                <p>
                    <b>{a.title.clone()}</b>
                </p>
                <p class="text">{statement}{dots}</p>
                {covered.map(|c| view! { <p class="quiet">{c}</p> })}
                <p class="marks">
                    {ix.marks(*i).into_iter().map(|m| view! { <MarkIcon mark=m word=true /> }).collect_view()}
                </p>
            }
            .into_any()
        }
        About::Domain(d) => {
            let domain = &ix.domains[*d];
            let mut types: Vec<usize> = vec![0; ix.spec.types.len()];
            domain.artifacts.iter().filter_map(|&i| ix.type_at(&ix.artifact(i).prefix)).for_each(|t| types[t] += 1);
            view! {
                <p>
                    <b>{domain.name.clone()}</b>
                    " "
                    {domain.title.clone()}
                </p>
                <ul>
                    {types
                        .into_iter()
                        .enumerate()
                        .filter(|(_, n)| *n > 0)
                        .map(|(t, n)| {
                            view! {
                                <li>
                                    <Swatch at=Some(t) />
                                    <span class="grow">{ix.spec.types[t].name.clone()}</span>
                                    <span class="n">{n}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            }
            .into_any()
        }
        About::Links(links) => match links.as_slice() {
            [(s, l)] => {
                let a = ix.artifact(*s);
                let link = &a.links[*l];
                view! {
                    <p>{artifact_chip(&ix, &a.key)}</p>
                    <p class="kind">
                        <KindLine kind=link.kind.clone() />
                        {ix.kind_label(&link.kind, false).to_string()}
                    </p>
                    <p>{artifact_chip(&ix, &link.to)}</p>
                    {ix
                        .breach(*s, *l)
                        .map(|p| {
                            view! {
                                <p class="breach">
                                    <MarkIcon mark=Mark::Breach />
                                    <span>{message_in_list(&ix, &p.message)}</span>
                                </p>
                            }
                        })}
                }
                .into_any()
            }
            links => {
                let (s, l) = links[0];
                let a = ix.artifact(s);
                let other = ix.get(&a.links[l].to).map(|t| t.domain.clone()).unwrap_or_default();
                let mut ends = [a.domain.clone(), other];
                ends.sort();
                view! {
                    <p>
                        <b>{ends.join(" and ")}</b>
                    </p>
                    <ul>{by_kind(links)}</ul>
                }
                .into_any()
            }
        },
    };
    view! {
        <div class="tip" style=style>
            {body}
        </div>
    }
}

/// What can be done with an artifact, where the user asked for it.
#[component]
pub fn CardMenu(menu: Menu) -> impl IntoView {
    let store = store();
    let node = NodeRef::<html::Div>::new();
    let ix = store.now();
    let Some(a) = ix.get(&menu.key).cloned() else { return ().into_any() };
    let close = move || store.menu.set(None);
    // The first choice takes the keys.
    Effect::new(move || {
        if let Some(first) = node.get().and_then(|n| n.query_selector("button").ok().flatten()) {
            let _ = first.unchecked_into::<web_sys::HtmlElement>().focus();
        }
    });
    let step = move |e: ev::KeyboardEvent| {
        let next = match e.key().as_str() {
            "ArrowDown" => true,
            "ArrowUp" => false,
            "Escape" | "Tab" => {
                e.prevent_default();
                e.stop_propagation();
                return close();
            }
            _ => return,
        };
        e.prevent_default();
        let Some(all) = node.get_untracked().and_then(|n| n.query_selector_all("button").ok()) else { return };
        let here = document().active_element();
        let buttons: Vec<web_sys::HtmlElement> =
            (0..all.length()).filter_map(|i| all.get(i)).map(|n| n.unchecked_into()).collect();
        let at =
            buttons.iter().position(|b| here.as_ref().is_some_and(|h| h.is_same_node(Some(b)))).unwrap_or_default();
        let to = (at + if next { 1 } else { buttons.len() - 1 }) % buttons.len();
        let _ = buttons[to].focus();
    };
    let item = move |icon: &'static str, words: String, key: &'static str, act: Box<dyn Fn()>| {
        let act = StoredValue::new_local(act);
        view! {
            <button
                class="choice"
                role="menuitem"
                on:click=move |_| {
                    close();
                    act.with_value(|a| a());
                }
            >
                <Icon name=icon />
                <span class="grow">{words}</span>
                {(!key.is_empty()).then(|| view! { <kbd>{key}</kbd> })}
            </button>
        }
    };
    let writes = ix.writes();
    let key = || a.key.clone();
    let (edit, focus, around, relate, place, copied) = (key(), key(), key(), key(), key(), a.id.clone());
    let expanded = store.expanded.with_untracked(|e| e.contains(&a.key));
    let more = store.view.with_untracked(|v| match v {
        Shape::Artifacts(v) => {
            v.nodes.iter().find(|n| ix.artifact(n.artifact).key == a.key).map(|n| n.more).unwrap_or_default()
        }
        Shape::Domains(_) => 0,
    });
    let neighbours = (more > 0 || expanded).then(|| {
        let words = if expanded {
            "Hide its other neighbours".to_string()
        } else {
            format!("Show {}", count(more, "more neighbour", "more neighbours"))
        };
        item("both", words, "", Box::new(move || store.expand(&around)))
    });
    let adding = starts::usual_sources(&ix, &a.prefix)
        .into_iter()
        .map(|(prefix, kind)| {
            let at = ix.type_at(&prefix);
            let words = format!("{prefix} that {} it", ix.kind_label(&kind, false));
            let to = a.clone();
            view! {
                <button
                    class="choice"
                    role="menuitem"
                    on:click=move |_| {
                        close();
                        store.start(starts::pointing(&store.now(), &prefix, &kind, &to));
                    }
                >
                    <Swatch at />
                    <span class="grow">{words}</span>
                </button>
            }
        })
        .collect_view();
    let (wide, high) = {
        let size = |v: Result<JsValue, JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(1000.0);
        (size(window().inner_width()), size(window().inner_height()))
    };
    let style = format!(
        "{};{}",
        if menu.x > wide - 270.0 { format!("right:{:.0}px", wide - menu.x) } else { format!("left:{:.0}px", menu.x) },
        if menu.y > high * 0.55 { format!("bottom:{:.0}px", high - menu.y) } else { format!("top:{:.0}px", menu.y) },
    );
    view! {
        <div node_ref=node class="sheet card-menu" role="menu" aria-label=a.id.clone() style=style on:keydown=step>
            <h4>{a.id.clone()}</h4>
            {writes.then(|| item("edit", "Edit".into(), "E", Box::new(move || store.edit(&edit))))}
            {item("target", "Centre the graph on it".into(), "F", Box::new(move || store.focus(&focus)))}
            {neighbours}
            {writes.then(|| item("link", "Relate it to…".into(), "", Box::new(move || store.relate_to(&relate))))}
            {writes
                .then(|| item(
                    "move",
                    "Move it in the document…".into(),
                    "M",
                    Box::new(move || store.ask_place(&place)),
                ))}
            {item("copy", "Copy its identifier".into(), "", Box::new(move || store.copy(&copied)))}
            {writes
                .then(|| {
                    view! {
                        <h4>"Add an artifact"</h4>
                        {adding}
                    }
                })}
        </div>
    }
    .into_any()
}

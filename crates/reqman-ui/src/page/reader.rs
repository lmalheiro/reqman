//! The pane on the right, to read: an artifact with its relationships, its
//! obligations and its problems, or a section's own text.

// IMP-UI.READER-01: satisfy FRE-VIEW.DETAIL-01

use super::drawing::Figures;
use super::icons::{Icon, MarkIcon, Swatch};
use super::net;
use super::store::{Dialog, Store, store};
use super::{artifact_name, count, phrase};
use crate::index::Index;
use crate::marks::Mark;
use crate::route::{Scope, Shown};
use crate::starts;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use reqman_api::{Artifact, Change, Document, Problem, SectionText, Severity};
use std::collections::BTreeMap;
use std::sync::Arc;
use wasm_bindgen::JsCast;

/// The link under an event in a text that the server rendered.
fn link_at(target: Option<web_sys::EventTarget>) -> Option<(web_sys::Element, String)> {
    let a = target?.dyn_into::<web_sys::Element>().ok()?.closest("a").ok().flatten()?;
    let href = a.get_attribute("href")?;
    Some((a, href))
}

/// Text that the server rendered. Its links lead to other artifacts and
/// sections, which the graph follows, and a picture stands for each of its
/// drawings.
#[component]
pub fn Prose(
    #[prop(into)] html: Signal<String>,
    #[prop(default = "prose")] class: &'static str,
    /// The artifact whose text it is.
    #[prop(optional_no_strip)]
    key: Option<String>,
    /// What a click on a drawing does, given which it is and the line of it.
    #[prop(optional)]
    choose: Option<Callback<(usize, u32)>>,
) -> impl IntoView {
    let store = store();
    let text = NodeRef::<html::Div>::new();
    let figures = StoredValue::new_local(Figures::new(key, choose));
    Effect::new(move |before: Option<String>| {
        let now = html.get();
        let Some(div) = text.get() else { return before.unwrap_or_default() };
        if before.as_ref() != Some(&now)
            && let Ok(fresh) = document().create_element("div")
        {
            fresh.set_inner_html(&now);
            figures.update_value(|f| f.place(&fresh));
            div.set_text_content(None);
            while let Some(child) = fresh.first_child() {
                let _ = div.append_child(&child);
            }
        }
        now
    });
    let click = move |e: ev::MouseEvent| {
        let Some((_, href)) = link_at(e.target()) else { return };
        e.prevent_default();
        match href.strip_prefix('#') {
            Some(to) => match to.strip_prefix("section-") {
                Some(name) => store.set_shown(Shown::Section(name.to_string())),
                None => store.show(to),
            },
            None => {
                let _ = window().open_with_url_and_target_and_features(&href, "_blank", "noopener");
            }
        }
    };
    let over = move |e: ev::MouseEvent| {
        let key = link_at(e.target()).and_then(|(_, href)| href.strip_prefix('#').map(str::to_string));
        if store.hover.with_untracked(|h| *h != key) {
            store.hover.set(key);
        }
    };
    view! {
        <div
            node_ref=text
            class=class
            on:click=click
            on:mouseover=over
            on:mouseleave=move |_| store.hover.set(None)
        ></div>
    }
}

/// The address that opens a source file in the user's editor.
pub fn source_link(ix: &Index, file: &str, line: u32) -> String {
    format!("vscode://file{}/{file}:{line}", ix.spec.root)
}

#[component]
pub fn Reader(key: String) -> impl IntoView {
    let store = store();
    let key = StoredValue::new(key);
    let document = RwSignal::new(None::<Document>);
    // The text, again each time the files say something else.
    Effect::new(move || {
        let revision = store.index.with(|ix| ix.spec.revision);
        let k = key.get_value();
        spawn_local(async move {
            let got = net::get::<Document>(&format!("artifact/{k}")).await;
            let late = store.index.with_untracked(|ix| ix.spec.revision) != revision;
            if let (Ok(d), false) = (got, late) {
                document.try_set(Some(d));
            }
        });
    });
    let found = Memo::new(move |_| store.index.with(|ix| key.with_value(|k| ix.find(k))));
    let html = Signal::derive(move || document.with(|d| d.as_ref().map(|d| d.html.clone()).unwrap_or_default()));
    view! {
        {move || {
            let ix = store.index.get();
            let Some(i) = found.get() else {
                return view! {
                    <header class="head">
                        <div class="line">
                            <span class="spacer"></span>
                            <Close />
                        </div>
                        <h2>{key.get_value()}</h2>
                    </header>
                    <p class="note pad">"The specification does not hold this artifact."</p>
                }
                    .into_any();
            };
            let a = ix.artifact(i);
            view! {
                <Head i />
                <div class="scroll pad">
                    {notes(&ix, a)} <Prose html key=Some(a.key.clone()) /> {relationships(store, &ix, i)}
                    {coverage(store, &ix, a)} {problems(a)}
                    {move || document.get().map(|d| extras(&store.index.get(), &d))} <p class="source">
                        <a href=source_link(&ix, &a.file, a.line) title="Open in Visual Studio Code">
                            <Icon name="file" />
                            {format!("{}:{}", a.file, a.line)}
                        </a>
                    </p>
                </div>
            }
                .into_any()
        }}
    }
}

#[component]
fn Close() -> impl IntoView {
    let store = store();
    view! {
        <button class="tool" title="Close (Esc)" on:click=move |_| store.set_shown(Shown::Nothing)>
            <Icon name="close" />
        </button>
    }
}

/// The artifact's name, and what can be done with it.
#[component]
fn Head(i: usize) -> impl IntoView {
    let store = store();
    let ix = store.now();
    let a = ix.artifact(i);
    let key = StoredValue::new(a.key.clone());
    let id = a.id.clone();
    let beside = |after: bool| ix.beside(&a.key, after).map(str::to_string);
    let step = |to: Option<String>, icon: &'static str, title: &'static str| {
        let off = to.is_none();
        view! {
            <button
                class="tool"
                title=title
                disabled=off
                on:click=move |_| {
                    if let Some(k) = &to {
                        store.show(k)
                    }
                }
            >
                <Icon name=icon />
            </button>
        }
    };
    let name = ix.type_info(&a.prefix).map(|t| t.name.clone()).unwrap_or_else(|| a.prefix.clone());
    let add = starts::usual_sources(&ix, &a.prefix)
        .into_iter()
        .map(|(prefix, kind)| {
            let at = ix.type_at(&prefix);
            let words = format!("{prefix} that {} it", ix.kind_label(&kind, false));
            view! {
                <button
                    class="choice"
                    on:click=move |_| {
                        let ix = store.now();
                        if let Some(a) = key.with_value(|k| ix.get(k).cloned()) {
                            store.start(starts::pointing(&ix, &prefix, &kind, &a));
                        }
                    }
                >
                    <Swatch at />
                    {words}
                </button>
            }
        })
        .collect_view();
    let around = move || matches!(store.scope.get(), Scope::Around(a) if key.with_value(|k| a.key == *k));
    view! {
        <header class="head">
            <div class="line">
                <Swatch at=ix.type_at(&a.prefix) />
                <span class="quiet">{name}</span>
                <span class="spacer"></span>
                {step(beside(false), "up", "The one before in the document ([)")}
                {step(beside(true), "down", "The next one in the document (])")}
                <Close />
            </div>
            <h2>{phrase(&a.title)}</h2>
            <div class="line">
                <button class="id" title="Copy the identifier" on:click=move |_| store.copy(&id)>
                    {a.id.clone()}
                </button>
                <span class="status">{a.status.clone()}</span>
                {ix.marks(i).into_iter().map(|m| view! { <MarkIcon mark=m word=true /> }).collect_view()}
            </div>
            <div class="line actions">
                <button class="button main" title="Edit (E)" on:click=move |_| key.with_value(|k| store.edit(k))>
                    <Icon name="edit" />
                    "Edit"
                </button>
                <button
                    class="button"
                    title="Only this artifact and those around it on the graph (F)"
                    disabled=around
                    on:click=move |_| key.with_value(|k| store.focus(k))
                >
                    <Icon name="target" />
                    "Centre"
                </button>
                <details class="menu">
                    <summary class="button">
                        <Icon name="plus" />
                        "Add"
                        <Icon name="down" />
                    </summary>
                    <div class="sheet">{add}</div>
                </details>
                <span class="spacer"></span>
                <button
                    class="tool"
                    title="Delete"
                    on:click=move |_| store.dialog.set(Some(Dialog::Delete(key.get_value())))
                >
                    <Icon name="trash" />
                </button>
            </div>
        </header>
    }
}

/// What the reader should know before the text.
fn notes(ix: &Index, a: &Artifact) -> AnyView {
    let base = ix.spec.base.clone().unwrap_or_default();
    let change = match a.change {
        Change::None => None,
        Change::New => Some((Mark::New, format!("New since {base}."))),
        Change::Altered => Some((Mark::Altered, format!("Its text changed since {base}."))),
        Change::Edited => {
            Some((Mark::Edited, format!("Its status, relationships or obligations changed since {base}.")))
        }
    };
    let affected = (!a.affected_by.is_empty())
        .then(|| (Mark::Affected, format!("It may have to follow: {}.", a.affected_by.join(", "))));
    let notes = change
        .into_iter()
        .chain(affected)
        .map(|(mark, text)| {
            view! {
                <p class="flag">
                    <MarkIcon mark />
                    {text}
                </p>
            }
        })
        .collect_view();
    view! { {notes} }.into_any()
}

/// The relationships, from the artifact's side: what it points at, then what
/// points at it.
fn relationships(store: Store, ix: &Arc<Index>, i: usize) -> AnyView {
    let a = ix.artifact(i);
    let mut rows: Vec<(String, Vec<String>)> = Vec::new();
    let mut add = |label: &str, key: String| match rows.iter_mut().find(|(l, _)| l == label) {
        Some((_, keys)) => keys.push(key),
        None => rows.push((label.to_string(), vec![key])),
    };
    for k in &ix.spec.kinds {
        a.links.iter().filter(|l| l.kind == k.name).for_each(|l| add(&k.outgoing, l.to.clone()));
    }
    for k in &ix.spec.kinds {
        let from = ix.incoming(i).iter().map(|&(s, l)| (ix.artifact(s), l)).filter(|(s, l)| s.links[*l].kind == k.name);
        from.for_each(|(s, _)| add(&k.incoming, s.key.clone()));
    }
    if rows.is_empty() {
        return view! {
            <section>
                <h3>"Relationships"</h3>
                <p class="note">"None: nothing leads here."</p>
            </section>
        }
        .into_any();
    }
    let rows = rows
        .into_iter()
        .map(|(label, keys)| {
            view! {
                <div class="kind-row">
                    <span class="label">{label}</span>
                    <div>{keys.iter().map(|k| artifact_name(store, ix, k)).collect_view()}</div>
                </div>
            }
        })
        .collect_view();
    view! {
        <section>
            <h3>"Relationships"</h3>
            {rows}
        </section>
    }
    .into_any()
}

fn coverage(store: Store, ix: &Arc<Index>, a: &Artifact) -> AnyView {
    if a.obligations.is_empty() && a.terminal.is_none() {
        return ().into_any();
    }
    let rows = a
        .obligations
        .iter()
        .map(|o| {
            let label = ix.kind_label(&o.kind, true).to_string();
            let written =
                ix.spec.types.iter().any(|t| o.target == t.prefix || o.target.starts_with(&format!("{}-", t.prefix)));
            let what = if o.of_type {
                let name = ix.type_info(&o.target).map(|t| t.name.clone()).unwrap_or_default();
                format!(
                    "{label} {} {}",
                    article(&o.target),
                    if name.is_empty() { o.target.clone() } else { format!("{} ({name})", o.target) }
                )
            } else {
                format!("{label} {}", o.target)
            };
            // What is missing can be started from here. Markers are written
            // in the code.
            let missing = (!o.met && written && o.target != "IMP").then(|| {
                let (to, kind, target, of_type) = (a.key.clone(), o.kind.clone(), o.target.clone(), o.of_type);
                let exists = !of_type && target.rsplit_once('-').is_some_and(|(k, _)| ix.find(k).is_some());
                (!exists).then(|| {
                    view! {
                        <button
                            class="link"
                            on:click=move |_| {
                                let ix = store.now();
                                let Some(a) = ix.get(&to) else { return };
                                let (prefix, rest) = target.split_once('-').unwrap_or((target.as_str(), ""));
                                let mut d = starts::pointing(&ix, prefix, &kind, a);
                                if let Some((subid, _)) = rest.rsplit_once('-') {
                                    d.subid = subid.to_string();
                                    d.place = starts::usual_place(&ix, prefix, starts::domain(subid));
                                }
                                store.start(d);
                            }
                        >
                            "Write it"
                        </button>
                    }
                })
            });
            view! {
                <li class:met=o
                    .met>
                    {if o.met {
                        view! { <Icon name="check" /> }.into_any()
                    } else {
                        view! { <MarkIcon mark=Mark::Unmet /> }.into_any()
                    }}
                    <div class="grow">{what} {o.note.clone().map(|n| view! { <span class="passage">{n}</span> })}</div>
                    {missing}
                </li>
            }
        })
        .collect_view();
    view! {
        <section>
            <h3>"Coverage"</h3>
            <ul class="coverage">{rows}</ul>
            {a
                .terminal
                .clone()
                .map(|reason| {
                    view! {
                        <p class="note">
                            "Needs nothing further"
                            {if reason.is_empty() { ".".to_string() } else { format!(": {reason}") }}
                        </p>
                    }
                })}
        </section>
    }
    .into_any()
}

/// The article before a prefix. One that can be read as a word is, such as
/// REQ, and the others are read letter by letter: an HLR, an SDS, a UC.
fn article(prefix: &str) -> &'static str {
    let mut letters = prefix.chars();
    let (first, second) = (letters.next().unwrap_or_default(), letters.next().unwrap_or_default());
    let an = match first {
        'A' | 'E' | 'I' | 'O' => true,
        'F' | 'H' | 'L' | 'M' | 'N' | 'R' | 'S' | 'X' => !"AEIOUY".contains(second),
        _ => false,
    };
    if an { "an" } else { "a" }
}

/// Problems, apart from the obligations that the coverage shows.
fn problems(a: &Artifact) -> AnyView {
    let found: Vec<&Problem> = a.problems.iter().filter(|p| p.severity != Severity::Open).collect();
    if found.is_empty() {
        return ().into_any();
    }
    let rows = found
        .into_iter()
        .map(|p| {
            view! {
                <li>
                    <MarkIcon mark=Mark::Breach />
                    <div class="grow">{phrase(&p.message)}<span class="passage">{phrase(&p.summary)}</span></div>
                </li>
            }
        })
        .collect_view();
    view! {
        <section>
            <h3>"Problems"</h3>
            <ul class="coverage">{rows}</ul>
        </section>
    }
    .into_any()
}

/// What changed since the main line, and the code that cites the artifact.
fn extras(ix: &Arc<Index>, d: &Document) -> AnyView {
    let difference = d.difference.clone().map(|x| {
        view! {
            <section>
                <h3>"Against " {x.from}</h3>
                <div class="difference" inner_html=x.html></div>
            </section>
        }
    });
    let mut files: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for c in &d.citations {
        files.entry(c.file.clone()).or_default().push(c.clone());
    }
    let total = d.citations.len();
    let code = (total > 0).then(|| {
        let rows = files
            .into_iter()
            .map(|(file, cited)| {
                let lines = cited
                    .into_iter()
                    .map(|c| {
                        let link = source_link(ix, &c.file, c.line);
                        view! {
                            <li>
                                <a href=link title="Open in Visual Studio Code">
                                    {format!("line {}", c.line)}
                                </a>
                                <div class="grow">
                                    {c
                                        .marker
                                        .map(|m| {
                                            view! {
                                                <b>{m}</b>
                                                " "
                                            }
                                        })} {c.cited} {c.note.map(|n| view! { <span class="passage">{n}</span> })}
                                </div>
                            </li>
                        }
                    })
                    .collect_view();
                view! {
                    <p class="file">{file}</p>
                    <ul class="coverage">{lines}</ul>
                }
            })
            .collect_view();
        view! {
            <section>
                <h3>"In the repository"</h3>
                <p class="note">{count(total, "place cites it", "places cite it")}</p>
                {rows}
            </section>
        }
    });
    view! {
        {difference}
        {code}
    }
    .into_any()
}

/// A section's own text, with the artifacts that it places.
#[component]
pub fn SectionReader(name: String) -> impl IntoView {
    let store = store();
    let name = StoredValue::new(name);
    let text = RwSignal::new(None::<SectionText>);
    Effect::new(move || {
        store.index.with(|ix| ix.spec.revision);
        let n = name.get_value();
        spawn_local(async move {
            if let Ok(t) = net::get::<SectionText>(&format!("section/{n}")).await {
                text.try_set(Some(t));
            }
        });
    });
    let title = move || store.index.with(|ix| name.with_value(|n| ix.section(n).map(|s| phrase(&s.title))));
    let html = Signal::derive(move || text.with(|t| t.as_ref().map(|t| t.html.clone()).unwrap_or_default()));
    view! {
        <header class="head">
            <div class="line">
                <span class="quiet">"Section"</span>
                <span class="spacer"></span>
                <Close />
            </div>
            <h2>{title}</h2>
        </header>
        <div class="scroll pad">
            <Prose html class="prose section-text" />
            {move || {
                text.get()
                    .map(|t| {
                        let link = store.index.with(|ix| source_link(ix, &t.file, t.line));
                        view! {
                            <p class="note">
                                "This editor changes artifacts. A section's own text is edited in its file."
                            </p>
                            <p class="source">
                                <a href=link title="Open in Visual Studio Code">
                                    <Icon name="file" />
                                    {format!("{}:{}", t.file, t.line)}
                                </a>
                            </p>
                        }
                    })
            }}
        </div>
    }
}

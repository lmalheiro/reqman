//! The pane on the right, to read: an artifact with its relationships, its
//! obligations and its problems, or a section's own text.

// IMP-UI.READER-01: satisfy FRE-VIEW.DETAIL-01
// IMP-UI.EXTERNALS-01: satisfy FDS-INTEROP.EXTERNALS-01 partial: step 4, the rows of the file of external links in the reader

use super::drawing::Figures;
use super::icons::{Icon, MarkIcon, Swatch};
use super::net;
use super::pins::PinButton;
use super::store::{Cited, Dialog, Goal, Part, Store, Viewing, narrow, store};
use super::{artifact_name, count, message, phrase, source_place};
use crate::index::Index;
use crate::marks::Mark;
use crate::places::Place;
use crate::route::{Scope, Shown};
use crate::starts;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use reqman_api::{Artifact, Base, Change, Document, Problem, SectionText, Severity};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use wasm_bindgen::JsCast;

/// The link under an event in a text that the server rendered.
pub fn link_at(target: Option<web_sys::EventTarget>) -> Option<(web_sys::Element, String)> {
    let a = target?.dyn_into::<web_sys::Element>().ok()?.closest("a").ok().flatten()?;
    let href = a.get_attribute("href")?;
    Some((a, href))
}

/// The caption of a text that has this label.
fn captioned(text: &web_sys::Element, label: &str) -> Option<web_sys::Element> {
    text.query_selector(&format!(".caption[data-labels~=\"{label}\"]")).ok().flatten()
}

/// How long what the user came for is lit up.
const LIT: Duration = Duration::from_millis(1800);

/// A figure or a table, with the caption below it.
fn with_caption(caption: web_sys::Element) -> Vec<web_sys::Element> {
    caption.previous_element_sibling().into_iter().chain([caption]).collect()
}

/// Brings what the user came for into view, and lights it up for a moment.
pub fn light_up(lit: Vec<web_sys::Element>) {
    let (Some(first), Some(last)) = (lit.first(), lit.last()) else { return };
    let around = first.closest(".scroll, .preview").ok().flatten().map(|e| e.get_bounding_client_rect());
    let (top, foot) = (first.get_bounding_client_rect().top(), last.get_bounding_client_rect().bottom());
    if around.is_some_and(|a| top < a.top() || a.bottom() < foot) {
        let to = web_sys::ScrollIntoViewOptions::new();
        to.set_block(web_sys::ScrollLogicalPosition::Start);
        first.scroll_into_view_with_scroll_into_view_options(&to);
    }
    let turn = |lit: &[web_sys::Element], on: bool| {
        for e in lit {
            let _ = e.class_list().toggle_with_force("lit", on);
        }
    };
    // One that is lit already starts again.
    turn(&lit, false);
    let next = lit.clone();
    request_animation_frame(move || turn(&next, true));
    set_timeout(move || turn(&lit, false), LIT);
}

/// Text that the server rendered. Its links lead to other artifacts and
/// sections, which the graph follows, and to figures and tables. A picture
/// stands for each of its drawings.
#[component]
pub fn Prose(
    #[prop(into)] html: Signal<String>,
    #[prop(default = "prose")] class: &'static str,
    /// The artifact or the section whose text it is.
    home: Shown,
    /// What a click on a drawing does, given which it is and the line of it.
    #[prop(optional)]
    choose: Option<Callback<(usize, u32)>>,
    /// What the control of a passage does, given which it is. The style shows
    /// the controls where the user may edit.
    #[prop(optional)]
    edit: Option<Callback<usize>>,
) -> impl IntoView {
    let store = store();
    let text = NodeRef::<html::Div>::new();
    let figures = StoredValue::new_local(Figures::new(home.artifact().map(str::to_string), choose));
    let home = StoredValue::new(home);
    // The drawing of another text that this one refers to, while it shows.
    let name = StoredValue::new(format!("text {}/", store.number()));
    let mine = move || {
        let named = |v: &Viewing| name.with_value(|n| v.name.starts_with(n));
        store.viewing.with_untracked(|v| v.as_ref().filter(|v| named(v)).and_then(|v| v.cited.clone()))
    };
    on_cleanup(move || {
        // Unless the form that opens goes on with it.
        if store.aim.with_untracked(Option::is_none) && mine().is_some() {
            store.viewing.set(None);
        }
    });
    let cite = move |a: &web_sys::Element, cited: Cited| {
        let Some(source) = a.get_attribute("data-source") else { return false };
        store.viewing.set(Some(Viewing {
            name: name.with_value(|n| format!("{n}{}", cited.label)),
            source,
            key: cited.home.artifact().map(str::to_string),
            at: a.get_attribute("data-at").and_then(|n| n.parse().ok()).unwrap_or_default(),
            cited: Some(cited),
            ..Default::default()
        }));
        true
    };
    Effect::new(move |before: Option<String>| {
        let now = html.get();
        let landing = store.landing.get();
        let Some(div) = text.get() else { return before.unwrap_or_default() };
        if before.as_ref() != Some(&now)
            && let Ok(fresh) = document().create_element("div")
        {
            fresh.set_inner_html(&now);
            if edit.is_some() {
                add_controls(&fresh);
            }
            figures.update_value(|f| f.place(&fresh));
            div.set_text_content(None);
            while let Some(child) = fresh.first_child() {
                let _ = div.append_child(&child);
            }
            if let Some(cited) = mine() {
                let there = div.query_selector(&format!("a[data-label=\"{}\"]", cited.label)).ok().flatten();
                if !there.and_then(|a| Some(cite(&a, cited_by(&a)?))).unwrap_or_default() {
                    store.viewing.set(None);
                }
            }
        }
        if let Some((to, Goal::Float(label))) = landing
            && home.with_value(|h| *h == to)
            && let Some(caption) = captioned(&div, &label)
        {
            store.landing.set(None);
            light_up(with_caption(caption));
        }
        now
    });
    // The reference that was clicked last.
    let last = StoredValue::new(String::new());
    let click = move |e: ev::MouseEvent| {
        if let Some((edit, n)) = edit.zip(control_at(e.target())) {
            return edit.run(n);
        }
        let Some((a, href)) = link_at(e.target()) else { return };
        e.prevent_default();
        if let Some(label) = a.get_attribute("data-label") {
            let again = last.with_value(|l| *l == label);
            last.set_value(label.clone());
            if let Some(cited) = cited_by(&a) {
                let open = mine().is_some_and(|c| c.label == cited.label);
                if open && !narrow() {
                    store.viewing.set(None);
                } else if cite(&a, cited.clone()) {
                    store.leave_help();
                    store.bring(Part::Graph);
                } else {
                    store.land(&cited);
                }
                return;
            }
            let at = a.get_attribute("data-at").and_then(|n| n.parse().ok());
            if !at.is_some_and(|n| figures.with_value(|f| f.press(store, n, again)))
                && let Some(caption) = text.get_untracked().and_then(|t| captioned(&t, &label))
            {
                light_up(with_caption(caption));
            }
            return;
        }
        match shown_at(&href) {
            Some(Shown::Artifact(key)) => store.show(&key),
            Some(to) => store.set_shown(to),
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

/// Puts a control that edits it before each passage of a section's text, or
/// says why it has none.
fn add_controls(text: &web_sys::Element) {
    let Ok(passages) = text.query_selector_all("[data-passage]") else { return };
    for i in 0..passages.length() {
        let Some(passage) = passages.get(i).and_then(|p| p.dyn_into::<web_sys::Element>().ok()) else { continue };
        let held = passage.has_attribute("data-held");
        let Ok(control) = document().create_element(if held { "p" } else { "button" }) else { continue };
        if held {
            control.set_class_name("note held");
            control.set_text_content(Some(
                "Something else stands in this text, such as an artifact in a list: edit it in its file.",
            ));
        } else {
            control.set_class_name("button small edit");
            let _ = control.set_attribute("type", "button");
            let _ = control.set_attribute("title", "Edit this text");
            control.set_text_content(Some("Edit"));
        }
        let _ = passage.insert_before(&control, passage.first_child().as_ref());
    }
}

/// The passage whose control is under an event.
fn control_at(target: Option<web_sys::EventTarget>) -> Option<usize> {
    let control = target?.dyn_into::<web_sys::Element>().ok()?.closest("button.edit").ok().flatten()?;
    control.closest("[data-passage]").ok().flatten()?.get_attribute("data-passage")?.parse().ok()
}

/// Where a link of a text leads within the specification.
fn shown_at(href: &str) -> Option<Shown> {
    let to = href.strip_prefix('#')?;
    Some(match to.strip_prefix("section-") {
        Some(name) => Shown::Section(name.to_string()),
        None => Shown::Artifact(to.to_string()),
    })
}

/// The figure or the table that a link names, if that stands in another text.
fn cited_by(a: &web_sys::Element) -> Option<Cited> {
    Some(Cited {
        label: a.get_attribute("data-label")?,
        caption: a.get_attribute("data-caption")?,
        home: shown_at(&a.get_attribute("href")?)?,
    })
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
    let holds = Memo::new(move |_| found.with(Option::is_some));
    let html = Signal::derive(move || document.with(|d| d.as_ref().map(|d| d.html.clone()).unwrap_or_default()));
    let below = NodeRef::<html::Div>::new();
    // The way to a problem, once the text that comes before it is there.
    Effect::new(move || {
        let Some((to, Goal::Problem(at))) = store.landing.get() else { return };
        if key.with_value(|k| to.artifact() != Some(k)) || document.with(Option::is_none) {
            return;
        }
        store.landing.set(None);
        request_animation_frame(move || {
            let row = below.get_untracked().and_then(|b| b.query_selector(&format!("[data-problem=\"{at}\"]")).ok()?);
            light_up(row.into_iter().collect());
        });
    });
    // What is around the text comes anew with the index. The text keeps its
    // place.
    let around = move |part: fn(Store, &Arc<Index>, usize) -> AnyView| {
        move || {
            let ix = store.index.get();
            found.get().map(|i| part(store, &ix, i))
        }
    };
    view! {
        <Show
            when=move || holds.get()
            fallback=move || {
                view! {
                    <header class="head">
                        <div class="line">
                            <span class="spacer"></span>
                            <Close />
                        </div>
                        <h2>{key.get_value()}</h2>
                    </header>
                    <p class="note pad">"The specification does not hold this artifact."</p>
                }
            }
        >
            {around(|_, _, i| view! { <Head i /> }.into_any())}
            <div node_ref=below class="scroll pad">
                {around(|store, ix, i| notes(store, ix, ix.artifact(i)))}
                <Prose html home=Shown::Artifact(key.get_value()) />
                {around(relationships)}
                {around(|store, ix, i| coverage(store, ix, ix.artifact(i)))}
                {around(|store, ix, i| problems(store, ix, ix.artifact(i)))}
                {move || document.get().map(|d| extras(&store.index.get(), &d))}
                <p class="source">
                    {around(|_, ix, i| {
                        let a = ix.artifact(i);
                        file_line(ix, &a.file, a.line)
                    })}
                </p>
            </div>
        </Show>
    }
}

/// A line of a source file, by its name.
fn file_line(ix: &Index, file: &str, line: u32) -> AnyView {
    let words = view! {
        <Icon name="file" />
        {format!("{file}:{line}")}
    };
    source_place(ix, file, line, None, words.into_any())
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
    let writes = ix.writes();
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
    // The mark of a breach leads to the first one.
    let breach = a.problems.iter().position(|p| p.severity != Severity::Open);
    let mark = move |m: Mark| match breach.filter(|_| m == Mark::Breach) {
        Some(at) => view! {
            <button
                class="link"
                title="Read what it breaches"
                on:click=move |_| key.with_value(|k| store.show_problem(k, at))
            >
                <MarkIcon mark=m word=true />
            </button>
        }
        .into_any(),
        None => view! { <MarkIcon mark=m word=true /> }.into_any(),
    };
    view! {
        <header class="head">
            <div class="line">
                <Swatch at=ix.type_at(&a.prefix) />
                <span class="quiet">{name}</span>
                <span class="spacer"></span>
                <PinButton place=Place::Artifact(a.key.clone()) />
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
                {ix.marks(i).into_iter().map(mark).collect_view()}
            </div>
            <div class="line actions">
                {writes
                    .then(|| {
                        view! {
                            <button
                                class="button main"
                                title="Edit (E)"
                                on:click=move |_| key.with_value(|k| store.edit(k))
                            >
                                <Icon name="edit" />
                                "Edit"
                            </button>
                        }
                    })}
                <button
                    class="button"
                    title="Only this artifact and those around it on the graph (F)"
                    disabled=around
                    on:click=move |_| key.with_value(|k| store.focus(k))
                >
                    <Icon name="target" />
                    "Centre"
                </button>
                {writes
                    .then(|| {
                        view! {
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
                                title="Move it to another place in the document (M)"
                                on:click=move |_| key.with_value(|k| store.ask_place(k))
                            >
                                <Icon name="move" />
                            </button>
                            <button
                                class="tool"
                                title="Delete"
                                on:click=move |_| store.dialog.set(Some(Dialog::Delete(key.get_value())))
                            >
                                <Icon name="trash" />
                            </button>
                        }
                    })}
            </div>
        </header>
    }
}

/// What the reader should know before the text.
fn notes(store: Store, ix: &Arc<Index>, a: &Artifact) -> AnyView {
    let base = ix.spec.base.as_ref().map(Base::label).unwrap_or_default();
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
                    <span>{message(store, ix, &text)}</span>
                </p>
            }
        })
        .collect_view();
    view! { {notes} }.into_any()
}

/// A relationship as the artifact at one end of it shows it.
struct End {
    /// The key of the artifact at the other end.
    other: String,
    /// The artifact that holds the relationship, and which of its own it is.
    source: usize,
    link: usize,
}

/// The relationships, from the artifact's side: what it points at, then what
/// points at it. One that breaks a rule carries the mark of that.
fn relationships(store: Store, ix: &Arc<Index>, i: usize) -> AnyView {
    let a = ix.artifact(i);
    let mut rows: Vec<(String, Vec<End>)> = Vec::new();
    let mut add = |label: &str, end: End| match rows.iter_mut().find(|(l, _)| l == label) {
        Some((_, ends)) => ends.push(end),
        None => rows.push((label.to_string(), vec![end])),
    };
    for k in &ix.spec.kinds {
        let links = a.links.iter().enumerate().filter(|(_, l)| l.kind == k.name);
        links.for_each(|(link, l)| add(&k.outgoing, End { other: l.to.clone(), source: i, link }));
    }
    for k in &ix.spec.kinds {
        let from = ix.incoming(i).iter().map(|&(source, link)| (ix.artifact(source), source, link));
        let from = from.filter(|(s, _, link)| s.links[*link].kind == k.name);
        from.for_each(|(s, source, link)| add(&k.incoming, End { other: s.key.clone(), source, link }));
    }
    // The mark leads to the words about it, where the source has them.
    let mark = |&End { source, link, .. }: &End| {
        let p = ix.breach(source, link)?;
        let from = ix.artifact(source);
        let at = from.problems.iter().position(|q| std::ptr::eq(p, q))?;
        let key = from.key.clone();
        Some(view! {
            <button class="plain" title=p.message.replace('`', "") on:click=move |_| store.show_problem(&key, at)>
                <MarkIcon mark=Mark::Breach />
            </button>
        })
    };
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
        .map(|(label, ends)| {
            let others =
                ends.iter().map(|e| view! { <div class="other">{artifact_name(store, ix, &e.other)} {mark(e)}</div> });
            view! {
                <div class="kind-row">
                    <span class="label">{label}</span>
                    <div>{others.collect_view()}</div>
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
            let missing = (!o.met && written && o.target != "IMP" && ix.writes()).then(|| {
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

/// Where a copy differs from its master.
pub fn difference(p: &Problem) -> impl IntoView + use<> {
    let html = p.difference.clone();
    (!html.is_empty()).then(|| view! { <div class="difference" inner_html=html></div> })
}

/// Problems, apart from the obligations that the coverage shows.
fn problems(store: Store, ix: &Arc<Index>, a: &Artifact) -> AnyView {
    let found: Vec<(usize, &Problem)> =
        a.problems.iter().enumerate().filter(|(_, p)| p.severity != Severity::Open).collect();
    if found.is_empty() {
        return ().into_any();
    }
    let rows = found
        .into_iter()
        .map(|(at, p)| {
            let (key, here) = (a.key.clone(), p.clone());
            view! {
                <li data-problem=at>
                    <MarkIcon mark=Mark::Breach />
                    <div class="grow">
                        {message(store, ix, &p.message)} <span class="passage">{phrase(&p.summary)}</span>
                        {difference(p)}
                    </div>
                    {ix
                        .writes()
                        .then(|| {
                            view! {
                                <button
                                    class="link"
                                    title="Open the form where this is"
                                    on:click=move |_| store.edit_problem(&key, &here)
                                >
                                    "Edit"
                                </button>
                            }
                        })}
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
                        let line = format!("line {}", c.line);
                        view! {
                            <li>
                                {source_place(ix, &c.file, c.line, None, line.into_any())}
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
    let outside = (!d.externals.is_empty()).then(|| {
        let rows = d
            .externals
            .iter()
            .map(|e| {
                let web = ["https://", "http://", "mailto:"];
                let address = e.address.clone().filter(|a| web.iter().any(|w| a.to_ascii_lowercase().starts_with(w)));
                // Without an address, the words are no link.
                let opens = address.is_some().then_some("_blank");
                let line = format!("line {}", e.line);
                view! {
                    <li>
                        {source_place(ix, &e.file, e.line, None, line.into_any())} <div class="grow">
                            <b>{e.kind.clone()}</b>
                            " "
                            <a href=address target=opens rel="noreferrer">
                                {e.other.clone()}
                            </a>
                        </div>
                    </li>
                }
            })
            .collect_view();
        view! {
            <section>
                <h3>"Outside the repository"</h3>
                <p class="note">
                    {count(
                        d.externals.len(),
                        "link of the file of external links",
                        "links of the file of external links",
                    )}
                </p>
                <ul class="coverage">{rows}</ul>
            </section>
        }
    });
    view! {
        {difference}
        {code}
        {outside}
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
    // Its one passage is then an empty one, for its first words.
    let wordless = Memo::new(move |_| {
        let empty = |t: &SectionText| match t.passages.as_slice() {
            [p] => p.document.as_ref().is_some_and(|d| d.draft.body.is_empty()),
            _ => false,
        };
        text.with(|t| t.as_ref().is_some_and(empty))
    });
    view! {
        <header class="head">
            <div class="line">
                <span class="quiet">"Section"</span>
                <span class="spacer"></span>
                <PinButton place=Place::Section(name.get_value()) />
                <Close />
            </div>
            <h2>{title}</h2>
            <Show when=move || store.index.with(|ix| ix.writes())>
                <div class="line actions">
                    <button
                        class="button"
                        title="Edit the title of this section"
                        on:click=move |_| name.with_value(|n| store.edit_own(n, None))
                    >
                        <Icon name="edit" />
                        "Edit title"
                    </button>
                    <button
                        class="button"
                        title="New artifact at the end of this section (N)"
                        on:click=move |_| name.with_value(|n| store.start_in(n))
                    >
                        <Icon name="plus" />
                        "New artifact here"
                    </button>
                </div>
            </Show>
        </header>
        <div class="scroll pad">
            <div class:authored=move || store.index.with(|ix| ix.writes())>
                <Prose
                    html
                    class="prose section-text"
                    home=Shown::Section(name.get_value())
                    edit=Callback::new(move |n| name.with_value(|name| store.edit_own(name, Some(n))))
                />
            </div>
            <Show when=move || wordless.get() && store.index.with(|ix| ix.writes())>
                <p class="note">"This section has no text of its own yet."</p>
                <button
                    class="button"
                    title="Write a text under the heading of this section"
                    on:click=move |_| name.with_value(|n| store.edit_own(n, Some(0)))
                >
                    <Icon name="edit" />
                    "Write it"
                </button>
            </Show>
            {move || {
                text.get()
                    .map(|t| {
                        let ix = store.index.get();
                        view! { <p class="source">{file_line(&ix, &t.file, t.line)}</p> }
                    })
            }}
        </div>
    }
}

//! The pane on the left: the search, the sections of the document, what
//! changed, and the problems.

// IMP-UI.SEARCH-01: satisfy FRE-VIEW.MATCHES-01

use super::icons::{Icon, MarkIcon, Swatch};
use super::net::Failure;
use super::picker::into_view;
use super::pins::PinBar;
use super::store::{Dialog, Store, Tab, store};
use super::{artifact_name, close_menus, count, message, message_in_list, open_menu, phrase, spot};
use crate::index::{Index, marked};
use crate::marks::Mark;
use crate::places::Place;
use crate::route::Shown;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use reqman_api::{Change, Problem, Severity};
use std::collections::BTreeSet;
use std::sync::Arc;

#[component]
pub fn Navigator() -> impl IntoView {
    let store = store();
    let searching = move || store.query.with(|q| !q.trim().is_empty());
    let changes = Memo::new(move |_| {
        store
            .index
            .with(|ix| ix.spec.artifacts.iter().filter(|a| a.change != Change::None).count() + ix.spec.removed.len())
    });
    let breaches = Memo::new(move |_| {
        store.index.with(|ix| {
            let here = ix.spec.artifacts.iter().flat_map(|a| &a.problems).chain(&ix.spec.problems);
            here.filter(|p| p.severity != Severity::Open).count()
        })
    });
    let tab = move |tab: Tab, name: &'static str, n: Option<Memo<usize>>| {
        view! {
            <button
                class="tab"
                role="tab"
                aria-selected=move || (store.tab.get() == tab).to_string()
                on:click=move |_| store.tab.set(tab)
            >
                {name}
                {move || n.map(|n| n.get()).filter(|n| *n > 0).map(|n| view! { <span class="n">{n}</span> })}
            </button>
        }
    };
    view! {
        <aside class="navigator" aria-label="Artifacts">
            <Search />
            <Drafts />
            <Show
                when=searching
                fallback=move || {
                    view! {
                        <div class="tabs" role="tablist">
                            {tab(Tab::Sections, "Document", None)}
                            {tab(Tab::Changes, "Changes", Some(changes))}
                            {tab(Tab::Problems, "Problems", Some(breaches))}
                        </div>
                        <div class="scroll" role="tabpanel">
                            {move || match store.tab.get() {
                                Tab::Sections => view! { <Sections /> }.into_any(),
                                Tab::Changes => view! { <Changes /> }.into_any(),
                                Tab::Problems => view! { <Problems /> }.into_any(),
                            }}
                        </div>
                    }
                }
            >
                <Found />
            </Show>
        </aside>
    }
}

#[component]
fn Search() -> impl IntoView {
    let store = store();
    let input = NodeRef::<html::Input>::new();
    let key = move |e: ev::KeyboardEvent| match e.key().as_str() {
        "Enter" | "ArrowDown" | "ArrowUp" => {
            e.prevent_default();
            store.step_match(e.key() != "ArrowUp" && !e.shift_key());
        }
        "Escape" => {
            e.stop_propagation();
            store.query.set(String::new());
            if let Some(i) = input.get_untracked() {
                let _ = i.blur();
            }
        }
        _ => {}
    };
    view! {
        <div class="search">
            <Icon name="search" />
            <input
                node_ref=input
                id="search"
                type="search"
                placeholder="Search"
                aria-label="Search identifiers, titles and texts"
                autocomplete="off"
                spellcheck="false"
                prop:value=move || store.query.get()
                on:input=move |e| store.query.set(event_target_value(&e))
                on:keydown=key
            />
            <kbd>"Ctrl K"</kbd>
        </div>
    }
}

/// What a search found, with the way from one to the next.
#[component]
fn Found() -> impl IntoView {
    /// More than anyone steps through.
    const LISTED: usize = 120;
    let store = store();
    let at = move || {
        let ix = store.index.get();
        let here = store.shown.get().artifact().and_then(|k| ix.find(k));
        store.matches.with(|m| here.and_then(|h| m.iter().position(|m| m.artifact == h)))
    };
    let total = move || store.matches.with(|m| m.len());
    let rows = move || {
        let ix = store.index.get();
        let found = store.matches.get();
        let query = store.query.get();
        let rows = found
            .iter()
            .take(LISTED)
            .map(|m| {
                let a = ix.artifact(m.artifact);
                let passage =
                    m.passage.as_ref().map(|p| view! { <span class="passage">{words(p, &query)}</span> }.into_any());
                titled(store, &ix, m.artifact, words(&a.title, &query), words(&a.id, &query), passage, None)
            })
            .collect_view();
        let rest = found.len().saturating_sub(LISTED);
        view! {
            {rows}
            {(rest > 0)
                .then(|| view! { <p class="note">{format!("And {rest} more: add a word to narrow the search.")}</p> })}
        }
    };
    view! {
        <div class="found">
            <span class="grow">
                {move || match (at(), total()) {
                    (_, 0) => "Nothing holds that text".to_string(),
                    (Some(i), n) => format!("{} of {n}", i + 1),
                    (None, n) => count(n, "artifact", "artifacts"),
                }}
            </span>
            <button
                class="tool"
                title="The one before (Shift+Enter)"
                disabled=move || total() == 0
                on:click=move |_| store.step_match(false)
            >
                <Icon name="up" />
            </button>
            <button
                class="tool"
                title="The next one (Enter)"
                disabled=move || total() == 0
                on:click=move |_| store.step_match(true)
            >
                <Icon name="down" />
            </button>
            <button class="tool" title="End the search (Esc)" on:click=move |_| store.query.set(String::new())>
                <Icon name="close" />
            </button>
        </div>
        <div class="scroll">{rows}</div>
    }
}

/// The edits that are not saved.
#[component]
fn Drafts() -> impl IntoView {
    let store = store();
    let open = move || {
        store.drafts.with(|d| {
            d.iter().filter(|e| e.changed() || matches!(e.shown.get(), Shown::New(_))).copied().collect::<Vec<_>>()
        })
    };
    view! {
        <Show when=move || !open().is_empty()>
            <div class="drafts">
                <h3>"Not saved"</h3>
                {move || {
                    open()
                        .into_iter()
                        .map(|e| {
                            let shown = e.shown.get_untracked();
                            let (to, here) = (shown.clone(), shown);
                            view! {
                                <button
                                    class="row"
                                    class:chosen=move || store.shown.get() == here
                                    on:click=move |_| match &to {
                                        Shown::Artifact(k) => store.show(k),
                                        s => store.set_shown(s.clone()),
                                    }
                                >
                                    <Icon name="edit" />
                                    <span class="grow">
                                        <b>{move || e.name()}</b>
                                        <span class="second">{move || e.draft.with(|d| d.title.text.clone())}</span>
                                    </span>
                                </button>
                            }
                        })
                        .collect_view()
                }}
            </div>
        </Show>
    }
}

/// A text with what a search found in it marked.
fn words(text: &str, query: &str) -> AnyView {
    let piece = |(t, found): (String, bool)| if found { view! { <mark>{t}</mark> }.into_any() } else { t.into_any() };
    marked(text, query).into_iter().map(piece).collect_view().into_any()
}

/// An artifact in a list.
fn row(store: Store, ix: &Arc<Index>, i: usize, below: Option<AnyView>) -> AnyView {
    let a = ix.artifact(i);
    titled(store, ix, i, phrase(&a.title), a.id.clone().into_any(), below, None)
}

/// One of an artifact's problems in a list, which leads to the words about it.
fn problem_row(store: Store, ix: &Arc<Index>, i: usize, at: usize) -> AnyView {
    let a = ix.artifact(i);
    let says = view! { <span class="passage whole">{message_in_list(ix, &a.problems[at].message)}</span> }.into_any();
    titled(store, ix, i, phrase(&a.title), a.id.clone().into_any(), Some(says), Some(at))
}

fn titled(
    store: Store,
    ix: &Arc<Index>,
    i: usize,
    title: AnyView,
    id: AnyView,
    below: Option<AnyView>,
    problem: Option<usize>,
) -> AnyView {
    let a = ix.artifact(i);
    let key = || a.key.clone();
    let (open, over, focus, menu, key) = (key(), key(), key(), key(), key());
    let marks: Vec<Mark> = ix.marks(i).into_iter().filter(|m| *m != Mark::Unmet).collect();
    view! {
        <button
            class="row"
            class:chosen=move || store.shown.with(|s| s.artifact() == Some(&key))
            class:deprecated=a.status == "deprecated"
            data-key=a.key.clone()
            on:click=move |_| match problem {
                Some(at) => store.show_problem(&open, at),
                None => store.show(&open),
            }
            on:dblclick=move |_| store.focus(&focus)
            on:contextmenu=move |e| open_menu(store, &menu, &e)
            on:mouseenter=move |_| store.hover.set(Some(over.clone()))
            on:mouseleave=move |_| store.hover.set(None)
        >
            <Swatch at=ix.type_at(&a.prefix) />
            <span class="grow">
                <span class="title">{title}</span>
                <span class="second">{id}</span>
                {below}
            </span>
            <span class="marks">{marks.into_iter().map(|m| view! { <MarkIcon mark=m /> }).collect_view()}</span>
        </button>
    }
    .into_any()
}

/// The document's outline. A section opens to show its artifacts.
#[component]
fn Sections() -> impl IntoView {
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
        let mut above = Vec::new();
        for s in &ix.spec.sections {
            above.retain(|(d, _): &(usize, String)| *d < s.depth);
            above.push((s.depth, s.name.clone()));
            if s.name == section {
                break;
            }
        }
        if above.iter().any(|(_, n)| !open.with_untracked(|o| o.contains(n))) {
            open.update(|o| o.extend(above.into_iter().map(|(_, n)| n)));
        }
        request_animation_frame(|| into_view(".navigator .scroll .chosen"));
    });
    let rows = move || {
        let ix = store.index.get();
        let opened = open.get();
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
            let below: usize = ix.spec.sections[i..]
                .iter()
                .enumerate()
                .take_while(|(j, n)| *j == 0 || n.depth > s.depth)
                .map(|(_, n)| n.artifacts.len())
                .sum();
            let leaf = !deeper && s.artifacts.is_empty();
            let (name, read, chosen) = (s.name.clone(), s.name.clone(), s.name.clone());
            let prose = s.prose;
            out.push(
                view! {
                    <div
                        class=format!("section d{}", s.depth)
                        class:chosen=move || store.shown.with(|s| *s == Shown::Section(chosen.clone()))
                    >
                        <button
                            class="fold"
                            aria-expanded=(!leaf).then(|| is_open.to_string())
                            on:click=move |_| {
                                if leaf {
                                    store.set_shown(Shown::Section(name.clone()));
                                } else {
                                    open.update(|o| {
                                        if !o.remove(&name) {
                                            o.insert(name.clone());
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
                out.extend(s.artifacts.iter().filter_map(|k| ix.find(k)).map(|i| row(store, &ix, i, None)));
            }
        }
        out.collect_view()
    };
    view! { <div class="sections">{rows}</div> }
}

/// What differs from the main line, and what that may touch.
#[component]
fn Changes() -> impl IntoView {
    let store = store();
    let rows = move || {
        let ix = store.index.get();
        let group = |name: &'static str, mark: Mark, rows: Vec<AnyView>| {
            let n = rows.len();
            (n > 0).then(|| {
                let chosen = mark.clone();
                view! {
                    <div class="group-head">
                        <MarkIcon mark=mark.clone() />
                        <h3>{name}</h3>
                        <span class="n">{n}</span>
                        <button
                            class="link"
                            title="Only these on the graph"
                            on:click=move |_| {
                                store.set_mark(Some(chosen.clone()));
                                store.set_scope(crate::route::Scope::Everything);
                            }
                        >
                            "On the graph"
                        </button>
                    </div>
                    {rows}
                }
            })
        };
        let of = |mark: &Mark| (0..ix.spec.artifacts.len()).filter(|&i| ix.marked(i, mark)).collect::<Vec<_>>();
        let plain = |mark: Mark| of(&mark).into_iter().map(|i| row(store, &ix, i, None)).collect::<Vec<_>>();
        let affected = of(&Mark::Affected)
            .into_iter()
            .map(|i| {
                let why = ix.artifact(i).affected_by.join(", ");
                row(store, &ix, i, Some(view! { <span class="passage">{why}</span> }.into_any()))
            })
            .collect();
        let removed = ix
            .spec
            .removed
            .iter()
            .map(|r| {
                view! {
                    <p class="row gone">
                        <Icon name="trash" />
                        <span class="grow">
                            <span class="title">{r.title.clone()}</span>
                            <span class="second">{r.id.clone()}</span>
                        </span>
                    </p>
                }
            })
            .collect_view();
        let nothing = ix.spec.removed.is_empty() && ix.spec.artifacts.iter().all(|a| a.change == Change::None);
        let base = ix.spec.base.clone();
        view! {
            <p class="note">
                {match (base, nothing) {
                    (None, _) => {
                        "There is no earlier state to compare with, so no edit makes a new version.".to_string()
                    }
                    (Some(b), true) => format!("Nothing differs from {b}."),
                    (Some(b), false) => format!("Since {b}"),
                }}
            </p>
            {group("New", Mark::New, plain(Mark::New))}
            {group("Altered, with a new version", Mark::Altered, plain(Mark::Altered))}
            {group("Status, links or obligations", Mark::Edited, plain(Mark::Edited))}
            {(!ix.spec.removed.is_empty())
                .then(|| {
                    view! {
                        <div class="group-head">
                            <h3>"Removed"</h3>
                            <span class="n">{ix.spec.removed.len()}</span>
                        </div>
                        {removed}
                    }
                })}
            {group("May have to follow", Mark::Affected, affected)}
        }
    };
    view! { <div>{rows}</div> }
}

/// The rules breached, the gravest first, and what is still to do.
#[component]
fn Problems() -> impl IntoView {
    let store = store();
    let open = RwSignal::new(BTreeSet::<String>::new());
    let rows = move || {
        let ix = store.index.get();
        // Those of one kind together, each with its artifact if it has one,
        // and which of the artifact's it is.
        type Found = Vec<(Option<(usize, usize)>, Problem)>;
        let mut groups: Vec<(Severity, String, Found)> = Vec::new();
        let here = ix.spec.artifacts.iter().enumerate();
        let here = here.flat_map(|(i, a)| a.problems.iter().enumerate().map(move |(at, p)| (Some((i, at)), p)));
        for (i, p) in here.chain(ix.spec.problems.iter().map(|p| (None, p))) {
            let name = if p.summary.is_empty() { &p.rule } else { &p.summary };
            match groups.iter_mut().find(|(s, n, _)| *s == p.severity && n == name) {
                Some((_, _, g)) => g.push((i, p.clone())),
                None => groups.push((p.severity, name.clone(), vec![(i, p.clone())])),
            }
        }
        groups.sort_by(|a, b| a.0.cmp(&b.0).then(b.2.len().cmp(&a.2.len())));
        let breaches = groups.iter().any(|g| g.0 != Severity::Open);
        let heading = |s: Severity| match s {
            Severity::Error | Severity::Blocking => "Refused by reqman check",
            Severity::Breach => "Breaches",
            Severity::Open => "Still to do",
        };
        let mut last = None;
        let shown = groups
            .into_iter()
            .map(|(severity, name, problems)| {
                let head = (last != Some(severity)).then(|| view! { <h3 class="severity">{heading(severity)}</h3> });
                last = Some(severity);
                let n = problems.len();
                let is_open = open.with(|o| o.contains(&name)) || (severity != Severity::Open && n <= 12);
                let fold = name.clone();
                let rows = is_open.then(|| {
                    problems
                        .into_iter()
                        .map(|(at, p)| match at {
                            Some((i, at)) => problem_row(store, &ix, i, at),
                            None => view! {
                                <p class="row">
                                    <span class="grow">
                                        <span class="title">{spot(store, &ix, &p)}</span>
                                        <span class="passage whole">{message(store, &ix, &p.message)}</span>
                                    </span>
                                </p>
                            }
                            .into_any(),
                        })
                        .collect_view()
                });
                view! {
                    {head}
                    <div class="section">
                        <button
                            class="fold"
                            aria-expanded=is_open.to_string()
                            on:click=move |_| {
                                open.update(|o| {
                                    if !o.remove(&fold) {
                                        o.insert(fold.clone());
                                    }
                                })
                            }
                        >
                            <Icon name="chevron" />
                            <span class="grow">{phrase(&name)}</span>
                            <span class="n">{n}</span>
                        </button>
                    </div>
                    {rows}
                }
            })
            .collect_view();
        view! {
            {(!breaches)
                .then(|| {
                    view! {
                        <p class="note good">
                            <Icon name="check" />
                            "No rule is breached."
                        </p>
                    }
                })}
            {shown}
        }
    };
    view! { <div class="problems">{rows}</div> }
}

/// Who is signed in to an editor that several people share, and the way out.
#[component]
fn Account() -> impl IntoView {
    let store = store();
    let user = Memo::new(move |_| store.index.with(|ix| ix.spec.user.clone()));
    move || {
        user.get().map(|u| {
            let may =
                if u.writes { "you can read and edit this specification" } else { "you can read this specification" };
            view! {
                <details class="menu">
                    <summary class="button" title=format!("Signed in as {}", u.name)>
                        <Icon name="user" />
                        <span class="word cut">{u.name.clone()}</span>
                        <Icon name="down" />
                    </summary>
                    <div class="sheet right account">
                        <h4>{u.name.clone()}</h4>
                        <p class="note">{format!("As {}, {may}.", u.role)}</p>
                        <button
                            class="choice"
                            on:click=move |_| {
                                close_menus(store, None);
                                store.sign_out();
                            }
                        >
                            <Icon name="leave" />
                            "Sign out"
                        </button>
                    </div>
                </details>
            }
        })
    }
}

/// A place as a title names it.
fn words_for(ix: &Index, place: &Place) -> String {
    match place {
        Place::Artifact(key) => ix.get(key).map_or_else(|| key.clone(), |a| a.id.clone()),
        Place::Section(name) => {
            let title = ix.section(name).map_or(name.as_str(), |s| s.title.as_str());
            format!("the section {}", title.replace('`', ""))
        }
    }
}

/// The bar over the whole page.
#[component]
pub fn TopBar() -> impl IntoView {
    let store = store();
    let step = move |redo: bool| {
        let label =
            Memo::new(move |_| store.index.with(|ix| if redo { ix.spec.redo.clone() } else { ix.spec.undo.clone() }));
        let title = move || match label.get() {
            Some(l) => format!("{} {l}", if redo { "Redo" } else { "Undo" }),
            None => format!("Nothing to {}", if redo { "redo" } else { "undo" }),
        };
        view! {
            <button
                class="tool"
                title=title
                disabled=move || label.get().is_none() || store.saving.get()
                on:click=move |_| store.step_back(redo)
            >
                <Icon name=if redo { "redo" } else { "undo" } />
            </button>
        }
    };
    // Back to the place before, or forward to the one after, along the
    // browser's history.
    let way = move |forward: bool| {
        let leads = Memo::new(move |_| {
            let to = store.way(forward).map(|s| s.to);
            store.index.with(|ix| to.map(|p| words_for(ix, &p)))
        });
        let title = move || match (leads.get(), forward) {
            (Some(to), false) => format!("Back to {to}"),
            (Some(to), true) => format!("Forward to {to}"),
            (None, false) => "Nothing to go back to".to_string(),
            (None, true) => "Nothing to go forward to".to_string(),
        };
        view! {
            <button
                class="tool"
                title=title
                aria-label=if forward { "Forward" } else { "Back" }
                disabled=move || leads.with(Option::is_none)
                on:click=move |_| store.step(forward)
            >
                <Icon name=if forward { "right" } else { "left" } />
            </button>
        }
    };
    let path = move || {
        store.index.with(|ix| match ix.spec.root.as_str() {
            "" => ix.spec.main.clone(),
            root => format!("{root}/{}", ix.spec.main),
        })
    };
    view! {
        <header class="top">
            <img src="icon.svg" alt="" width="20" height="20" />
            <div class="group" role="group" aria-label="Back and forward">
                {way(false)}
                {way(true)}
            </div>
            <h1>{move || store.index.with(|ix| ix.spec.title.clone())}</h1>
            <span class="quiet" title=path>
                {move || store.index.with(|ix| ix.spec.main.clone())}
            </span>
            <PinBar />
            <span class="spacer"></span>
            <Show when=move || store.writes()>
                <div class="group" role="group" aria-label="Saved edits">
                    {step(false)}
                    {step(true)}
                </div>
                <button class="button" title="New artifact (N)" on:click=move |_| store.start_blank()>
                    <Icon name="plus" />
                    <span class="word">"New artifact"</span>
                </button>
            </Show>
            <button class="tool" title="Read the files again" on:click=move |_| store.reload()>
                <Icon name="reload" />
            </button>
            <button
                class="tool keys-help"
                title="Keys and mouse (?)"
                on:click=move |_| store.dialog.set(Some(Dialog::Keys))
            >
                <Icon name="keys" />
            </button>
            <button class="tool" title="Light or dark" on:click=move |_| store.turn_theme()>
                {move || {
                    if store.dark() {
                        view! { <Icon name="sun" /> }
                    } else {
                        view! { <Icon name="moon" /> }
                    }
                }}
            </button>
            <Account />
        </header>
        {move || {
            store
                .away
                .get()
                .map(|f| {
                    let signed_out = f == Failure::SignedOut;
                    let writes = store.writes();
                    view! {
                        <div class="alert" role="alert">
                            <MarkIcon mark=Mark::Breach />
                            <span>
                                {f.message()} {writes.then_some(" What you have not saved stays in this browser.")} " "
                                {signed_out
                                    .then(|| {
                                        // The page to sign in at takes the
                                        // place of this one, and leads back
                                        // to it.
                                        view! {
                                            <button
                                                class="link"
                                                on:click=move |_| {
                                                    let _ = location().reload();
                                                }
                                            >
                                                "Sign in again"
                                            </button>
                                        }
                                    })}
                            </span>
                        </div>
                    }
                })
        }}
        {move || {
            store
                .index
                .with(|ix| ix.spec.trouble.clone())
                .map(|m| {
                    view! {
                        <div class="alert" role="alert">
                            <MarkIcon mark=Mark::Breach />
                            <span>
                                "The files cannot be read as they are now, so this is what they said before: "
                                <b>{phrase(&m)}</b>
                            </span>
                        </div>
                    }
                })
        }}
    }
}

/// The relationships between two domains, by kind (FRE-VIEW.CROSSLINKS-01).
#[component]
pub fn Between(a: String, b: String) -> impl IntoView {
    let store = store();
    let (one, two) = (a.clone(), b.clone());
    let rows = move || {
        let ix = store.index.get();
        ix.spec
            .kinds
            .iter()
            .filter_map(|kind| {
                let links: Vec<(usize, usize)> = ix
                    .spec
                    .artifacts
                    .iter()
                    .enumerate()
                    .flat_map(|(i, s)| s.links.iter().filter(|l| l.kind == kind.name).map(move |l| (i, l)))
                    .filter_map(|(i, l)| Some((i, ix.find(&l.to)?)))
                    .filter(|&(s, t)| {
                        let ends = (&ix.artifact(s).domain, &ix.artifact(t).domain);
                        ends == (&one, &two) || ends == (&two, &one)
                    })
                    .collect();
                (!links.is_empty()).then(|| {
                    let n = links.len();
                    view! {
                        <div class="group-head">
                            <h3>{kind.outgoing.clone()}</h3>
                            <span class="n">{n}</span>
                        </div>
                        {links
                            .into_iter()
                            .map(|(s, t)| {
                                view! {
                                    <div class="pair">
                                        {artifact_name(store, &ix, &ix.artifact(s).key)} <div>
                                            <Icon name="right" />
                                            {artifact_name(store, &ix, &ix.artifact(t).key)}
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()}
                    }
                })
            })
            .collect_view()
    };
    let to = |d: String| {
        let name = d.clone();
        view! {
            <button class="button" on:click=move |_| store.set_scope(crate::route::Scope::Domain(d.clone()))>
                "Open "
                {name}
            </button>
        }
    };
    view! {
        <header class="head">
            <div class="line">
                <span class="quiet">"Relationships between two domains"</span>
                <span class="spacer"></span>
                <button class="tool" title="Close (Esc)" on:click=move |_| store.set_shown(Shown::Nothing)>
                    <Icon name="close" />
                </button>
            </div>
            <h2>{a.clone()}" and "{b.clone()}</h2>
            <div class="line">{to(a)}{to(b)}</div>
        </header>
        <div class="scroll pad">{rows}</div>
    }
}

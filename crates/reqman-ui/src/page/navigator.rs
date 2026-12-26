//! The pane on the left: the search, the outline of the document, what
//! changed, the problems, and the state of the document; and the bar at the
//! top, with the menu of the project.

// IMP-UI.SEARCH-01: satisfy FRE-VIEW.MATCHES-01
// IMP-UI.PDF-01: satisfy FDS-VIEW.DOWNLOAD-03 partial: steps 2 and 4, and what the page says of the failures; store.rs fetches the file and saves it, and pdf.rs of reqman-editor finds it
// IMP-UI.BUILDING-01: satisfy FDS-VIEW.BUILD-01 partial: of step 1, the item in the menu, and what it says of unsaved edits; the progress, and the failure that stays until the user dismisses it
// IMP-UI.SWITCH-01: satisfy FDS-EDIT.SWITCH-02 partial: steps 2 and 3 and the failures, the menu of the project; index.rs gives its entries, and store.rs posts the choice

use super::help::HelpMenu;
use super::icons::{Icon, MarkIcon, Swatch};
use super::net::Failure;
use super::outline::Outline;
use super::pins::PinBar;
use super::store::{Dialog, Part, Store, Tab, store};
use super::{artifact_name, close_menus, count, message, message_in_list, open_menu, phrase, spot};
use crate::builds;
use crate::index::{Entry, Index, STOP, marked};
use crate::keys::choice;
use crate::marks::{self, Mark};
use crate::places::Place;
use crate::route::Shown;
use crate::skills;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use reqman_api::{Ask, Base, Change, Pdf, PdfState, Problem, Severity};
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
                                Tab::Sections => view! { <Outline /> }.into_any(),
                                Tab::Changes => view! { <Changes /> }.into_any(),
                                Tab::Problems => view! { <Problems /> }.into_any(),
                            }}
                        </div>
                    }
                }
            >
                <Found />
            </Show>
            <PdfStanding />
        </aside>
    }
}

/// The state of the document as LaTeX last made it, or how far a build has
/// come, and why the last one gave none. It stays at the foot of the pane,
/// whatever that shows; the menu of the project builds the PDF, and downloads
/// it.
#[component]
fn PdfStanding() -> impl IntoView {
    let store = store();
    let says = move || {
        let coming = store.build.with(|b| b.as_ref().and_then(|b| builds::progress(&b.stage)));
        coming.unwrap_or_else(|| store.pdf.with(|p| standing(p.as_ref())))
    };
    let failure = Memo::new(move |_| {
        store.build.with(|b| builds::failure(b.as_ref(), store.dismissed.get()).cloned().map(Box::new))
    });
    let dismiss = move |_| store.dismissed.set(store.build.with_untracked(|b| b.as_ref().map_or(0, |b| b.number)));
    view! {
        <div class="row download" title=move || store.pdf.with(|p| p.as_ref().map(|p| p.name.clone()))>
            <Icon name="file" />
            <span class="grow">
                <span class="title">"The PDF"</span>
                <span class="second">
                    {says} <Show when=move || store.fetching.get()>
                        <span class="waits">", on its way…"</span>
                    </Show>
                </span>
            </span>
        </div>
        {move || {
            failure
                .get()
                .map(|p| {
                    let ix = store.index.get();
                    let at = (!p.place.is_empty()).then(|| view! { <div>{spot(store, &ix, &p)}</div> });
                    view! {
                        <div class="trouble unbuilt">
                            <MarkIcon mark=Mark::Breach />
                            <div class="grow">
                                <div>"The last build gave no PDF."</div>
                                {at}
                                <div>{message(store, &ix, &p.message)}</div>
                            </div>
                            <button class="tool" title="Dismiss" on:click=dismiss>
                                <Icon name="close" />
                            </button>
                        </div>
                    }
                })
        }}
    }
}

/// The menu of the project, at the start of the bar at the top: where the
/// desktop client shows the page, the specifications that it turns to; for
/// whoever may edit, the PDF to build; for everybody, the PDF to download; and
/// for the user of the editor's machine, the skills for their coding agents.
#[component]
fn Project() -> impl IntoView {
    let store = store();
    let entries = Memo::new(move |_| store.index.with(|ix| ix.project()));
    let ready = move || store.pdf.with(|p| p.as_ref().is_some_and(|p| p.state != PdfState::Unfinished));
    let coming = Memo::new(move |_| store.build.with(|b| b.as_ref().and_then(|b| builds::progress(&b.stage))));
    let aged = Memo::new(move |_| {
        store.index.with(|ix| skills::aged(ix.spec.skills.as_deref().unwrap_or_default(), &ix.spec.help.release))
    });
    // LaTeX reads the files, and not what is only in this page.
    let lacks = move || {
        store.drafts.track();
        let n = store.unsaved().len();
        (n > 0).then(|| format!("Without {}", count(n, "edit that is not saved", "edits that are not saved")))
    };
    // The page goes while the client turns: nothing may be half saved then.
    let busy = move || store.saving.get();
    let ask = move |a: Ask| {
        close_menus(store, None);
        store.ask_desktop(&a);
    };
    let entry = move |e: Entry| match e {
        Entry::Start => view! {
            <button class="choice" disabled=busy on:click=move |_| ask(Ask::Start)>
                <Icon name="plus" />
                {e.words()}
            </button>
        }
        .into_any(),
        Entry::Open => view! {
            <button class="choice" disabled=busy on:click=move |_| ask(Ask::Open)>
                <Icon name="folder" />
                {e.words()}
            </button>
        }
        .into_any(),
        Entry::Recent(i) => {
            let recent =
                store.index.with_untracked(|ix| ix.spec.desktop.as_ref().and_then(|d| d.recent.get(i).cloned()));
            let recent = recent.unwrap_or_default();
            let (path, title, shown) = (recent.path.clone(), recent.path.clone(), recent.path);
            view! {
                <button class="choice" title=title disabled=busy on:click=move |_| ask(Ask::Recent(path.clone()))>
                    <Icon name="file" />
                    <span class="grow">
                        <span class="title">{recent.title}</span>
                        <span class="second">{shown}</span>
                    </span>
                </button>
            }
            .into_any()
        }
        Entry::Close => view! {
            <button class="choice" disabled=busy on:click=move |_| ask(Ask::Close)>
                <Icon name="close" />
                {e.words()}
            </button>
        }
        .into_any(),
        Entry::Build => view! {
            <button
                class="choice"
                on:click=move |_| {
                    close_menus(store, None);
                    if coming.with_untracked(Option::is_some) { store.stop_build() } else { store.build_pdf() }
                }
            >
                {move || view! { <Icon name=if coming.with(Option::is_some) { "stop" } else { "run" } /> }}
                <span class="grow">
                    <span class="title">{move || if coming.with(Option::is_some) { STOP } else { e.words() }}</span>
                    {move || coming.get().or_else(lacks).map(|says| view! { <span class="second">{says}</span> })}
                </span>
            </button>
        }
        .into_any(),
        Entry::Pdf => view! {
            <button
                class="choice"
                disabled=move || !ready()
                on:click=move |_| {
                    close_menus(store, None);
                    store.download();
                }
            >
                <Icon name="download" />
                <span class="grow">
                    <span class="title">{e.words()}</span>
                    <span class="second">{move || store.pdf.with(|p| standing(p.as_ref()))}</span>
                </span>
            </button>
        }
        .into_any(),
        Entry::Skills => view! {
            <button
                class="choice"
                on:click=move |_| {
                    close_menus(store, None);
                    store.dialog.set(Some(Dialog::Skills));
                }
            >
                <Icon name="agent" />
                <span class="grow">
                    <span class="title">{e.words()}</span>
                    {move || aged.get().map(|says| view! { <span class="second">{says}</span> })}
                </span>
            </button>
        }
        .into_any(),
    };
    // A rule between the groups, and a heading over those opened last.
    let group = |e: &Entry| match e {
        Entry::Start | Entry::Open => 0,
        Entry::Recent(_) => 1,
        Entry::Close => 2,
        Entry::Build | Entry::Pdf => 3,
        Entry::Skills => 4,
    };
    view! {
        <details class="menu project">
            <summary
                class="button"
                title="The project: its specifications, its PDF, and the skills for its coding agents"
            >
                <Icon name="file" />
                <span class="word">"Project"</span>
                <Icon name="down" />
            </summary>
            <div class="sheet">
                {move || {
                    let entries = entries.get();
                    let mut last = None;
                    entries
                        .into_iter()
                        .map(|e| {
                            let rule = last
                                .is_some_and(|l| l != group(&e))
                                .then(|| view! { <div class="apart" role="separator"></div> });
                            let heading = (e == Entry::Recent(0)).then(|| view! { <h4>{e.words()}</h4> });
                            last = Some(group(&e));
                            view! {
                                {rule}
                                {heading}
                                {entry(e)}
                            }
                        })
                        .collect_view()
                }}
            </div>
        </details>
    }
}

/// What there is to download, in a few words.
fn standing(pdf: Option<&Pdf>) -> String {
    let Some(pdf) = pdf else { return "There is none yet".to_string() };
    match pdf.state {
        PdfState::Current => format!("Built {}", moment(pdf.built)),
        PdfState::Behind => format!("Built {}; the files are newer", moment(pdf.built)),
        PdfState::Unfinished => "LaTeX has not finished it".to_string(),
    }
}

/// A moment where the user is, with its year if that is another one.
fn moment(at: u64) -> String {
    let at = js_sys::Date::new(&(at as f64).into());
    let year = (at.get_full_year() != js_sys::Date::new_0().get_full_year()).then_some(("year", "numeric"));
    let form = js_sys::Object::new();
    for (part, how) in
        [("day", "numeric"), ("month", "short"), ("hour", "2-digit"), ("minute", "2-digit")].into_iter().chain(year)
    {
        let _ = js_sys::Reflect::set(&form, &part.into(), &how.into());
    }
    at.to_locale_string("en-GB", &form).into()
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
pub fn row(store: Store, ix: &Arc<Index>, i: usize, below: Option<AnyView>) -> AnyView {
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
        let base = ix.spec.base.as_ref().map(Base::label);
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

/// What the changes are counted from, and more of it on request
/// (FDS-VIEW.CHANGEBASE-01, steps 3 and 4).
#[component]
fn Compared() -> impl IntoView {
    let store = store();
    let base = Memo::new(move |_| store.index.with(|ix| ix.spec.base.clone()));
    move || {
        let words = marks::compared(base.get().as_ref());
        let said = words.said.iter().map(|s| view! { <p class="note">{phrase(s)}</p> }).collect_view();
        let named = match words.since {
            // The spaces are for those who listen: a flex box drops them.
            Some(since) => view! {
                <span class="word cut">{words.work}</span>
                " "
                <span class="word quiet">"since"</span>
                " "
                <span class="word cut">{since}</span>
            }
            .into_any(),
            None => view! { <span class="word">{words.work}</span> }.into_any(),
        };
        view! {
            <details class="menu compared">
                <summary class="button small" title="What the changes are counted from">
                    <Icon name="branch" />
                    {named}
                    <Icon name="down" />
                </summary>
                <div class="sheet">
                    <h4>"What the changes are counted from"</h4>
                    {said}
                    <button
                        class="choice"
                        on:click=move |_| {
                            close_menus(store, None);
                            store.query.set(String::new());
                            store.tab.set(Tab::Changes);
                            store.bring(Part::List);
                        }
                    >
                        <Icon name="list" />
                        "See the changes"
                    </button>
                </div>
            </details>
        }
    }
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
                            {choice::SIGN_OUT}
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
    let path = move || store.index.with(|ix| ix.main_path());
    view! {
        <header class="top">
            <img src="icon.svg" alt="" width="20" height="20" />
            <Project />
            <HelpMenu />
            <div class="group" role="group" aria-label="Back and forward">
                {way(false)}
                {way(true)}
            </div>
            <h1>{move || store.index.with(|ix| ix.spec.title.clone())}</h1>
            <span class="quiet" title=path>
                {move || store.index.with(|ix| ix.spec.main.clone())}
            </span>
            <Compared />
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
        // IMP-UI.NOREPO-01: satisfy FDS-ARCH.NOREPO-02 partial: step 2, the notice above the list
        {move || {
            store
                .index
                .with(|ix| ix.spec.read_only.clone())
                .map(|why| {
                    view! {
                        <div class="alert note" role="status">
                            <Icon name="branch" />
                            <span>
                                <b>"For reading alone. "</b>
                                {phrase(&why)}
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

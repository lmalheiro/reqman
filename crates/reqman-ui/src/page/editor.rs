//! The pane on the right, to edit: forms for an artifact's attributes, its
//! relationships and its obligations, and its text beside a preview. Each
//! problem shows at the field that holds it, as the user types.

// IMP-UI.FORMS-01: satisfy FDS-EDIT.VALIDATE-03 partial: the forms, each breach at its field with the rule it breaches, and those that the edit brings in elsewhere; the rules run in the editor's local server, not yet in a worker of the page

use super::body::BodyEditor;
use super::drawing::{DrawingButton, Sketched};
use super::icons::{Icon, MarkIcon, Swatch};
use super::picker::ArtifactField;
use super::pins::PinButton;
use super::reader::{Prose, difference, light_up};
use super::store::{Dialog, Editing, Picking, Store, Turn, store};
use super::{count, message, phrase, spot};
use crate::drawing;
use crate::marks::Mark;
use crate::route::Shown;
use crate::starts;
use leptos::html;
use leptos::prelude::*;
use reqman_api::{Checked, DraftObligation, Field, Link, Place, Problem, Severity, Words};
use std::time::Duration;
use wasm_bindgen::JsCast;

/// How long the user must pause before the draft is checked, in
/// milliseconds.
const PAUSE: u64 = 160;

#[component]
pub fn Editor(editing: Editing) -> impl IntoView {
    let store = store();
    let e = editing;
    let shown = e.shown.get_untracked();
    let is_new = matches!(shown, Shown::New(_));
    let reveal = RwSignal::new(None);
    let sketched = Sketched::new(e, reveal);
    // Nothing is missing from a new artifact before the user starts it.
    let blank = Memo::new(move |_| is_new && !e.changed());

    // Checked when it opens, a moment after each change, and when the files
    // say something else.
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    Effect::new(move |before: Option<()>| {
        e.draft.track();
        store.index.track();
        e.stale.set(true);
        timer.update_value(|t| {
            if let Some(t) = t.take() {
                t.clear();
            }
            let pause = Duration::from_millis(if before.is_some() { PAUSE } else { 0 });
            *t = set_timeout_with_handle(move || store.check(e), pause).ok();
        });
    });
    on_cleanup(move || {
        timer.try_update_value(|t| {
            if let Some(t) = t.take() {
                t.clear();
            }
        });
    });

    let checked = move || e.checked.get().unwrap_or_default();
    let html = Memo::new(move |before: Option<&String>| {
        // The last text that could be read stays while the next one cannot.
        let now = e.checked.with(|c| c.as_ref().and_then(|c| c.html.clone()));
        now.or_else(|| before.cloned()).unwrap_or_else(|| e.was.with(|w| w.html.clone()))
    });
    let passages = Signal::derive(move || {
        let body = e.draft.with_untracked(|d| d.body.clone());
        let stopped = sketched.stopped.get().into_iter().filter_map(|s| {
            let (from, to) = drawing::passage(&body, s.line)?;
            Some((from, to, false, format!("Not drawn: {}", s.message)))
        });
        checked()
            .problems
            .iter()
            .filter(|p| p.field == Field::Body && p.severity != Severity::Open)
            .filter_map(|p| p.span.map(|(from, to)| (from, to, p.severity == Severity::Error, p.message.clone())))
            .chain(stopped)
            .collect::<Vec<_>>()
    });
    // A relationship drawn on the graph shows in the form, and so does what
    // the user came to mend. Otherwise they start with what is missing first,
    // or with the text.
    let turned = store.turn.with_untracked(|t| t.as_ref().is_some_and(|t| e.is(&t.shown)));
    let form = NodeRef::<html::Div>::new();
    Effect::new(move |before: Option<()>| {
        let Some(div) = form.get() else { return };
        if before.is_none() && is_new && !turned {
            let named = e.draft.with_untracked(|d| !d.subid.is_empty() && !d.subid.ends_with('.'));
            request_animation_frame(move || {
                if let Some(i) = document().get_element_by_id(if named { "title" } else { "subid" }) {
                    let _ = i.unchecked_into::<web_sys::HtmlInputElement>().focus();
                }
            });
        }
        // Once the draft was checked, what is wrong shows too.
        if e.stale.get() {
            return;
        }
        let Some(Turn { field, span, .. }) = store.turn.get().filter(|t| e.is(&t.shown)) else { return };
        store.turn.set(None);
        request_animation_frame(move || {
            // The identifier may stand above the form.
            let Some(panel) = div.parent_element() else { return };
            let Ok(Some(part)) = panel.query_selector(&format!("[data-field=\"{}\"]", field_name(field))) else {
                return;
            };
            match (field, span) {
                // The text shows the passage itself.
                (Field::Body, Some(_)) if !e.changed_now() => reveal.set(span),
                (Field::Relationships | Field::Obligations | Field::Body | Field::Whole, _) => {
                    let by = part.get_bounding_client_rect().top() - div.get_bounding_client_rect().top();
                    div.set_scroll_top(div.scroll_top() + by as i32 - 12);
                }
                _ => {
                    if let Ok(Some(first)) = part.query_selector("select, input, textarea") {
                        let quiet = web_sys::FocusOptions::new();
                        quiet.set_prevent_scroll(true);
                        let _ = first.unchecked_into::<web_sys::HtmlElement>().focus_with_options(&quiet);
                    }
                    light_up(vec![part]);
                }
            }
        });
    });
    let saves = move || {
        (e.changed() || is_new || store.takes_version(e))
            && !store.saving.get()
            && e.checked.with(|c| c.as_ref().is_some_and(Checked::saves))
    };
    let version = move || {
        let next = e.checked.with(|c| c.as_ref().map(|c| c.id.clone())).filter(|i| !i.is_empty());
        match (store.held(e), next) {
            (Some(h), Some(n)) if h != n => {
                // Only the version differs, unless it takes another name.
                let same = h.rsplit_once('-').map(|(k, _)| k) == n.rsplit_once('-').map(|(k, _)| k);
                let n = if same { n.rsplit('-').next().unwrap_or_default().to_string() } else { n };
                view! {
                    {h}
                    <Icon name="right" />
                    {n}
                }
                .into_any()
            }
            (Some(id), _) | (None, Some(id)) => view! { {id} }.into_any(),
            (None, None) => view! { "New artifact" }.into_any(),
        }
    };
    let close = shown.clone();
    let home = shown.clone();
    let named = is_new || e.was.with_untracked(|w| w.renamable);
    view! {
        <header class="head">
            <div class="line">
                {move || {
                    store
                        .index
                        .with(|ix| {
                            let prefix = e.draft.with(|d| d.prefix.clone());
                            view! { <Swatch at=ix.type_at(&prefix) /> }
                        })
                }} <h2 class="ids" data-field=(!named).then(|| field_name(Field::Identifier))>
                    {version}
                </h2> <span class="spacer"></span>
                {crate::places::Place::of(&shown).map(|place| view! { <PinButton place /> })}
                <button class="button" on:click=move |_| store.close(e)>
                    {move || if e.changed() || is_new { "Discard" } else { "Close" }}
                </button>
                <button
                    class="button main"
                    title="Save (Ctrl+S)"
                    disabled=move || !saves()
                    on:click=move |_| store.save(e)
                >
                    <Icon name="check" />
                    "Save"
                </button>
            </div>
        </header>
        <div node_ref=form class="scroll pad form">
            {named.then(|| view! { <Naming e is_new /> })}
            <div class="row-field" data-field=field_name(Field::Title)>
                <label for="title">"Title"</label>
                <WordsField
                    id="title"
                    value=Signal::derive(move || e.draft.with(|d| d.title.clone()))
                    set=Callback::new(move |w| e.draft.update(|d| d.title = w))
                    limit=Signal::derive(move || Some(store.index.with(|ix| ix.spec.title_limit)))
                />
                <Problems e fields=vec![Field::Title] />
            </div>
            <div class="cells">
                <div class="row-field" data-field=field_name(Field::Status)>
                    <label for="status">"Status"</label>
                    <Choice
                        id="status"
                        value=Signal::derive(move || e.draft.with(|d| d.status.clone()))
                        among=Signal::derive(move || {
                            store.index.with(|ix| ix.spec.statuses.iter().map(|s| (s.clone(), s.clone())).collect())
                        })
                        set=Callback::new(move |v| e.draft.update(|d| d.status = v))
                    />
                    <Problems e fields=vec![Field::Status] />
                </div>
                <div class="row-field">
                    <label for="stereotype">"Stereotype"</label>
                    <Choice
                        id="stereotype"
                        value=Signal::derive(move || e.draft.with(|d| d.stereotype.clone()))
                        among=Signal::derive(move || {
                            store.index.with(|ix| ix.spec.stereotypes.iter().map(|s| (s.clone(), s.clone())).collect())
                        })
                        set=Callback::new(move |v| e.draft.update(|d| d.stereotype = v))
                    />
                </div>
            </div>
            <div class="row-field" data-field=field_name(Field::Body)>
                <span class="label">"Text"</span>
                <div class="text-panes">
                    <BodyEditor editing=e problems=passages reveal cursor=sketched.cursor start=!is_new && !turned>
                        <DrawingButton sketched />
                    </BodyEditor>
                    <div class="preview">
                        <span class="corner">"As it reads"</span>
                        <Prose html home=home choose=sketched.choose />
                    </div>
                </div>
                <Problems e fields=vec![Field::Body] reveal=reveal />
            </div>
            <Relationships e />
            <Obligations e />
            <Problems e fields=vec![Field::Whole, Field::Identifier] />
            <Elsewhere e />
            {(!is_new)
                .then(|| {
                    let key = close.artifact().unwrap_or_default().to_string();
                    view! {
                        <div class="line">
                            <button
                                class="button danger"
                                on:click=move |_| store.dialog.set(Some(Dialog::Delete(key.clone())))
                            >
                                <Icon name="trash" />
                                "Delete the artifact"
                            </button>
                            <span class="quiet">
                                "Or give it the status "<code>"deprecated"</code>", which keeps what refers to it."
                            </span>
                        </div>
                    }
                })}
        </div>
        <Effects e is_new blank stopped=Signal::derive(move || sketched.stopped.with(Vec::len)) />
    }
}

/// What saving would do, or what stands in its way.
#[component]
fn Effects(
    e: Editing,
    is_new: bool,
    blank: Memo<bool>,
    /// How many of its drawings LaTeX cannot draw.
    stopped: Signal<usize>,
) -> impl IntoView {
    let store = store();
    let words = move || {
        let Some(c) = e.checked.get() else { return view! { <span class="quiet">"Checking…"</span> }.into_any() };
        let errors = c.problems.iter().filter(|p| p.severity == Severity::Error).count();
        if blank.get() && errors > 0 {
            return view! { <span class="quiet">"Say what it requires, and give it a title."</span> }.into_any();
        }
        // A relationship just added waits for its other end.
        let empty = |i: usize| e.draft.with(|d| d.relationships.get(i).is_some_and(|l| l.id.is_empty()));
        let waits = |p: &Problem| matches!(p.field, Field::Relationship(i) if empty(i));
        if errors > 0 && c.problems.iter().filter(|p| p.severity == Severity::Error).all(waits) {
            return view! { <span class="quiet">"Choose the artifact that the relationship points at."</span> }
                .into_any();
        }
        if errors > 0 {
            return view! {
                <MarkIcon mark=Mark::Breach />
                <span>
                    {count(errors, "thing keeps it from being saved", "things keep it from being saved")}
                    ", marked above."
                </span>
            }
            .into_any();
        }
        if !e.changed() && !is_new && !store.takes_version(e) {
            return view! { <span class="quiet">"Nothing is changed yet."</span> }.into_any();
        }
        let mut says = vec![match store.held(e) {
            None => format!("Saving adds {}", c.id),
            Some(h) if h != c.id => format!("Saving makes it {}", c.id),
            Some(_) => "Saving keeps its version".to_string(),
        }];
        if c.references > 0 {
            says.push(format!(
                "{} in {} {}",
                count(c.references, "reference", "references"),
                count(c.files, "file", "files"),
                if c.references == 1 { "follows" } else { "follow" }
            ));
        }
        let new = c.problems.iter().chain(&c.elsewhere).filter(|p| p.new && p.severity != Severity::Open).count();
        if new > 0 {
            says.push(count(new, "new breach", "new breaches"));
        }
        if c.settled > 0 {
            says.push(format!("{} settled", count(c.settled, "problem", "problems")));
        }
        let stopped = stopped.get();
        if stopped > 0 {
            says.push(count(stopped, "drawing that LaTeX cannot draw", "drawings that LaTeX cannot draw"));
        }
        view! {
            {(new + stopped > 0).then(|| view! { <MarkIcon mark=Mark::Breach /> })}
            <span>{says.join(" · ")}</span>
        }
        .into_any()
    };
    view! {
        <footer class="effects" class:stale=move || e.stale.get() aria-live="polite">
            {words}
        </footer>
    }
}

/// The type, the name and the place of an artifact that the main line does
/// not hold yet.
#[component]
fn Naming(e: Editing, is_new: bool) -> impl IntoView {
    let store = store();
    let by_hand = RwSignal::new(!is_new);
    let prefix = Memo::new(move |_| e.draft.with(|d| d.prefix.clone()));
    let domain = Memo::new(move |_| e.draft.with(|d| starts::domain(&d.subid).to_string()));
    // The place follows the type and the domain, until the user sets it.
    Effect::new(move |before: Option<()>| {
        let place = store.index.with(|ix| prefix.with(|p| domain.with(|d| starts::usual_place(ix, p, d))));
        if before.is_some() && !by_hand.get_untracked() && e.draft.with_untracked(|d| d.place != place) {
            e.draft.update(|d| d.place = place);
        }
    });
    let types = Signal::derive(move || {
        store.index.with(|ix| {
            let written = ix.spec.types.iter().filter(|t| t.prefix != "IMP");
            written.map(|t| (t.prefix.clone(), format!("{} · {}", t.prefix, t.name))).collect::<Vec<_>>()
        })
    });
    let set_type = move |p: String| {
        let ix = store.now();
        e.draft.update(|d| {
            let old = std::mem::replace(&mut d.prefix, p);
            if !is_new {
                return;
            }
            // What the old type brought goes with it.
            if d.obligations == starts::usual_obligations(&ix, &old) {
                d.obligations = starts::usual_obligations(&ix, &d.prefix);
            }
            d.stereotype = ix.type_info(&d.prefix).map(|t| t.stereotype.clone()).unwrap_or_default();
            if let (Some(kind), [l]) = (starts::usual_kind(&ix, &d.prefix), d.relationships.as_mut_slice()) {
                l.kind = kind;
            }
        });
    };
    let section = Memo::new(move |_| {
        let place = e.draft.with(|d| d.place.clone());
        store.index.with(|ix| match place {
            Some(Place::After(k)) => ix.get(&k).map(|a| a.section.clone()),
            Some(Place::In(s)) => Some(s),
            None => None,
        })
    });
    let places = Signal::derive(move || {
        let here = section.get();
        store.index.with(|ix| {
            let mut out: Vec<(String, String)> = Vec::new();
            for s in &ix.spec.sections {
                // One that takes no more at its end may still hold the place.
                if s.open || here.as_ref() == Some(&s.name) {
                    out.push((
                        format!("in:{}", s.name),
                        format!("{}{}", "\u{2003}".repeat(s.depth.saturating_sub(1)), s.title.replace('`', "")),
                    ));
                }
            }
            out
        })
    });
    let after = Signal::derive(move || {
        store.index.with(|ix| {
            let mut out = vec![(String::new(), "at its end".to_string())];
            let keys = section.get().and_then(|s| ix.section(&s).map(|s| s.artifacts.clone())).unwrap_or_default();
            out.extend(
                keys.into_iter().filter_map(|k| ix.get(&k).map(|a| (k.clone(), format!("after {} {}", a.id, a.title)))),
            );
            out
        })
    });
    view! {
        <div class="naming" data-field=field_name(Field::Identifier)>
            <div class="row-field">
                <label for="type">"Type"</label>
                <Choice id="type" value=prefix among=types set=Callback::new(set_type) />
            </div>
            <div class="row-field">
                <label for="subid">"Domain and name"</label>
                <input
                    id="subid"
                    class="field"
                    placeholder="MODEL.HISTORY"
                    autocomplete="off"
                    spellcheck="false"
                    prop:value=move || e.draft.with(|d| d.subid.clone())
                    on:input=move |ev| e.draft.update(|d| d.subid = event_target_value(&ev).to_uppercase())
                />
            </div>
        </div>
        <Problems e fields=vec![Field::Identifier] />
        {is_new
            .then(|| {
                view! {
                    <div class="naming">
                        <div class="row-field">
                            <label for="section">"Section"</label>
                            <Choice
                                id="section"
                                value=Signal::derive(move || {
                                    section.get().map(|s| format!("in:{s}")).unwrap_or_default()
                                })
                                among=places
                                set=Callback::new(move |v: String| {
                                    by_hand.set(true);
                                    e.draft
                                        .update(|d| d.place = v.strip_prefix("in:").map(|s| Place::In(s.to_string())));
                                })
                            />
                        </div>
                        <div class="row-field">
                            <label for="after">"Place"</label>
                            <Choice
                                id="after"
                                value=Signal::derive(move || {
                                    e.draft
                                        .with(|d| match &d.place {
                                            Some(Place::After(k)) => k.clone(),
                                            _ => String::new(),
                                        })
                                })
                                among=after
                                set=Callback::new(move |v: String| {
                                    by_hand.set(true);
                                    let s = section.get_untracked();
                                    e.draft
                                        .update(|d| {
                                            d.place = if v.is_empty() {
                                                s.map(Place::In)
                                            } else {
                                                Some(Place::After(v))
                                            };
                                        });
                                })
                            />
                        </div>
                    </div>
                }
            })}
    }
}

/// A choice among values, each with the words that show it. A value that is
/// not among them shows too, since the files may hold it.
#[component]
fn Choice(
    id: &'static str,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] among: Signal<Vec<(String, String)>>,
    set: Callback<String>,
) -> impl IntoView {
    let options = move || {
        let mut all = among.get();
        let held = value.get();
        if !all.iter().any(|(v, _)| *v == held) {
            all.insert(0, (held.clone(), held.clone()));
        }
        all.into_iter()
            .map(|(v, words)| {
                let chosen = v == held;
                view! {
                    <option value=v prop:selected=chosen selected=chosen>
                        {words}
                    </option>
                }
            })
            .collect_view()
    };
    view! {
        <select id=id class="field" on:change=move |ev| set.run(event_target_value(&ev))>
            {options}
        </select>
    }
}

/// A short text. One that holds LaTeX that plain text cannot say is edited
/// as LaTeX, and says so.
#[component]
fn WordsField(
    #[prop(optional)] id: &'static str,
    #[prop(into)] value: Signal<Words>,
    set: Callback<Words>,
    #[prop(into, optional)] limit: Signal<Option<usize>>,
    #[prop(optional)] long: bool,
    #[prop(optional)] hint: &'static str,
) -> impl IntoView {
    let length = move || value.with(|w| w.text.chars().count());
    let change = move |text: String| {
        let latex = value.with_untracked(|w| w.latex);
        // A line break in a short text says no more than a space.
        set.run(Words { text: text.replace('\n', " "), latex });
    };
    view! {
        <div class="words">
            {if long {
                let area = NodeRef::<html::Textarea>::new();
                Effect::new(move || {
                    value.track();
                    request_animation_frame(move || {
                        if let Some(a) = area.try_get_untracked().flatten() {
                            let style = web_sys::HtmlElement::style(&a);
                            let _ = style.set_property("height", "auto");
                            let _ = style.set_property("height", &format!("{}px", a.scroll_height() + 2));
                        }
                    });
                });
                // As high as its text.
                view! {
                    <textarea
                        node_ref=area
                        class="field"
                        rows="1"
                        placeholder=hint
                        prop:value=move || value.with(|w| w.text.clone())
                        on:input=move |ev| change(event_target_value(&ev))
                    ></textarea>
                }
                    .into_any()
            } else {
                view! {
                    <input
                        id=id
                        class="field"
                        placeholder=hint
                        autocomplete="off"
                        prop:value=move || value.with(|w| w.text.clone())
                        on:input=move |ev| change(event_target_value(&ev))
                    />
                }
                    .into_any()
            }}
            {move || {
                limit
                    .get()
                    .map(|most| {
                        view! {
                            <span
                                class="length"
                                class:over=move || { length() > most }
                                title="Longer titles do not fit the diagrams of the PDF"
                            >
                                {length}
                                "/"
                                {most}
                            </span>
                        }
                    })
            }}
            {move || {
                value
                    .with(|w| w.latex)
                    .then(|| {
                        view! {
                            <span class="length" title="It holds macros that plain text cannot say">
                                "LaTeX"
                            </span>
                        }
                    })
            }}
        </div>
    }
}

/// How the form names a field, to find it.
fn field_name(field: Field) -> String {
    match field {
        Field::Relationship(i) => format!("relationship {i}"),
        Field::Obligation(i) => format!("obligation {i}"),
        Field::Terminal => field_name(Field::Obligations),
        f => format!("{f:?}").to_lowercase(),
    }
}

/// The problems of some fields, each with the rule that it breaches.
#[component]
fn Problems(
    e: Editing,
    fields: Vec<Field>,
    #[prop(optional)] reveal: Option<RwSignal<Option<(usize, usize)>>>,
    /// Whether the user is at the field, and needs no words about it yet.
    #[prop(optional, into)]
    busy: Signal<bool>,
) -> impl IntoView {
    let store = store();
    let found = Memo::new(move |_| {
        // What a new artifact lacks is no problem before the user starts it.
        if e.was.with(|w| w.key.is_empty()) && !e.changed() {
            return Vec::new();
        }
        e.checked.with(|c| {
            let all = c.iter().flat_map(|c| &c.problems);
            all.filter(|p| fields.contains(&p.field) && p.severity != Severity::Open).cloned().collect::<Vec<_>>()
        })
    });
    view! {
        {move || {
            (found.with(|f| !f.is_empty()) && !busy.get())
                .then(|| {
                    view! {
                        <ul class="problems-here">
                            {found.get().into_iter().map(|p| problem(store, p, reveal)).collect_view()}
                        </ul>
                    }
                })
        }}
    }
}

fn problem(store: Store, p: Problem, reveal: Option<RwSignal<Option<(usize, usize)>>>) -> impl IntoView {
    let rule = match p.severity {
        Severity::Error => "It cannot be saved like this.".to_string(),
        _ if p.summary.is_empty() => String::new(),
        _ => format!("{} ({})", p.summary, p.rule),
    };
    let grave = p.severity == Severity::Error;
    view! {
        <li class:error=grave>
            <MarkIcon mark=Mark::Breach />
            {match (p.span, reveal) {
                (Some(span), Some(reveal)) => {
                    view! {
                        <button
                            type="button"
                            class="grow plain"
                            title="Show it in the text"
                            on:click=move |_| reveal.set(Some(span))
                        >
                            {phrase(&p.message)}
                            <span class="passage">{phrase(&rule)}</span>
                        </button>
                    }
                        .into_any()
                }
                _ => {
                    view! {
                        <div class="grow">
                            {message(store, &store.now(), &p.message)} <span class="passage">{phrase(&rule)}</span>
                            {difference(&p)}
                        </div>
                    }
                        .into_any()
                }
            }}
        </li>
    }
}

/// The problems that the edit brings in through other artifacts
/// (FRE-EDIT.BREACHWIDE-01).
#[component]
fn Elsewhere(e: Editing) -> impl IntoView {
    let store = store();
    let found = Memo::new(move |_| e.checked.with(|c| c.as_ref().map(|c| c.elsewhere.clone()).unwrap_or_default()));
    view! {
        {move || {
            found
                .with(|f| !f.is_empty())
                .then(|| {
                    let ix = store.index.get();
                    view! {
                        <section>
                            <h3>"What it brings elsewhere"</h3>
                            <ul class="problems-here">
                                {found
                                    .get()
                                    .into_iter()
                                    .map(|p| {
                                        let mark = if p.severity == Severity::Open {
                                            Mark::Unmet
                                        } else {
                                            Mark::Breach
                                        };
                                        view! {
                                            <li>
                                                <MarkIcon mark />
                                                <div class="grow">
                                                    {spot(store, &ix, &p)}
                                                    <span class="passage">{message(store, &ix, &p.message)}</span>
                                                </div>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        </section>
                    }
                })
        }}
    }
}

#[component]
fn Relationships(e: Editing) -> impl IntoView {
    let store = store();
    let kinds = Signal::derive(move || {
        store.index.with(|ix| ix.spec.kinds.iter().map(|k| (k.name.clone(), k.outgoing.clone())).collect::<Vec<_>>())
    });
    let many = Memo::new(move |_| e.draft.with(|d| d.relationships.len()));
    // The one just added, which takes the keys.
    let fresh = StoredValue::new(None::<usize>);
    let add = move |_| {
        let ix = store.now();
        e.draft.update(|d| {
            fresh.set_value(Some(d.relationships.len()));
            let kind = d.relationships.last().map(|l| l.kind.clone()).or_else(|| starts::usual_kind(&ix, &d.prefix));
            d.relationships.push(Link {
                kind: kind.unwrap_or_else(|| ix.spec.kinds.first().map(|k| k.name.clone()).unwrap_or_default()),
                ..Default::default()
            });
        });
    };
    let row = move |i: usize| {
        let picking = Picking { shown: e.shown.get_untracked(), field: Field::Relationship(i) };
        let open = RwSignal::new(fresh.get_value() == Some(i));
        fresh.set_value(None);
        let mine = picking.clone();
        let busy = Signal::derive(move || open.get() || store.picking.with(|p| p.as_ref() == Some(&mine)));
        let order = Callback::new(move |found: Vec<usize>| {
            let ix = store.now();
            e.draft.with_untracked(|d| {
                let kind = d.relationships.get(i).map(|l| l.kind.as_str()).unwrap_or_default();
                // Neither itself nor what it is related to like this already.
                let held = |key: &String| {
                    d.key.as_ref() == Some(key)
                        || d.relationships.iter().enumerate().any(|(j, l)| j != i && l.kind == kind && l.to == *key)
                };
                let found = found.into_iter().filter(|&a| !held(&ix.artifact(a).key)).collect();
                starts::likely(&ix, &d.prefix, kind, starts::domain(&d.subid), found)
            })
        });
        view! {
            <div class="link-row" data-field=field_name(Field::Relationship(i))>
                <Choice
                    id=""
                    value=Signal::derive(move || {
                        e.draft.with(|d| d.relationships.get(i).map(|l| l.kind.clone()).unwrap_or_default())
                    })
                    among=kinds
                    set=Callback::new(move |v| {
                        e.draft
                            .update(|d| {
                                if let Some(l) = d.relationships.get_mut(i) {
                                    l.kind = v;
                                }
                            })
                    })
                />
                <ArtifactField
                    label="The artifact that it points at"
                    value=Signal::derive(move || {
                        e.draft.with(|d| d.relationships.get(i).map(|l| l.id.clone()).unwrap_or_default())
                    })
                    set=Callback::new(move |(id, key)| {
                        e.draft
                            .update(|d| {
                                if let Some(l) = d.relationships.get_mut(i) {
                                    (l.id, l.to) = (id, key);
                                }
                            })
                    })
                    picking
                    open
                    order
                />
                <button
                    type="button"
                    class="tool"
                    title="Remove"
                    on:click=move |_| {
                        store.picking.set(None);
                        e.draft
                            .update(|d| {
                                d.relationships.remove(i);
                            })
                    }
                >
                    <Icon name="close" />
                </button>
            </div>
            <Problems e fields=vec![Field::Relationship(i)] busy />
        }
    };
    view! {
        <section data-field=field_name(Field::Relationships)>
            <h3>"Relationships"</h3>
            {move || {
                (many.get() == 0)
                    .then(|| {
                        view! {
                            <p class="note">
                                "None yet. An artifact points at what it derives from, refines, satisfies or verifies."
                            </p>
                        }
                    })
            }}
            <For each=move || 0..many.get() key=|i| *i children=row />
            <Problems e fields=vec![Field::Relationships] />
            <button type="button" class="button" on:click=add>
                <Icon name="plus" />
                "Add a relationship"
            </button>
        </section>
    }
}

#[component]
fn Obligations(e: Editing) -> impl IntoView {
    let store = store();
    let kinds = Signal::derive(move || {
        store.index.with(|ix| ix.spec.kinds.iter().map(|k| (k.name.clone(), k.incoming.clone())).collect::<Vec<_>>())
    });
    let targets = Signal::derive(move || {
        store.index.with(|ix| {
            let mut out: Vec<(String, String)> =
                ix.spec.types.iter().map(|t| (t.prefix.clone(), format!("any {} ({})", t.prefix, t.name))).collect();
            out.push(("*".to_string(), "one artifact, by its name".to_string()));
            out
        })
    });
    let many = Memo::new(move |_| e.draft.with(|d| d.obligations.len()));
    let of = move |i: usize| e.draft.with(|d| d.obligations.get(i).cloned().unwrap_or_default());
    let change = move |i: usize, f: &dyn Fn(&mut DraftObligation)| {
        e.draft.update(|d| {
            if let Some(o) = d.obligations.get_mut(i) {
                f(o);
            }
        });
    };
    let unmet = move |i: usize| {
        e.checked.with(|c| {
            c.as_ref().is_some_and(|c| {
                c.problems.iter().any(|p| p.field == Field::Obligation(i) && p.rule == "coverage.unmet")
            })
        })
    };
    let row = move |i: usize| {
        let picking = Picking { shown: e.shown.get_untracked(), field: Field::Obligation(i) };
        let named = Memo::new(move |_| !of(i).of_type);
        view! {
            <div class="link-row" data-field=field_name(Field::Obligation(i))>
                <Choice
                    id=""
                    value=Signal::derive(move || of(i).kind)
                    among=kinds
                    set=Callback::new(move |v: String| change(i, &|o| o.kind = v.clone()))
                />
                <Choice
                    id=""
                    value=Signal::derive(move || {
                        let o = of(i);
                        if o.of_type { o.target } else { "*".to_string() }
                    })
                    among=targets
                    set=Callback::new(move |v: String| change(
                        i,
                        &|o| {
                            o.of_type = v != "*";
                            o.target = if o.of_type { v.clone() } else { String::new() };
                        },
                    ))
                />
                <span class="state">
                    {move || {
                        if unmet(i) {
                            view! { <MarkIcon mark=Mark::Unmet word=true /> }.into_any()
                        } else {
                            view! {
                                <span class="mark good">
                                    <Icon name="check" />
                                    <span>"met"</span>
                                </span>
                            }
                                .into_any()
                        }
                    }}
                </span>
                <button
                    type="button"
                    class="tool"
                    title="Remove"
                    on:click=move |_| {
                        store.picking.set(None);
                        e.draft
                            .update(|d| {
                                d.obligations.remove(i);
                            })
                    }
                >
                    <Icon name="close" />
                </button>
            </div>
            <Show when=move || named.get()>
                <div class="link-row under">
                    <ArtifactField
                        label="The artifact that would meet it"
                        value=Signal::derive(move || of(i).target)
                        set=Callback::new(move |(id, _): (String, String)| change(i, &|o| o.target = id.clone()))
                        picking=picking.clone()
                        ahead=true
                    />
                </div>
                <div class="link-row under">
                    <WordsField
                        value=Signal::derive(move || of(i).note)
                        set=Callback::new(move |w: Words| change(i, &|o| o.note = w.clone()))
                        long=true
                        hint="What it should say"
                    />
                </div>
            </Show>
            <Problems e fields=vec![Field::Obligation(i)] />
        }
    };
    let terminal = Memo::new(move |_| e.draft.with(|d| d.terminal.is_some()));
    view! {
        <section data-field=field_name(Field::Obligations)>
            <h3>"Coverage"</h3>
            {move || {
                (many.get() == 0 && !terminal.get())
                    .then(|| {
                        view! {
                            <p class="note">
                                "Nothing yet. Say what must refine, satisfy or verify it, or that it needs nothing further."
                            </p>
                        }
                    })
            }}
            <For each=move || 0..many.get() key=|i| *i children=row />
            <div class="line">
                <button
                    type="button"
                    class="button"
                    on:click=move |_| {
                        e.draft
                            .update(|d| {
                                d.obligations
                                    .push(DraftObligation {
                                        kind: "verify".to_string(),
                                        target: store
                                            .now()
                                            .spec
                                            .types
                                            .iter()
                                            .find(|t| t.terminal)
                                            .map(|t| t.prefix.clone())
                                            .unwrap_or_default(),
                                        of_type: true,
                                        note: Words::default(),
                                    })
                            })
                    }
                >
                    <Icon name="plus" />
                    "Add an obligation"
                </button>
                <label class="check">
                    <input
                        type="checkbox"
                        prop:checked=move || terminal.get()
                        on:change=move |ev| {
                            e.draft.update(|d| d.terminal = event_target_checked(&ev).then(Words::default))
                        }
                    />
                    "It needs nothing further"
                </label>
            </div>
            <Show when=move || terminal.get()>
                <div class="link-row under">
                    <WordsField
                        value=Signal::derive(move || e.draft.with(|d| d.terminal.clone().unwrap_or_default()))
                        set=Callback::new(move |w| e.draft.update(|d| d.terminal = Some(w)))
                        long=true
                        hint="Why"
                    />
                </div>
            </Show>
            <Problems e fields=vec![Field::Obligations, Field::Terminal] />
        </section>
    }
}

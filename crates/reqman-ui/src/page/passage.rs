//! The form of a text that a section has of its own: one of its passages,
//! beside a preview, or its title.

// IMP-UI.PASSAGE-01: satisfy FDS-EDIT.NARRATIVE-01 partial: step 3, the form of a passage and that of a title; reader.rs shows the controls of step 2, and store.rs follows a retitled section, as step 6 says; the service is in session/narrative.rs of reqman-editor

use super::drawing::Sketched;
use super::editor::{Effects, Elsewhere, Problems, TextPanes, WordsField, keep_checked};
use super::icons::Icon;
use super::phrase;
use super::pins::PinButton;
use super::store::{Editing, store};
use crate::places::Place;
use crate::route::Shown;
use crate::snippets::Around;
use leptos::html;
use leptos::prelude::*;
use reqman_api::{Checked, Field};
use wasm_bindgen::JsCast;

#[component]
pub fn PassageEditor(editing: Editing) -> impl IntoView {
    let store = store();
    let e = editing;
    let shown = e.shown.get_untracked();
    let title = matches!(shown, Shown::Passage(_, None));
    let section = move || e.shown.with(|s| s.section().unwrap_or_default().to_string());
    let reveal = RwSignal::new(None);
    let sketched = Sketched::new(e, reveal);
    keep_checked(e);
    // The diagrams start from the first artifact of the section.
    let around = Signal::derive(move || {
        store.index.with(|ix| {
            let first = ix.section(&section())?.artifacts.first().and_then(|k| ix.get(k))?;
            Some(Around { id: first.id.clone(), own: false, saved: true })
        })
    });
    let form = NodeRef::<html::Div>::new();
    Effect::new(move |before: Option<()>| {
        form.track();
        if before.is_none() && title {
            request_animation_frame(|| {
                if let Some(i) = document().get_element_by_id("section-title") {
                    let _ = i.unchecked_into::<web_sys::HtmlElement>().focus();
                }
            });
        }
    });
    let saves =
        move || e.changed() && !store.saving.get() && e.checked.with(|c| c.as_ref().is_some_and(Checked::saves));
    let held = move || store.index.with(|ix| ix.section(&section()).map(|s| phrase(&s.title)));
    view! {
        <header class="head">
            <div class="line">
                <span class="quiet">{if title { "Title of the section" } else { "Text of the section" }}</span>
                <span class="spacer"></span>
                {Place::of(&shown).map(|place| view! { <PinButton place /> })}
                <button class="button" on:click=move |_| store.close(e)>
                    {move || if e.changed() { "Discard" } else { "Close" }}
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
            <h2>{held}</h2>
        </header>
        <div node_ref=form class="scroll pad form">
            {if title {
                view! {
                    <div class="row-field">
                        <label for="section-title">"Title"</label>
                        <WordsField
                            id="section-title"
                            value=Signal::derive(move || e.draft.with(|d| d.title.clone()))
                            set=Callback::new(move |w| e.draft.update(|d| d.title = w))
                        />
                        <Problems e fields=vec![Field::Title] />
                    </div>
                    <p class="quiet">"The label of the section, and every reference to it, stay as they are."</p>
                }
                    .into_any()
            } else {
                view! { <TextPanes e reveal sketched around start=true /> }.into_any()
            }}
            <Problems e fields=vec![Field::Whole] />
            <Elsewhere e />
        </div>
        <Effects
            e
            is_new=false
            blank=Memo::new(|_| false)
            stopped=Signal::derive(move || sketched.stopped.with(Vec::len))
        />
    }
}

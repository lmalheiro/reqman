//! The pins: the places that the user keeps at hand, in the bar at the top,
//! and the button that pins what the panel displays.

use super::icons::{Icon, Swatch};
use super::store::store;
use crate::places::Place;
use leptos::prelude::*;

/// The pins, in one line that scrolls along. There is none while nothing is
/// pinned.
#[component]
pub fn PinBar() -> impl IntoView {
    let store = store();
    move || {
        let pins = store.pins.get();
        (!pins.is_empty()).then(|| {
            let ix = store.index.get();
            let here = Place::of(&store.shown.get());
            let pins = pins.iter().map(|place| {
                let current = here.as_ref() == Some(place);
                // What the pin says, what its title says, the colour of the
                // artifact's type, and whether the specification lost it.
                let (words, title, swatch, gone) = match place {
                    Place::Artifact(key) => match ix.get(key) {
                        Some(a) => (
                            a.id.clone(),
                            format!("{} {}", a.id, a.title.replace('`', "")),
                            ix.type_at(&a.prefix),
                            false,
                        ),
                        None => (key.clone(), format!("{key} is not in the specification any more"), None, true),
                    },
                    Place::Section(name) => match ix.section(name) {
                        Some(s) => {
                            let title = s.title.replace('`', "");
                            (title.clone(), format!("Section: {title}"), None, false)
                        }
                        None => (
                            name.clone(),
                            format!("The section {name} is not in the specification any more"),
                            None,
                            true,
                        ),
                    },
                };
                let (go, off) = (place.clone(), place.clone());
                let unpin = format!("Unpin {words}");
                view! {
                    <span class="pin" class:gone=gone aria-current=current.then_some("true")>
                        <button class="go" title=title on:click=move |_| store.visit(&go)>
                            {match place {
                                Place::Section(_) => view! { <Icon name="file" /> }.into_any(),
                                Place::Artifact(_) => view! { <Swatch at=swatch /> }.into_any(),
                            }}
                            <span class="cut">{words}</span>
                        </button>
                        <button class="unpin" title=unpin.clone() aria-label=unpin on:click=move |_| store.unpin(&off)>
                            <Icon name="close" />
                        </button>
                    </span>
                }
            });
            view! {
                <nav class="pins" aria-label="Pins">
                    {pins.collect_view()}
                </nav>
            }
        })
    }
}

/// Pins what the panel displays, or unpins it.
#[component]
pub fn PinButton(place: Place) -> impl IntoView {
    let store = store();
    let place = StoredValue::new(place);
    let pinned = Memo::new(move |_| store.pins.with(|p| place.with_value(|pl| p.holds(pl))));
    view! {
        <button
            class="tool"
            title=move || if pinned.get() { "Unpin (P)" } else { "Pin to the bar at the top (P)" }
            aria-pressed=move || pinned.get().to_string()
            on:click=move |_| store.toggle_pin(place.get_value())
        >
            <Icon name="pin" />
        </button>
    }
}

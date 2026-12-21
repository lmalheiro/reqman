//! Questions that the page asks over everything else, and the notices that
//! say what happened.

use super::icons::{Icon, MarkIcon};
use super::outline::PlaceFields;
use super::store::{Dialog, store};
use super::{count, phrase};
use crate::marks::Mark;
use leptos::html;
use leptos::prelude::*;
use reqman_api::{Draft, Place};

#[component]
pub fn Dialogs() -> impl IntoView {
    let store = store();
    view! { {move || store.dialog.get().map(|d| view! { <Modal dialog=d /> })} }
}

#[component]
fn Modal(dialog: Dialog) -> impl IntoView {
    let store = store();
    let node = NodeRef::<html::Dialog>::new();
    Effect::new(move || {
        if let Some(d) = node.get()
            && !d.open()
        {
            let _ = d.show_modal();
        }
    });
    let close = move || store.dialog.set(None);
    let cancel = move || {
        view! {
            <button class="button" on:click=move |_| close()>
                "Cancel"
            </button>
        }
    };
    let body = match dialog {
        Dialog::Delete(key) => {
            let a = store.now().get(&key).cloned().unwrap_or_default();
            view! {
                <h2>"Delete "{a.id.clone()}"?"</h2>
                <p>{a.title}" goes out of "{a.file}". You can undo it."</p>
                <p class="quiet">
                    "An artifact that others refer to is not deleted: give it the status deprecated instead."
                </p>
                <div class="line end">
                    {cancel()}
                    <button
                        class="button danger"
                        autofocus
                        on:click=move |_| {
                            close();
                            store.delete(&key);
                        }
                    >
                        <Icon name="trash" />
                        "Delete"
                    </button>
                </div>
            }
            .into_any()
        }
        Dialog::Move(key) => {
            let a = store.now().get(&key).cloned().unwrap_or_default();
            let to = RwSignal::new(None::<Place>);
            let moving = key.clone();
            view! {
                <h2>"Move "{a.id.clone()}</h2>
                <p>{phrase(&a.title)}</p>
                <PlaceFields ids=("to-section", "to-place") value=to set=Callback::new(move |p| to.set(p)) moving />
                <p class="quiet">"Its text and its version stay as they are. You can undo it."</p>
                <div class="line end">
                    {cancel()}
                    <button
                        class="button main"
                        disabled=move || to.with(Option::is_none)
                        on:click=move |_| {
                            if let Some(to) = to.get_untracked() {
                                close();
                                store.move_to(&key, to);
                            }
                        }
                    >
                        "Move"
                    </button>
                </div>
            }
            .into_any()
        }
        Dialog::Discard(shown) => {
            let name = untrack(|| store.editing(&shown).map(|e| e.name())).unwrap_or_default();
            view! {
                <h2>"Discard what you changed in "{name}"?"</h2>
                <p>"The files keep what they hold now. What you typed cannot be brought back."</p>
                <div class="line end">
                    <button class="button" autofocus on:click=move |_| close()>
                        "Keep editing"
                    </button>
                    <button
                        class="button danger"
                        on:click=move |_| {
                            close();
                            store.discard(&shown);
                        }
                    >
                        "Discard"
                    </button>
                </div>
            }
            .into_any()
        }
        Dialog::Conflict { shown, message, current } => {
            let (mine, theirs) = (shown.clone(), shown);
            let (kept, taken) = (current.clone(), current.clone());
            view! {
                <h2>"The file changed meanwhile"</h2>
                <p>{phrase(&message)}". This is what it holds now:"</p>
                <div class="current">
                    <p>
                        <b>{current.draft.title.text.clone()}</b>
                    </p>
                    <pre>{current.draft.body.clone()}</pre>
                </div>
                <div class="line end">
                    {cancel()}
                    <button
                        class="button"
                        on:click=move |_| {
                            close();
                            if let Some(e) = untrack(|| store.editing(&theirs)) {
                                e.draft.set(Draft { ..taken.draft.clone() });
                                e.was.set((*taken).clone());
                            }
                        }
                    >
                        "Take the file’s"
                    </button>
                    <button
                        class="button main"
                        on:click=move |_| {
                            close();
                            if let Some(e) = untrack(|| store.editing(&mine)) {
                                e.was.set((*kept).clone());
                                store.save(e);
                            }
                        }
                    >
                        "Save mine over it"
                    </button>
                </div>
            }
            .into_any()
        }
        Dialog::Leave => {
            let n = store.unsaved().len();
            let out = move |keep: bool| {
                close();
                store.leave(keep);
            };
            view! {
                <h2>{format!("Sign out with {}?", count(n, "unsaved edit", "unsaved edits"))}</h2>
                <p>
                    "This browser can keep what you did not save until you sign in here again. If other people use \
                    this browser, discard it."
                </p>
                <div class="line end">
                    {cancel()} <button class="button danger" on:click=move |_| out(false)>
                        "Discard and sign out"
                    </button> <button class="button main" autofocus on:click=move |_| out(true)>
                        "Keep and sign out"
                    </button>
                </div>
            }
            .into_any()
        }
        Dialog::Keys => {
            // Whether an entry is about an edit, and what it says.
            let writes = store.now().writes();
            let keys = [
                (false, "Ctrl K  /", "Search; Enter goes to the next match"),
                (false, "← → ↑ ↓", "Move along the graph, once it is clicked"),
                (false, "F", "Centre the graph on the artifact that is open"),
                (false, "P", "Pin what is open to the bar at the top, or unpin it"),
                (true, "E", "Edit it"),
                (true, "Ctrl S", "Save"),
                (true, "N", "New artifact, in the section that is open if one is"),
                (true, "M", "Move the artifact that is open to another place in the document"),
                (false, "[  ]", "The artifact before or after, in the document"),
                (false, "+  −  0", "Zoom the graph or a drawing, or fit it to the window"),
                (false, "Esc", "Close what is open"),
                (
                    false,
                    "Alt ←  Alt →",
                    "Back and forward through the views, as in any page; the arrows at the top go from artifact to section",
                ),
            ];
            let mouse = [
                (false, "Click", "Open an artifact, a domain, or the link between two domains"),
                (false, "Double click", "Centre the graph on an artifact"),
                (false, "Right click", "What can be done with an artifact"),
                (true, "Drag the knob", "Draw a relationship, from the left side of a card to another card"),
                (false, "Drag  Wheel", "Move the graph, and zoom it"),
            ];
            let outline = [
                (true, "Drag", "Move an artifact to another section, or between two others"),
                (true, "+", "New artifact in a section or a chapter"),
            ];
            let drawings = [
                (false, "Click", "Open it large"),
                (true, "Click", "While you edit, go to the line that draws what you click"),
                (false, "Drag  Wheel", "Move it, and zoom it"),
            ];
            let list = |entries: &[(bool, &'static str, &'static str)]| {
                let entry = |&(_, how, what): &(bool, &'static str, &'static str)| {
                    let how = how
                        .split("  ")
                        .map(|k| {
                            view! {
                                <kbd>{k}</kbd>
                                " "
                            }
                        })
                        .collect_view();
                    view! {
                        <dt>{how}</dt>
                        <dd>{what}</dd>
                    }
                };
                let offered = entries.iter().filter(|(edits, ..)| writes || !edits);
                view! { <dl class="keys">{offered.map(entry).collect_view()}</dl> }
            };
            view! {
                <h2>"Keys and mouse"</h2>
                {list(&keys)}
                <h3>"On the graph"</h3>
                {list(&mouse)}
                {writes
                    .then(|| {
                        view! {
                            <h3>"In the document's outline"</h3>
                            {list(&outline)}
                        }
                    })}
                <h3>"On a drawing"</h3>
                {list(&drawings)}
                <div class="line end">
                    <button class="button main" autofocus on:click=move |_| close()>
                        "Close"
                    </button>
                </div>
            }
            .into_any()
        }
    };
    view! {
        <dialog
            node_ref=node
            class="modal"
            on:close=move |_| close()
            on:click=move |e| {
                let on_backdrop = node
                    .get_untracked()
                    .is_some_and(|d| {
                        let own: &web_sys::EventTarget = &d;
                        e.target().as_ref() == Some(own)
                    });
                if on_backdrop {
                    close()
                }
            }
        >
            <div class="sheet-body">{body}</div>
        </dialog>
    }
}

#[component]
pub fn Notices() -> impl IntoView {
    let store = store();
    view! {
        <div class="notices" role="status">
            <For
                each=move || store.notices.get()
                key=|n| (n.id, n.undo)
                children=move |n| {
                    let id = n.id;
                    view! {
                        <div class="notice" class:bad=n.bad>
                            {if n.bad {
                                view! { <MarkIcon mark=Mark::Breach /> }.into_any()
                            } else {
                                view! { <Icon name="check" /> }.into_any()
                            }}
                            <span class="grow">{phrase(&n.text)}</span>
                            {n
                                .undo
                                .then(|| {
                                    view! {
                                        <button
                                            class="link"
                                            on:click=move |_| {
                                                store.dismiss(id);
                                                store.step_back(false);
                                            }
                                        >
                                            "Undo"
                                        </button>
                                    }
                                })}
                            <button class="tool" title="Dismiss" on:click=move |_| store.dismiss(id)>
                                <Icon name="close" />
                            </button>
                        </div>
                    }
                }
            />
        </div>
    }
}

//! The editor of an artifact's body: CodeMirror, which `codemirror/index.js`
//! wraps, with buttons for what a body may hold.

// IMP-UI.BODY-01: satisfy ADR-EDIT.EDITOR-02 partial: forms for the attributes, the relationships and the obligations, and the body's LaTeX in CodeMirror beside its preview; the checks run in the editor's local server, not yet in the page
// IMP-UI.INSERT-01: satisfy FDS-EDIT.INSERT-01 partial: steps 1, 3 and 4, the menu of diagrams, its keys, and the insertion as one change; snippets.rs holds the texts, and overview.rs of reqman-editor draws what step 5 asks for

use super::close_menus;
use super::icons::Icon;
use super::store::{Editing, store};
use crate::snippets::{Around, Snippet};
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(raw_module = "./codemirror.js")]
extern "C" {
    type TextEditor;

    #[wasm_bindgen(constructor)]
    fn new(
        parent: &web_sys::HtmlElement,
        text: &str,
        label: &str,
        changed: &Closure<dyn FnMut(String)>,
        moved: &Closure<dyn FnMut(u32)>,
        offer: &Closure<dyn FnMut(String) -> js_sys::Array>,
    ) -> TextEditor;

    #[wasm_bindgen(method, js_name = setText)]
    fn set_text(this: &TextEditor, text: &str);
    #[wasm_bindgen(method, js_name = setProblems)]
    fn set_problems(this: &TextEditor, list: js_sys::Array);
    #[wasm_bindgen(method)]
    fn wrap(this: &TextEditor, before: &str, after: &str);
    #[wasm_bindgen(method)]
    fn list(this: &TextEditor, environment: &str);
    #[wasm_bindgen(method)]
    fn block(this: &TextEditor, text: &str, select: &str);
    #[wasm_bindgen(method)]
    fn refer(this: &TextEditor);
    #[wasm_bindgen(method)]
    fn show(this: &TextEditor, from: usize, to: usize);
    #[wasm_bindgen(method)]
    fn focus(this: &TextEditor);
    #[wasm_bindgen(method)]
    fn destroy(this: &TextEditor);
}

/// The editor, with the functions that it calls, which live as long.
struct Running {
    editor: TextEditor,
    _changed: Closure<dyn FnMut(String)>,
    _moved: Closure<dyn FnMut(u32)>,
    _offer: Closure<dyn FnMut(String) -> js_sys::Array>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.editor.destroy();
    }
}

/// A passage of the body with something wrong, whether that keeps it from
/// being saved, and what it is.
pub type Passage = (usize, usize, bool, String);

/// How many artifacts the editor offers for a reference at a time.
const OFFERED: usize = 30;

#[component]
pub fn BodyEditor(
    editing: Editing,
    #[prop(into)] problems: Signal<Vec<Passage>>,
    /// A passage to show and select.
    reveal: RwSignal<Option<(usize, usize)>>,
    /// The line that the cursor is in, counted from 1, as long as the user is
    /// at the text.
    cursor: RwSignal<Option<u32>>,
    /// The artifact that the diagrams start from, if there is one.
    #[prop(into)]
    around: Signal<Option<Around>>,
    /// Whether the user starts typing here.
    start: bool,
    /// More of the toolbar.
    children: Children,
) -> impl IntoView {
    let store = store();
    let parent = NodeRef::<html::Div>::new();
    let running: StoredValue<Option<Running>, LocalStorage> = StoredValue::new_local(None);
    let with = move |f: &dyn Fn(&TextEditor)| {
        running.try_with_value(|r| {
            if let Some(r) = r {
                f(&r.editor);
            }
        });
    };
    Effect::new(move || {
        let Some(div) = parent.get() else { return };
        let changed = Closure::<dyn FnMut(String)>::new(move |text: String| {
            // At once, since the lines that were checked are others now.
            editing.stale.set(true);
            editing.draft.update(|d| d.body = text);
        });
        let moved = Closure::<dyn FnMut(u32)>::new(move |line: u32| {
            if cursor.with_untracked(|c| *c != Some(line)) {
                cursor.set(Some(line));
            }
        });
        let offer = Closure::<dyn FnMut(String) -> js_sys::Array>::new(move |text: String| {
            let ix = store.now();
            ix.offer(&text)
                .into_iter()
                .take(OFFERED)
                .map(|i| {
                    let a = ix.artifact(i);
                    let detail = format!("{} · {}", a.prefix, a.status);
                    js_sys::Array::of3(&a.id.as_str().into(), &a.title.as_str().into(), &detail.into())
                })
                .collect()
        });
        let editor = TextEditor::new(
            &div,
            &editing.draft.with_untracked(|d| d.body.clone()),
            "Text, in LaTeX",
            &changed,
            &moved,
            &offer,
        );
        if start {
            editor.focus();
        }
        running.set_value(Some(Running { editor, _changed: changed, _moved: moved, _offer: offer }));
    });
    on_cleanup(move || {
        running.try_update_value(Option::take);
    });
    let body = Memo::new(move |_| editing.draft.with(|d| d.body.clone()));
    Effect::new(move || body.with(|b| with(&|e| e.set_text(b))));
    Effect::new(move || {
        parent.track();
        let list: js_sys::Array = problems.with(|p| {
            p.iter()
                .flat_map(|(from, to, error, message)| {
                    let grave = if *error { "error" } else { "warning" };
                    [JsValue::from(*from as u32), JsValue::from(*to as u32), grave.into(), message.as_str().into()]
                })
                .collect()
        });
        // Not while the editor is answering a change of its own.
        queue_microtask(move || with(&|e| e.set_problems(list.clone())));
    });
    Effect::new(move || {
        if let Some((from, to)) = reveal.get() {
            with(&|e| e.show(from, to));
            reveal.set(None);
        }
    });
    let button = move |icon: &'static str, title: &'static str, run: fn(&TextEditor)| {
        view! {
            <button type="button" class="tool" title=title on:click=move |_| with(&|e| run(e))>
                <Icon name=icon />
            </button>
        }
    };
    let hindrance =
        move |s: Snippet| store.index.with(|ix| around.with(|a| s.hindrance(&ix.spec.packages, a.as_ref())));
    let insert = move |s: Snippet| {
        close_menus(store, None);
        if let Some(why) = untrack(|| hindrance(s)) {
            return store.notify(&why);
        }
        if let Some(i) = around.with_untracked(|a| s.insert(a.as_ref())) {
            with(&|e| e.block(&i.text, &i.select));
        }
    };
    let key = move |e: ev::KeyboardEvent| {
        let held = e.alt_key() && e.shift_key() && !e.ctrl_key() && !e.meta_key();
        if let Some(s) = held.then(|| Snippet::of_code(&e.code())).flatten() {
            e.prevent_default();
            e.stop_propagation();
            insert(s);
        }
    };
    let diagram = move |s: Snippet| {
        view! {
            <button class="choice" type="button" disabled=move || hindrance(s).is_some() on:click=move |_| insert(s)>
                <span class="grow">
                    <span class="title">{s.name()}</span>
                    <span class="second">{move || hindrance(s).unwrap_or_else(|| s.shows().to_string())}</span>
                </span>
                <kbd>{format!("Alt Shift {}", s.letter())}</kbd>
            </button>
        }
    };
    view! {
        <div class="body-editor" on:keydown:capture=key>
            <div class="bar" role="toolbar" aria-label="Text">
                <button
                    type="button"
                    class="tool letter"
                    title="Bold"
                    on:click=move |_| with(&|e| e.wrap("\\textbf{", "}"))
                >
                    <b>"B"</b>
                </button>
                <button
                    type="button"
                    class="tool letter"
                    title="Emphasis"
                    on:click=move |_| with(&|e| e.wrap("\\emph{", "}"))
                >
                    <i>"I"</i>
                </button>
                {button("code", "Monospaced text", |e| e.wrap("\\texttt{", "}"))}
                {button("list", "List", |e| e.list("itemize"))}
                {button("numbers", "Numbered list", |e| e.list("enumerate"))}
                <button
                    type="button"
                    class="tool wide"
                    title="Refer to an artifact (@)"
                    on:click=move |_| with(&|e| e.refer())
                >
                    <Icon name="link" />
                    "Reference"
                </button>
                <details class="menu diagrams">
                    <summary class="tool wide" title="Insert a diagram">
                        <Icon name="picture" />
                        "Diagram"
                        <Icon name="down" />
                    </summary>
                    <div class="sheet">{Snippet::ALL.map(diagram).collect_view()}</div>
                </details>
                <span class="spacer"></span>
                {children()}
                <span class="quiet">"LaTeX"</span>
            </div>
            <div node_ref=parent class="code"></div>
        </div>
    }
}

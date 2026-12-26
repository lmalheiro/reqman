//! Small drawings: the page's icons, the shapes of marks and the colours of
//! types.

use super::draw::COLOURS;
use crate::marks::{Mark, Tone};
use leptos::prelude::*;

/// An icon on a grid of 16 by 16, drawn with lines in the colour of the text
/// around it.
#[component]
pub fn Icon(name: &'static str) -> impl IntoView {
    let path = match name {
        "search" => "M7 2.5a4.5 4.5 0 1 0 0 9a4.5 4.5 0 1 0 0-9M10.3 10.3L14 14",
        "undo" => "M6 3L2.5 6.5L6 10M2.5 6.5H10a3.5 3.5 0 0 1 0 7H7",
        "redo" => "M10 3l3.5 3.5L10 10M13.5 6.5H6a3.5 3.5 0 0 0 0 7h3",
        "plus" => "M8 3v10M3 8h10",
        "move" => "M8 2v12M5.5 4.5 8 2l2.5 2.5M5.5 11.5 8 14l2.5-2.5M2.5 8h3M10.5 8h3",
        "minus" => "M3 8h10",
        "close" => "M4 4l8 8M12 4l-8 8",
        "edit" => "M10.5 3.2l2.3 2.3L5.6 12.7L2.8 13.2L3.3 10.4ZM9 4.7l2.3 2.3",
        "trash" => "M3 4.5h10M6.5 4.5V3h3v1.5M4.3 4.5l.6 8.5h6.2l.6-8.5M6.8 7v3.8M9.2 7v3.8",
        "target" => "M8 3.5a4.5 4.5 0 1 0 0 9a4.5 4.5 0 1 0 0-9M8 1v4M8 11v4M1 8h4M11 8h4",
        "down" => "M4.5 6.5L8 10l3.5-3.5",
        "up" => "M4.5 9.5L8 6l3.5 3.5",
        "right" => "M3 8h10M9.5 4.5L13 8l-3.5 3.5",
        "left" => "M13 8H3M6.5 4.5L3 8l3.5 3.5",
        "both" => "M2.5 8h11M5.5 5l-3 3l3 3M10.5 5l3 3l-3 3",
        "chevron" => "M6 4l4 4l-4 4",
        "table" => "M2.5 3.5h11v9h-11ZM2.5 6.5h11M2.5 9.5h11M6.2 3.5v9",
        "sun" => {
            "M8 5.2a2.8 2.8 0 1 0 0 5.6a2.8 2.8 0 1 0 0-5.6M8 1.5v1.4M8 13.1v1.4M1.5 8h1.4M13.1 8h1.4M3.4 3.4l1 1M11.6 11.6l1 1M3.4 12.6l1-1M11.6 4.4l1-1"
        }
        "moon" => "M13 9.6A5.4 5.4 0 0 1 6.4 3A5.4 5.4 0 1 0 13 9.6Z",
        "help" => "M8 2a6 6 0 1 0 0 12a6 6 0 1 0 0-12M6.1 6.3a1.9 1.9 0 1 1 2.8 1.7c-.6.3-.9.7-.9 1.4M8 11.4h.01",
        "keys" => "M2 4.5h12v7H2ZM4.5 7h.01M7 7h.01M9.5 7h.01M11.7 7h.01M5 9.3h6",
        "reload" => "M13 8a5 5 0 1 1-1.6-3.7M13 2.2v2.9h-2.9",
        "file" => "M4 2h5l3 3v9H4ZM9 2v3h3",
        "folder" => "M2 4.5V12.5h12V6H7.5L6 4.5Z",
        "run" => "M5 3l8 5l-8 5Z",
        "stop" => "M4.5 4.5h7v7h-7Z",
        "agent" => "M3 5.5h10v7H3ZM8 5.5V3M6 8.2v1M10 8.2v1M1.5 8v2M14.5 8v2",
        "download" => "M8 2v8M4.8 7L8 10.2L11.2 7M3 13.5h10",
        "code" => "M5.5 4.5L2 8l3.5 3.5M10.5 4.5L14 8l-3.5 3.5",
        "link" => {
            "M6.8 9.2a2.5 2.5 0 0 0 3.5 0l2.2-2.2a2.5 2.5 0 0 0-3.5-3.5l-.8.8M9.2 6.8a2.5 2.5 0 0 0-3.5 0L3.5 9a2.5 2.5 0 0 0 3.5 3.5l.8-.8"
        }
        "list" => "M6 4h7.5M6 8h7.5M6 12h7.5M2.8 4h.01M2.8 8h.01M2.8 12h.01",
        "numbers" => "M6.5 4h7M6.5 8h7M6.5 12h7M2.3 3l1-.5V6M2.2 9.7c.3-.9 1.9-.8 1.8.2c0 .7-1.2 1.1-1.8 2.1H4",
        "check" => "M3.5 8.5l3 3l6-7",
        "filter" => "M2.5 4h11M4.5 8h7M6.5 12h3",
        "picture" => "M2.5 3h11v10h-11ZM5 5.5h2.5v2H5ZM8.5 8.5H11v2H8.5ZM6.2 7.5v2h2.3",
        "user" => "M8 2.3a2.8 2.8 0 1 0 0 5.6a2.8 2.8 0 1 0 0-5.6M2.6 13.6c.5-2.5 2.5-3.9 5.4-3.9s4.9 1.4 5.4 3.9",
        "leave" => "M6.5 2.5h-4v11h4M6.5 8h7M10.5 5l3 3l-3 3",
        "copy" => "M5.5 5.5h8v8h-8ZM5.5 10.5h-3v-8h8v3",
        "pin" => "M5.5 2.5h5M6.5 2.5v4L4.5 9.5h7L9.5 6.5v-4M8 9.5v4",
        "branch" => {
            "M5 2a1.5 1.5 0 1 0 0 3a1.5 1.5 0 1 0 0-3M5 11a1.5 1.5 0 1 0 0 3a1.5 1.5 0 1 0 0-3M11 3a1.5 1.5 0 1 0 0 3a1.5 1.5 0 1 0 0-3M5 5v6M11 6c0 3-6 2.5-6 5"
        }
        _ => "",
    };
    view! {
        <svg class="icon" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
            <path d=path />
        </svg>
    }
}

/// The shape of a mark, with its word beside it or as its title.
#[component]
pub fn MarkIcon(mark: Mark, #[prop(optional)] word: bool) -> impl IntoView {
    let tone = match mark.tone() {
        Tone::Critical => "critical",
        Tone::Serious => "serious",
        Tone::Warning => "warning",
        Tone::Good => "good",
        Tone::Plain => "plain",
    };
    let (whole, lines) = match mark {
        Mark::Breach => ("M6 1.5L11 10.5H1Z", ""),
        Mark::Affected => ("M6 1L11 6L6 11L1 6Z", ""),
        Mark::New => ("", "M6 1.5v9M1.5 6h9"),
        Mark::Conflict => ("", "M2.5 2.5l7 7M9.5 2.5l-7 7"),
        Mark::Altered => ("M6 2a4 4 0 1 0 0 8a4 4 0 1 0 0-8", ""),
        Mark::Edited => ("M6 2a4 4 0 0 0 0 8Z", "M6 2a4 4 0 1 0 0 8a4 4 0 1 0 0-8"),
        Mark::Unmet => ("", "M6 2a4 4 0 1 0 0 8a4 4 0 1 0 0-8"),
        Mark::Status(_) => ("", ""),
    };
    let said = mark.word().to_string();
    let title = format!("{said}. {}", mark.meaning());
    view! {
        <span class=format!("mark {tone}") title=title>
            {(!mark.shape().is_empty())
                .then(|| {
                    view! {
                        <svg viewBox="0 0 12 12" width="11" height="11" aria-hidden="true">
                            <path class="whole" d=whole />
                            <path class="lines" d=lines />
                        </svg>
                    }
                })}
            {if word {
                view! { <span>{said}</span> }.into_any()
            } else {
                view! { <span class="sr">{said}</span> }.into_any()
            }}
        </span>
    }
}

/// The colour of a type, by the position of its declaration.
#[component]
pub fn Swatch(at: Option<usize>) -> impl IntoView {
    view! { <i class=format!("swatch t{}", at.unwrap_or(COLOURS).min(COLOURS))></i> }
}

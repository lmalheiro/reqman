//! The keys and the gestures of the page, as its list of them and its help
//! name them.

// IMP-UI.KEYS-01: satisfy SDS-VIEW.WORKSPACE-06 partial: the list of the keys and the gestures; page/mod.rs and page/body.rs answer them, and page/dialogs.rs shows the list

/// A key or a gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Way {
    /// Whether it is for an edit, which a reader is not offered.
    pub edits: bool,
    /// The keys, or the gesture. Two spaces part one from another that does
    /// the same or the opposite.
    pub how: &'static str,
    pub what: &'static str,
}

/// The ways of one part of the page.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    /// Empty for the keys that work anywhere.
    pub title: &'static str,
    pub ways: &'static [Way],
}

const fn all(how: &'static str, what: &'static str) -> Way {
    Way { edits: false, how, what }
}

const fn author(how: &'static str, what: &'static str) -> Way {
    Way { edits: true, how, what }
}

pub const GROUPS: [Group; 5] = [
    Group {
        title: "",
        ways: &[
            all("Ctrl K  /", "Search; Enter goes to the next match"),
            all("← → ↑ ↓", "Move along the graph, once it is clicked"),
            all("F", "Centre the graph on the artifact that is open"),
            all("P", "Pin what is open to the bar at the top, or unpin it"),
            author("E", "Edit what is open"),
            author("Ctrl S", "Save"),
            author("N", "New artifact, in the section that is open if one is"),
            author("M", "Move the artifact that is open to another place in the document"),
            all("[  ]", "The artifact before or after, in the document"),
            all("+  −  0", "Zoom the graph or a drawing, or fit it to the window"),
            all("Esc", "Close what is open"),
            all(
                "Alt ←  Alt →",
                "Back and forward through the views, as in any page; the arrows at the top go from artifact to section",
            ),
            all("F1", "Open the help"),
            all("?", "List the keys"),
        ],
    },
    Group {
        title: "In the text of an edit",
        ways: &[
            author("@", "Refer to an artifact"),
            author("Alt Shift L", "Insert a local diagram"),
            author("Alt Shift D", "Insert the diagram of the domain"),
            author("Alt Shift C", "Insert a class diagram"),
            author("Alt Shift P", "Insert a package diagram"),
            author("Alt Shift S", "Insert a sequence diagram"),
        ],
    },
    Group {
        title: "On the graph",
        ways: &[
            all("Click", "Open an artifact, a domain, or the link between two domains"),
            all("Double click", "Centre the graph on an artifact"),
            all("Right click", "What can be done with an artifact"),
            author("Drag the knob", "Draw a relationship, from the left side of a card to another card"),
            all("Drag  Wheel", "Move the graph, and zoom it"),
        ],
    },
    Group {
        title: "In the document's outline",
        ways: &[
            author("Drag", "Move an artifact to another section, or between two others"),
            author("+", "New artifact in a section or a chapter"),
        ],
    },
    Group {
        title: "On a drawing",
        ways: &[
            all("Click", "Open it large"),
            author("Click", "While you edit, go to the line that draws what you click"),
            all("Drag  Wheel", "Move it, and zoom it"),
        ],
    },
];

/// What the menu of an artifact offers of it, wherever it opens.
pub mod choice {
    pub const EDIT: &str = "Edit";
    pub const CENTRE: &str = "Centre the graph on it";
    pub const RELATE: &str = "Relate it to…";
    pub const MOVE: &str = "Move it in the document…";
    pub const COPY: &str = "Copy its identifier";
    pub const ADD: &str = "Add an artifact";
    pub const SIGN_OUT: &str = "Sign out";
    /// Those, and what the menu of the account holds.
    pub const ALL: [&str; 7] = [EDIT, CENTRE, RELATE, MOVE, COPY, ADD, SIGN_OUT];
}

impl Group {
    /// What a user is offered of it.
    pub fn offered(&self, writes: bool) -> impl Iterator<Item = &Way> {
        self.ways.iter().filter(move |w| writes || !w.edits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::{Entry, STOP};
    use crate::snippets::Snippet;

    /// The page of the help on the clients.
    const HELP: &str = include_str!("../../../docs/help/clients.md");

    #[test]
    fn the_list_has_the_key_of_each_insertion() {
        let keys: Vec<&str> = GROUPS[1].ways.iter().map(|w| w.how).collect();
        for s in Snippet::ALL {
            assert!(keys.contains(&format!("Alt Shift {}", s.letter()).as_str()), "{s:?}");
        }
    }

    // IMP-TEST.HELPKEYS-01: satisfy TC-EDIT.HELP-01 partial: step 3, for the keys, the gestures and the menus of the project, of diagrams, of an artifact and of the account
    #[test]
    fn the_help_names_each_key_and_each_entry_of_a_menu() {
        let after = HELP.split_once("## Keys and mouse").unwrap().1.replace("\r\n", "\n");
        let mut parts = after.split("\n\n| Key").skip(1);
        for g in &GROUPS {
            let table = parts.next().unwrap();
            let rows: Vec<&str> = table.lines().skip(2).take_while(|l| l.starts_with('|')).collect();
            let expected = g.ways.iter().map(|w| {
                let keys: Vec<String> = w.how.split("  ").map(|k| format!("`{k}`")).collect();
                format!("| {} | {}. |", keys.join(" "), w.what)
            });
            assert_eq!(rows, expected.collect::<Vec<_>>(), "{}", g.title);
            assert!(HELP.contains(g.title));
        }
        assert_eq!(parts.next(), None);
        let project =
            [Entry::Start, Entry::Open, Entry::Recent(0), Entry::Close, Entry::Build, Entry::Pdf, Entry::Skills];
        let project = project.map(Entry::words).into_iter().chain([STOP]);
        let diagrams = include_str!("../../../docs/help/diagrams.md");
        for words in project.chain(choice::ALL) {
            assert!(HELP.contains(words), "{words}");
        }
        for s in Snippet::ALL {
            let row = format!("| {} | `Alt Shift {}` |", s.name(), s.letter());
            assert!(diagrams.contains(&row), "{row}");
        }
    }

    #[test]
    fn a_reader_is_offered_no_edit() {
        assert!(GROUPS.iter().flat_map(|g| g.offered(false)).all(|w| !w.edits));
        assert_eq!(GROUPS[1].offered(false).count(), 0);
        assert_eq!(GROUPS[1].offered(true).count(), 6);
    }
}

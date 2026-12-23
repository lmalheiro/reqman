//! What stands out about an artifact. Each mark is a shape and a word, so
//! that none rests on its colour alone (FRE-VIEW.NOCOLOUR-01).

// IMP-UI.MARKS-01: satisfy FRE-VIEW.NOCOLOUR-01

use reqman_api::Base;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    /// It breaches a rule.
    Breach,
    /// It has an obligation that nothing meets yet.
    Unmet,
    New,
    /// Its title or its body changed: it has a new version.
    Altered,
    /// Its status, relationships or obligations changed.
    Edited,
    /// It depends on an artifact that changed.
    Affected,
    /// It conflicts with another.
    Conflict,
    /// It has this status.
    Status(String),
}

/// The colour of a mark, by what it asks of its reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Critical,
    Serious,
    Warning,
    Good,
    Plain,
}

impl Mark {
    /// The marks that the graph and the lists show, the most pressing first.
    pub const SHOWN: [Mark; 7] =
        [Mark::Breach, Mark::Conflict, Mark::Affected, Mark::New, Mark::Altered, Mark::Edited, Mark::Unmet];

    pub fn shape(&self) -> &'static str {
        match self {
            Mark::Breach => "▲",
            Mark::Conflict => "✕",
            Mark::Affected => "◆",
            Mark::New => "✚",
            Mark::Altered => "●",
            Mark::Edited => "◐",
            Mark::Unmet => "○",
            Mark::Status(_) => "",
        }
    }

    pub fn word(&self) -> &str {
        match self {
            Mark::Breach => "breach",
            Mark::Conflict => "in conflict",
            Mark::Affected => "affected",
            Mark::New => "new",
            Mark::Altered => "altered",
            Mark::Edited => "edited",
            Mark::Unmet => "uncovered",
            Mark::Status(s) => s,
        }
    }

    /// What the mark says, in a sentence.
    pub fn meaning(&self) -> &'static str {
        match self {
            Mark::Breach => "It breaches a rule of the model.",
            Mark::Conflict => "It conflicts with another artifact.",
            Mark::Affected => "An artifact that it depends on changed, so it may have to follow.",
            Mark::New => "The main line does not hold it yet.",
            Mark::Altered => "Its title or its text changed, so it has a new version.",
            Mark::Edited => "Its status, relationships or obligations changed.",
            Mark::Unmet => "It has a coverage obligation that nothing meets yet.",
            Mark::Status(_) => "",
        }
    }

    pub fn tone(&self) -> Tone {
        match self {
            Mark::Breach => Tone::Critical,
            Mark::Conflict => Tone::Serious,
            Mark::Affected => Tone::Warning,
            Mark::New | Mark::Altered | Mark::Edited => Tone::Good,
            Mark::Unmet | Mark::Status(_) => Tone::Plain,
        }
    }
}

/// What the marks of changes are counted from, in words (FDS-VIEW.CHANGEBASE-01).
#[derive(Clone, Debug, PartialEq)]
pub struct Compared {
    /// For the bar at the top: the work, and what it is compared with, if
    /// anything is.
    pub work: String,
    pub since: Option<String>,
    /// For the sheet under it: a paragraph each, with code in backticks.
    pub said: Vec<String>,
}

// IMP-UI.CHANGEBASE-01: satisfy FDS-VIEW.CHANGEBASE-01 partial: steps 3 and 4, in words; page/navigator.rs shows them
/// The two states that the changes are the differences between, and what the
/// comparison leaves out.
pub fn compared(base: Option<&Base>) -> Compared {
    let commits = |n: usize| if n == 1 { "1 commit".to_string() } else { format!("{n} commits") };
    let Some(b) = base else {
        return Compared {
            work: "Nothing compared".to_string(),
            since: None,
            said: vec![
                "Nothing is compared: the specification is not in a Git repository, or its repository has no \
                 commit yet."
                    .to_string(),
                "No artifact is marked as new or altered, and no edit makes a new version.".to_string(),
            ],
        };
    };
    // At the start of a sentence, and inside one.
    let (work, within) = match &b.branch {
        Some(branch) => (format!("`{branch}`"), format!("`{branch}`")),
        None => (format!("The commit `{}`", b.head), format!("the commit `{}`", b.head)),
    };
    let mut said = vec![
        match &b.line {
            Some(line) => format!("From `{line}` at `{}`, where {within} left it.", b.at),
            None => format!("From the commit checked out, `{}`, since no main line was found.", b.at),
        },
        "To the files of the working copy as they stand, committed or not.".to_string(),
        match (&b.branch, b.ahead) {
            (Some(_), 0) => format!("{work} is at the base."),
            (Some(_), n) => format!("{work} is at `{}`, {} on from the base.", b.head, commits(n)),
            (None, 0) => format!("{work} is checked out, at the base."),
            (None, n) => format!("{work} is checked out, {} on from the base.", commits(n)),
        },
    ];
    if let (Some(line), n @ 1..) = (&b.line, b.behind) {
        said.push(format!("`{line}` holds {} since the base, which the comparison leaves out.", commits(n)));
    }
    said.push(
        "What is new, altered or edited, the versions that edits make, and what may have to follow all come \
         from this comparison."
            .to_string(),
    );
    Compared {
        work: b.branch.clone().unwrap_or_else(|| b.head.clone()),
        since: Some(b.line.clone().unwrap_or_else(|| "the last commit".to_string())),
        said,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // IMP-TEST.CHANGEBASE-01: satisfy TC-VIEW.CHANGEBASE-01 partial: steps 1 to 5, in the words of the page; what the editor finds is in tests/session.rs of reqman-editor
    #[test]
    fn the_page_says_what_it_compares_with_what() {
        let base = |branch: Option<&str>, ahead, behind| Base {
            line: Some("origin/main".to_string()),
            at: "1a2b3c4".to_string(),
            branch: branch.map(String::from),
            head: "5d6e7f8".to_string(),
            ahead,
            behind,
        };
        let on_main = compared(Some(&base(Some("main"), 0, 0)));
        assert_eq!((on_main.work.as_str(), on_main.since.as_deref()), ("main", Some("origin/main")));
        assert_eq!(on_main.said[0], "From `origin/main` at `1a2b3c4`, where `main` left it.");
        assert_eq!(on_main.said[2], "`main` is at the base.");
        assert_eq!(on_main.said.len(), 4, "nothing left out");

        let ahead = compared(Some(&base(Some("work"), 1, 3)));
        assert_eq!(ahead.said[2], "`work` is at `5d6e7f8`, 1 commit on from the base.");
        assert_eq!(ahead.said[3], "`origin/main` holds 3 commits since the base, which the comparison leaves out.");

        let detached = compared(Some(&base(None, 2, 0)));
        assert_eq!(detached.work, "5d6e7f8");
        assert_eq!(detached.said[0], "From `origin/main` at `1a2b3c4`, where the commit `5d6e7f8` left it.");
        assert_eq!(detached.said[2], "The commit `5d6e7f8` is checked out, 2 commits on from the base.");

        let alone = compared(Some(&Base { line: None, ..base(Some("main"), 0, 0) }));
        assert_eq!(alone.since.as_deref(), Some("the last commit"));
        assert!(alone.said[0].contains("no main line was found"));

        let none = compared(None);
        assert_eq!((none.work.as_str(), none.since), ("Nothing compared", None));
        assert!(none.said[1].contains("no edit makes a new version"));
    }
}

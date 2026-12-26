//! What the page says of the skills for coding agents.

use reqman_api::{KeptLines, SkillState, SkillsPut};

/// What the menu says below its entry, where the skills in the repository
/// come from other releases than the one that runs.
pub fn aged(releases: &[String], running: &str) -> Option<String> {
    (!releases.is_empty()).then(|| format!("From reqman {}, and this is {running}", listed(releases)))
}

/// What can be done in a directory of skills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Install,
    /// The same, where only some are missing.
    PutBack,
    Update,
}

impl Deed {
    pub fn words(self) -> &'static str {
        match self {
            Deed::Install => "Install",
            Deed::PutBack => "Put back",
            Deed::Update => "Update",
        }
    }
}

/// What a directory holds of reqman's skills, and what can be done there, if
/// anything can.
pub fn state(state: &SkillState, running: &str) -> (String, Option<Deed>) {
    match state {
        SkillState::None => ("No skills of reqman’s yet".to_string(), Some(Deed::Install)),
        SkillState::Current => (format!("The skills of reqman {running}"), None),
        SkillState::Lacks(names) => (format!("Without {}", listed(names)), Some(Deed::PutBack)),
        SkillState::Behind(release) => (format!("From reqman {release}, and this is {running}"), Some(Deed::Update)),
        SkillState::Ahead(release) => {
            (format!("From reqman {release}, and this is {running}: they stay as they are"), None)
        }
    }
}

/// What an installation or an update did, in one or two sentences.
pub fn outcome(done: &SkillsPut) -> String {
    let files = |n: usize| if n == 1 { "1 file".to_string() } else { format!("{n} files") };
    let did = match (done.wrote.len(), done.removed.len()) {
        (0, 0) => String::new(),
        (wrote, 0) => format!("Wrote {}. ", files(wrote)),
        (0, removed) => format!("Took {} away. ", files(removed)),
        (wrote, removed) => format!("Wrote {}, and took {} away. ", files(wrote), files(removed)),
    };
    let next = match &done.stopped {
        Some(why) => return format!("{did}It stopped there: {why}. Do it again once that is mended."),
        None if did.is_empty() => "Nothing to write.",
        None if done.ignored => "Git ignores the directory, so no commit will hold them.",
        None => "Review and commit them, so that they reach whoever clones the repository.",
    };
    did + next
}

/// Where in a file the project's text stayed, although the release has
/// another.
pub fn passage(kept: &KeptLines) -> String {
    match kept.lines {
        0 => format!("before line {}", kept.line),
        1 => format!("line {}", kept.line),
        n => format!("lines {} to {}", kept.line, kept.line + n - 1),
    }
}

/// Names in a sentence: `a, b and c`.
fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // IMP-TEST.SKILLSSAID-01: satisfy TC-AGENT.SKILLINSTALL-01 partial: of steps 7 and 9, the words of the client
    #[test]
    fn the_releases_are_told_where_they_differ() {
        let of = |releases: &[&str]| aged(&releases.iter().map(|r| r.to_string()).collect::<Vec<_>>(), "0.4.0");
        assert_eq!(of(&[]), None);
        assert_eq!(of(&["0.3.9"]).unwrap(), "From reqman 0.3.9, and this is 0.4.0");
        assert_eq!(of(&["0.3.9", "0.5.0"]).unwrap(), "From reqman 0.3.9 and 0.5.0, and this is 0.4.0");

        let of = |s: SkillState| state(&s, "0.4.0");
        assert_eq!(of(SkillState::None).1, Some(Deed::Install));
        assert_eq!(of(SkillState::Current), ("The skills of reqman 0.4.0".to_string(), None));
        let lacks = of(SkillState::Lacks(vec!["a".into(), "b".into(), "c".into()]));
        assert_eq!(lacks, ("Without a, b and c".to_string(), Some(Deed::PutBack)));
        let behind = of(SkillState::Behind("0.3.9".into()));
        assert_eq!(behind, ("From reqman 0.3.9, and this is 0.4.0".to_string(), Some(Deed::Update)));
        let (words, deed) = of(SkillState::Ahead("0.5.0".into()));
        assert!(words.contains("0.5.0") && words.contains("0.4.0") && deed.is_none(), "{words}");
    }

    #[test]
    fn what_was_done_is_told_in_words() {
        let done = |wrote: usize, removed: usize| SkillsPut {
            wrote: vec!["f".to_string(); wrote],
            removed: vec!["f".to_string(); removed],
            ..Default::default()
        };
        assert_eq!(outcome(&done(0, 0)), "Nothing to write.");
        assert!(outcome(&done(11, 0)).starts_with("Wrote 11 files. Review and commit them"));
        assert!(outcome(&done(1, 2)).starts_with("Wrote 1 file, and took 2 files away. Review"));
        assert!(outcome(&done(0, 1)).starts_with("Took 1 file away. Review"));
        let ignored = SkillsPut { ignored: true, ..done(2, 0) };
        assert!(outcome(&ignored).starts_with("Wrote 2 files. Git ignores the directory"));
        let stopped = |wrote| SkillsPut { stopped: Some("a/b: no room".into()), ..done(wrote, 0) };
        assert!(outcome(&stopped(3)).starts_with("Wrote 3 files. It stopped there: a/b: no room."));
        assert!(outcome(&stopped(0)).starts_with("It stopped there"));
        let kept = |lines| passage(&KeptLines { line: 3, lines, ..Default::default() });
        assert_eq!([kept(0), kept(1), kept(2)], ["before line 3", "line 3", "lines 3 to 4"]);
    }
}

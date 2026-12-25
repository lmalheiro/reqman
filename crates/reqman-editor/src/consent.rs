//! What the user of this machine lets LaTeX draw, where the system does not
//! hold it to the files of a specification (`confine`).
//!
//! The LaTeX of a specification is a program of whoever wrote it, which can
//! read any file of the user there. So the user answers for each
//! specification, once, and a file of theirs keeps the answers, outside every
//! repository: one in the specification itself would come from whoever wrote
//! that.

// IMP-EDITOR.CONSENT-01: satisfy FDS-VIEW.CONSENT-01 partial: steps 3 and 4, the list, and its failures; drawing.rs holds LaTeX back, server.rs takes the answer, start.rs has step 5, and the page asks

use crate::data;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Stands above the list.
const HEAD: &str = "\
# The main files of the specifications whose diagrams LaTeX may draw, although
# this system does not hold it to their files. Take one out, and reqman asks
# again before it draws that one.
";

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    #[serde(default)]
    specifications: Vec<PathBuf>,
}

/// The user's answer for one specification.
pub struct Consent {
    /// The list, or why this system has no place for it.
    file: Result<PathBuf, String>,
    /// The specification's main file.
    main: PathBuf,
    /// Whether the user agreed and the list could not take it.
    meanwhile: AtomicBool,
}

impl Consent {
    /// For the specification with this main file, in the list of the user of
    /// this machine.
    pub fn of(main: &Path) -> Consent {
        Consent::kept(data::file("trusted.toml"), main)
    }

    /// The same, in another list.
    pub fn at(file: PathBuf, main: &Path) -> Consent {
        Consent::kept(Ok(file), main)
    }

    fn kept(file: Result<PathBuf, String>, main: &Path) -> Consent {
        // The same file has one name, whichever way it was opened.
        let main = dunce::canonicalize(main).unwrap_or_else(|_| main.to_path_buf());
        Consent { file, main, meanwhile: AtomicBool::new(false) }
    }

    /// Whether the user agreed. The list is read each time, so that what they
    /// take out of it counts from then on.
    pub fn given(&self) -> bool {
        let listed = |list: List| list.specifications.contains(&self.main);
        self.meanwhile.load(Ordering::Relaxed) || self.file.as_ref().is_ok_and(|f| data::read(f).is_ok_and(listed))
    }

    /// Takes the user's word. Where the list cannot, the word counts until the
    /// program ends, and the error says why.
    pub fn give(&self) -> Result<(), String> {
        let kept = self.file.clone().and_then(|file| {
            let mut list: List = data::read(&file)?;
            if list.specifications.contains(&self.main) {
                return Ok(());
            }
            list.specifications.push(self.main.clone());
            data::write(&file, HEAD, &list)
        });
        self.meanwhile.store(kept.is_err(), Ordering::Relaxed);
        kept
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // IMP-TEST.CONSENT-01: satisfy TC-VIEW.CONSENT-01 partial: the list in steps 2, 3, 5 and 6; tests/drawing.rs, server.rs and start.rs have the rest
    #[test]
    fn an_answer_is_for_one_specification_until_it_is_taken_back() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("data/reqman/trusted.toml");
        let main = |name: &str| {
            let main = dir.path().join(name);
            std::fs::write(&main, "").unwrap();
            main
        };
        let (one, other) = (main("one.tex"), main("other.tex"));
        let of = |main: &Path| Consent::at(file.clone(), main);
        assert!(!of(&one).given() && !file.exists());
        of(&one).give().unwrap();
        of(&one).give().unwrap();
        assert!(of(&one).given() && !of(&other).given());
        // The same file by another way to it.
        assert!(of(&dir.path().join("data").join("..").join("one.tex")).given());
        let consent = of(&other);
        consent.give().unwrap();
        assert!(consent.given() && of(&one).given());

        // A line for each, one of which the user takes out.
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.starts_with("# The main files of the specifications"), "{text}");
        let left: Vec<&str> = text.lines().filter(|l| !l.contains("other.tex")).collect();
        assert_eq!(left.len() + 1, text.lines().count(), "{text}");
        std::fs::write(&file, left.join("\n")).unwrap();
        assert!(!consent.given() && of(&one).given());
    }

    #[test]
    fn an_answer_that_cannot_be_kept_counts_until_the_program_ends() {
        let dir = tempfile::tempdir().unwrap();
        let main = dir.path().join("main.tex");
        std::fs::write(&main, "").unwrap();
        // The user's own slip, and a place that takes no file.
        let slip = dir.path().join("trusted.toml");
        std::fs::write(&slip, "specifications = [").unwrap();
        for file in [slip.clone(), main.join("trusted.toml")] {
            let consent = Consent::at(file.clone(), &main);
            assert!(!consent.given());
            let why = consent.give().unwrap_err();
            assert!(why.starts_with(&file.display().to_string()), "{why}");
            assert!(consent.given() && !Consent::at(file, &main).given());
        }
        assert_eq!(std::fs::read_to_string(&slip).unwrap(), "specifications = [");
        let nowhere = Consent::kept(Err("no place".into()), &main);
        assert_eq!((nowhere.given(), nowhere.give(), nowhere.given()), (false, Err("no place".into()), true));
    }
}

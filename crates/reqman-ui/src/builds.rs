//! What the page says of a build of the PDF.

use reqman_api::{Build, Problem, Stage};

/// How far a build has come that is under way.
pub fn progress(stage: &Stage) -> Option<String> {
    Some(match stage {
        Stage::Pass { number, page: 0, .. } => format!("LaTeX begins pass {number}"),
        // The document may have grown since the pass before.
        Stage::Pass { number, page, of: Some(of) } if page <= of => {
            format!("LaTeX is at page {page} of {of}, in pass {number}")
        }
        Stage::Pass { number, page, .. } => format!("LaTeX is at page {page}, in pass {number}"),
        Stage::Waits(name) => format!("The new one is ready: close {name} in the program that shows it"),
        Stage::Done(_) | Stage::Failed(_) | Stage::Stopped => return None,
    })
}

/// How a build has ended, for whoever requested it, and whether there is
/// something for them to mend.
pub fn outcome(stage: &Stage) -> Option<(String, bool)> {
    Some(match stage {
        Stage::Done(lacks) if lacks.is_empty() => ("The PDF is built.".to_string(), false),
        Stage::Done(lacks) => (format!("The PDF is built. {}", lacks.join(" ")), true),
        Stage::Failed(p) if p.place.is_empty() => (format!("There is no new PDF. {}", p.message), true),
        Stage::Failed(p) => (format!("There is no new PDF. {}: {}", p.place, p.message), true),
        Stage::Stopped => ("The build of the PDF was stopped.".to_string(), false),
        Stage::Pass { .. } | Stage::Waits(_) => return None,
    })
}

/// Why the last build gave no PDF, unless the user has dismissed that: they
/// have read of the builds up to the number `read`.
pub fn failure(last: Option<&Build>, read: u64) -> Option<&Problem> {
    match last {
        Some(Build { number, stage: Stage::Failed(problem) }) if *number > read => Some(problem),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // IMP-TEST.BUILDSAID-01: satisfy TC-VIEW.BUILDPDF-01 partial: of steps 6, 7, 11 and 12, the words of the page; what it does with them has no automatic test yet
    #[test]
    fn a_build_is_told_in_words() {
        let at = |number, page, of| progress(&Stage::Pass { number, page, of }).unwrap();
        assert_eq!(at(1, 0, None), "LaTeX begins pass 1");
        assert_eq!(at(1, 57, None), "LaTeX is at page 57, in pass 1");
        assert_eq!(at(2, 57, Some(178)), "LaTeX is at page 57 of 178, in pass 2");
        assert_eq!(at(2, 179, Some(178)), "LaTeX is at page 179, in pass 2");
        assert!(progress(&Stage::Waits("spec.pdf".into())).unwrap().contains("close spec.pdf"));

        let problem = Problem { place: "ABC-X-01".into(), message: "LaTeX stops.".into(), ..Default::default() };
        let failed = Stage::Failed(problem.clone());
        for (stage, words, mends) in [
            (Stage::Done(vec![]), "The PDF is built.", false),
            (
                Stage::Done(vec!["It lacks one.".into(), "And two.".into()]),
                "The PDF is built. It lacks one. And two.",
                true,
            ),
            (failed.clone(), "There is no new PDF. ABC-X-01: LaTeX stops.", true),
            (Stage::Stopped, "The build of the PDF was stopped.", false),
        ] {
            assert_eq!((progress(&stage), outcome(&stage)), (None, Some((words.to_string(), mends))));
        }
        assert_eq!(outcome(&Stage::default()), None);

        let last = Build { number: 3, stage: failed };
        assert_eq!(failure(Some(&last), 2), Some(&problem));
        assert_eq!(failure(Some(&last), 3), None);
        assert_eq!((failure(Some(&Build { number: 4, stage: Stage::Stopped }), 2), failure(None, 0)), (None, None));
    }
}

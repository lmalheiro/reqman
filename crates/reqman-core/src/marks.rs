//! Suspect marks, derived from the log of change sets and the reviews, and
//! never written (ADR-IMPACT.SUSPECT-02, FDS-IMPACT.MARKS-01). In the
//! bootstrap release the log is the main line (FDS-INTEROP.MAINLINE-02): the
//! caller walks it, and the core library compares the states.

// IMP-CORE.MARKS-01: satisfy FDS-IMPACT.MARKS-01 steps 1, 3 and 4: marks from each change set of the log, cleared by reviews; an agent's review of an agreed artifact waits for an approval
// IMP-CORE.RENAMEMARKS-01: satisfy FDS-EDIT.RENAME-01 partial: the marks of step 5, which follow a renamed artifact and its dependents

use crate::edits::Renames;
use crate::ident::{Ident, Key};
use crate::model::Status;
use crate::records::{Approval, Review};
use crate::state::State;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AlterationKind {
    Altered,
    Removed,
    Deprecated,
}

/// What a change set did to one artifact that its dependents rely on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Alteration {
    pub kind: AlterationKind,
    /// The artifact before the change set.
    pub before: Ident,
    /// The artifact after it, unless the change set removed it.
    pub after: Option<Ident>,
}

impl Alteration {
    /// The identifier by which a review names the alteration: the version
    /// the alteration produced, or the last version of a removed artifact.
    pub fn answered_by(&self) -> &Ident {
        self.after.as_ref().unwrap_or(&self.before)
    }
}

/// The alterations between two states: each artifact whose title or body
/// changed, that was removed, or that became deprecated
/// (FRE-IMPACT.REMOVAL-02). A renamed artifact is neither removed nor, for
/// its rename, altered (FRE-MODEL.RENAMED-01).
pub fn alterations(before: &State, after: &State) -> Vec<Alteration> {
    let renames = Renames::between(before, after);
    let mut out = Vec::new();
    for (key, b) in &before.artifacts {
        match after.get(renames.of(key)) {
            None => out.push(Alteration {
                kind: AlterationKind::Removed,
                before: b.id.clone(),
                after: None,
            }),
            Some(a) => {
                if crate::edits::altered(b, a, &renames) {
                    out.push(Alteration {
                        kind: AlterationKind::Altered,
                        before: b.id.clone(),
                        after: Some(a.id.clone()),
                    });
                } else if a.status == Status::Deprecated && b.status != Status::Deprecated {
                    out.push(Alteration {
                        kind: AlterationKind::Deprecated,
                        before: b.id.clone(),
                        after: Some(a.id.clone()),
                    });
                }
            }
        }
    }
    out
}

/// A change set of the log, as the marks name it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChangeSetRef {
    /// In the bootstrap release, the commit on the main line.
    pub id: String,
    pub time: String,
    pub author: String,
}

/// A suspect mark on a dependent (FRE-IMPACT.MARK-02).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Mark {
    pub dependent: Key,
    pub alteration: Alteration,
    pub change_set: ChangeSetRef,
    /// The position of the change set in the log.
    pub position: usize,
}

impl Mark {
    pub fn alteration_label(&self) -> String {
        match self.alteration.kind {
            AlterationKind::Altered => format!(
                "{} became {}",
                self.alteration.before,
                self.alteration.answered_by()
            ),
            AlterationKind::Removed => format!("{} was removed", self.alteration.before),
            AlterationKind::Deprecated => {
                format!("{} was deprecated", self.alteration.answered_by())
            }
        }
    }
}

/// The marks that one change set of the log makes: one on each artifact that,
/// in the state before it, depended on an artifact it alters, removes or
/// deprecates, or was in conflict with it.
pub fn marks_of_change(
    before: &State,
    alterations: &[Alteration],
    change_set: &ChangeSetRef,
    position: usize,
) -> Vec<Mark> {
    let mut out = Vec::new();
    for alt in alterations {
        for (dep, _) in before.dependents(&alt.before.key) {
            if alterations
                .iter()
                .any(|a| a.before.key == dep && a.kind == AlterationKind::Removed)
            {
                continue;
            }
            out.push(Mark {
                dependent: dep,
                alteration: alt.clone(),
                change_set: change_set.clone(),
                position,
            });
        }
    }
    out
}

/// A review that waits for a human user's approval: an agent's review of an
/// accepted or implemented artifact (HLR-AGENT.REVIEW-01).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Waiting {
    pub review: String,
    pub dependent: String,
    pub answers: String,
    pub verdict: String,
    pub agent: String,
}

/// The marks still open in the current state, after the reviews: a review
/// answers one alteration, and clears the mark of that alteration and every
/// earlier mark on its dependent (FRE-IMPACT.MARK-02). A mark and a review
/// name the dependent by the key that it had then, and the marks that stay
/// open name it by its current one.
pub fn open_marks(
    marks: Vec<Mark>,
    reviews: &[Review],
    approvals: &[Approval],
    now: &State,
) -> (Vec<Mark>, Vec<Waiting>) {
    let current = |key: &Key| now.current(key);
    // A review names the version that it answers by the key of its time.
    let same = |a: &Ident, b: &Ident| a.version == b.version && current(&a.key) == current(&b.key);
    let marks: Vec<Mark> = marks.into_iter().map(|m| Mark { dependent: current(&m.dependent), ..m }).collect();
    let mut waiting = Vec::new();
    // For each dependent, the latest position that a counted review clears.
    let mut cleared: BTreeMap<Key, usize> = BTreeMap::new();
    let mut reviews: Vec<&Review> = reviews.iter().collect();
    reviews.sort_by(|a, b| (&a.time, &a.id).cmp(&(&b.time, &b.id)));
    for r in reviews {
        let dep = &current(&r.dependent.key);
        let agreed = now
            .get(dep)
            .is_some_and(|a| matches!(a.status, Status::Accepted | Status::Implemented));
        if let Some(agent) = &r.agent {
            if agreed && !approvals.iter().any(|a| a.follows == r.id) {
                waiting.push(Waiting {
                    review: r.id.clone(),
                    dependent: r.dependent.to_string(),
                    answers: r.answers.to_string(),
                    verdict: r.verdict.clone(),
                    agent: agent.clone(),
                });
                continue;
            }
        }
        let answered = marks
            .iter()
            .filter(|m| &m.dependent == dep && same(m.alteration.answered_by(), &r.answers))
            .map(|m| m.position)
            .max();
        if let Some(pos) = answered {
            let entry = cleared.entry(dep.clone()).or_insert(pos);
            *entry = (*entry).max(pos);
        }
    }
    let open = marks
        .into_iter()
        .filter(|m| {
            let live = now.get(&m.dependent).is_some_and(|a| a.status != Status::Deprecated);
            live && cleared.get(&m.dependent).is_none_or(|&p| m.position > p)
        })
        .collect();
    (open, waiting)
}

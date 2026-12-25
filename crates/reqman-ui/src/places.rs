//! The places that a user comes back to: those that the page went through,
//! as the browser's history holds them, and those that the user pinned.
//!
//! The browser does not tell a page what its history holds. The page
//! therefore numbers each entry that it adds, and notes what each one
//! displays, so that its own buttons can lead from artifact to section along
//! the same history as the browser's, which leads from view to view.

// IMP-UI.RETURN-01: satisfy FDS-VIEW.RETURN-01 partial: the notes of the history, where going back and forth leads, and the pins; page/store.rs keeps them in the browser, and page/navigator.rs and page/pins.rs show them

use crate::route::Shown;
use serde::{Deserialize, Serialize};

/// An artifact or a section: what a pin names, and where going back and
/// forth stops.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    Artifact(String),
    Section(String),
}

impl Place {
    /// What a view displays, if it is a place.
    pub fn of(shown: &Shown) -> Option<Place> {
        match shown {
            Shown::Artifact(key) => Some(Place::Artifact(key.clone())),
            Shown::Section(name) | Shown::Passage(name, _) => Some(Place::Section(name.clone())),
            Shown::Nothing | Shown::New(_) | Shown::Between(..) => None,
        }
    }

    /// What displays it.
    pub fn shown(&self) -> Shown {
        match self {
            Place::Artifact(key) => Shown::Artifact(key.clone()),
            Place::Section(name) => Shown::Section(name.clone()),
        }
    }
}

/// As many entries as a browser keeps of the history of a tab.
pub const KEPT: usize = 50;

/// The notes of the browser's history: the entries that the page added, in
/// their order, and the one that the browser is at.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trail {
    entries: Vec<Entry>,
    at: usize,
    /// The number of the next entry. It goes on from one start of the notes
    /// to the next, so that an entry of the history from before never takes
    /// the number of a later one.
    next: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Entry {
    number: u64,
    place: Option<Place>,
}

/// Where a step back or forth leads: so many entries of the history away, to
/// a place.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub by: i32,
    pub to: Place,
}

impl Trail {
    /// Notes that number entries from `first` on.
    pub fn starting_at(first: u64) -> Trail {
        Trail { next: first, ..Trail::default() }
    }

    /// The number of the entry that the browser is at.
    pub fn number(&self) -> Option<u64> {
        self.entries.get(self.at).map(|e| e.number)
    }

    /// Takes the notes up at the entry that the page is loaded at, which
    /// carries the number that the page gave it, if any. Returns the number
    /// to give that entry, if it has none yet.
    pub fn begin(&mut self, number: Option<u64>, place: Option<Place>) -> Option<u64> {
        self.arrive_at(number, place, false)
    }

    /// Takes the entry that the browser went to, back or forth. One without a
    /// number is one that the browser added itself, after the entry that it
    /// was at, for an address that was typed. Returns the number to give it,
    /// if it has none.
    pub fn arrive(&mut self, number: Option<u64>, place: Option<Place>) -> Option<u64> {
        self.arrive_at(number, place, true)
    }

    fn arrive_at(&mut self, number: Option<u64>, place: Option<Place>, added: bool) -> Option<u64> {
        match number {
            Some(n) => {
                match self.entries.iter().position(|e| e.number == n) {
                    Some(i) => {
                        self.at = i;
                        self.entries[i].place = place;
                    }
                    // An entry from before the notes: they start again there.
                    None => {
                        self.entries = vec![Entry { number: n, place }];
                        self.at = 0;
                        self.next = self.next.max(n + 1);
                    }
                }
                None
            }
            None if added && !self.entries.is_empty() => Some(self.add(place)),
            None => {
                self.entries.clear();
                Some(self.add(place))
            }
        }
    }

    /// Notes an entry that the page adds after the one that the browser is
    /// at. Those after that one go, as they go from the browser's history.
    /// Returns the number of the new entry.
    pub fn add(&mut self, place: Option<Place>) -> u64 {
        let number = self.next;
        self.next += 1;
        self.entries.truncate(self.at + 1);
        self.entries.push(Entry { number, place });
        let over = self.entries.len().saturating_sub(KEPT);
        self.entries.drain(..over);
        self.at = self.entries.len() - 1;
        number
    }

    /// Notes what the entry that the browser is at displays now that the
    /// page has given it another address. Returns its number.
    pub fn replace(&mut self, place: Option<Place>) -> u64 {
        match self.entries.get_mut(self.at) {
            Some(e) => {
                e.place = place;
                e.number
            }
            None => self.add(place),
        }
    }

    /// Where going back leads: to the latest earlier entry that displays a
    /// place other than the one displayed, and one that `holds`.
    pub fn back(&self, holds: impl Fn(&Place) -> bool) -> Option<Step> {
        let other = self.other(holds);
        (0..self.at).rev().find_map(|i| other(i).map(|to| Step { by: self.by(i), to }))
    }

    /// Where going forward leads: to the next later entry that displays a
    /// place other than the one displayed, and one that `holds`, and on to
    /// the last of the entries right after it that display the same.
    pub fn forward(&self, holds: impl Fn(&Place) -> bool) -> Option<Step> {
        let other = self.other(holds);
        let (mut i, to) = (self.at + 1..self.entries.len()).find_map(|i| other(i).map(|to| (i, to)))?;
        while self.entries.get(i + 1).is_some_and(|e| e.place.as_ref() == Some(&to)) {
            i += 1;
        }
        Some(Step { by: self.by(i), to })
    }

    /// The place of an entry, if it is another than the one displayed, and
    /// one that `holds`.
    fn other(&self, holds: impl Fn(&Place) -> bool) -> impl Fn(usize) -> Option<Place> {
        let here = self.entries.get(self.at).and_then(|e| e.place.clone());
        move |i| self.entries[i].place.clone().filter(|p| Some(p) != here.as_ref() && holds(p))
    }

    fn by(&self, i: usize) -> i32 {
        i as i32 - self.at as i32
    }
}

/// The places that a user pinned, in the order in which they pinned them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Pins(Vec<Place>);

impl Pins {
    /// The pins that a browser kept, as `write` gave them. What it cannot
    /// read is no pin.
    pub fn read(text: &str) -> Pins {
        let mut pins = Pins::default();
        for place in serde_json::from_str::<Vec<Place>>(text).unwrap_or_default() {
            if !pins.holds(&place) {
                pins.0.push(place);
            }
        }
        pins
    }

    pub fn write(&self) -> String {
        serde_json::to_string(&self.0).unwrap_or_default()
    }

    pub fn holds(&self, place: &Place) -> bool {
        self.0.contains(place)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Place> {
        self.0.iter()
    }

    /// Pins a place after the others, or unpins it if it is pinned.
    pub fn toggle(&mut self, place: Place) {
        if self.holds(&place) {
            self.remove(&place);
        } else {
            self.0.push(place);
        }
    }

    pub fn remove(&mut self, place: &Place) {
        self.0.retain(|p| p != place);
    }

    /// Names each pinned place anew where `renamed` gives it another name: an
    /// artifact after a rename, and a section after a change of its title.
    /// Says whether any pin changed. Two pins of one place become one.
    pub fn follow(&mut self, renamed: impl Fn(&Place) -> Option<Place>) -> bool {
        if !self.0.iter().any(|p| renamed(p).is_some()) {
            return false;
        }
        let pins = std::mem::take(&mut self.0);
        for p in pins {
            let p = renamed(&p).unwrap_or(p);
            if !self.holds(&p) {
                self.0.push(p);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    // IMP-TEST.VISITS-01: satisfy TC-VIEW.VISITS-01 partial: where going back and forth leads, in steps 1 to 6, on the notes of the history; the page itself has no automatic test yet
    // IMP-TEST.PINS-01: satisfy TC-VIEW.PINS-01 partial: the order of the pins, unpinning them, and keeping them, in steps 1, 3 and 5; the page itself has no automatic test yet
    // IMP-TEST.FORMERPIN-01: satisfy TC-EDIT.RENAMES-01 partial: the pin of step 8

    use super::*;

    fn a(key: &str) -> Option<Place> {
        Some(Place::Artifact(key.to_string()))
    }

    fn s(name: &str) -> Option<Place> {
        Some(Place::Section(name.to_string()))
    }

    fn all(_: &Place) -> bool {
        true
    }

    /// The notes of a page loaded at the first place, which then added the
    /// others.
    fn went(places: &[Option<Place>]) -> Trail {
        let mut t = Trail::starting_at(100);
        assert_eq!(t.begin(None, places[0].clone()), Some(100));
        for p in &places[1..] {
            t.add(p.clone());
        }
        t
    }

    /// Goes back, or forward, as the page's button and then the browser do,
    /// and tells where to.
    fn go(t: &mut Trail, forward: bool) -> Option<Place> {
        let step = if forward { t.forward(all) } else { t.back(all) }?;
        let at = t.entries.iter().position(|e| Some(e.number) == t.number()).unwrap();
        let e = t.entries[(at as i32 + step.by) as usize].clone();
        assert_eq!(t.arrive(Some(e.number), e.place.clone()), None);
        assert_eq!(e.place.as_ref(), Some(&step.to));
        Some(step.to)
    }

    #[test]
    fn going_back_leads_to_the_place_before_as_it_was_left() {
        // A section, an artifact, the graph centred on it, a second artifact.
        let mut t = went(&[s("intro"), a("NEED-A.B"), a("NEED-A.B"), a("DES-A.C")]);
        assert_eq!(t.back(all), Some(Step { by: -1, to: Place::Artifact("NEED-A.B".into()) }));
        go(&mut t, false);
        // The view of the same artifact before it is passed over.
        assert_eq!(t.back(all), Some(Step { by: -2, to: Place::Section("intro".into()) }));
        assert_eq!(go(&mut t, false), s("intro"));
        assert_eq!(t.back(all), None);
    }

    #[test]
    fn going_forward_leads_to_the_place_after_as_it_was_left() {
        let mut t = went(&[s("intro"), a("NEED-A.B"), a("NEED-A.B"), a("DES-A.C")]);
        go(&mut t, false);
        go(&mut t, false);
        // The artifact, as it was last: with the graph centred on it.
        assert_eq!(t.forward(all), Some(Step { by: 2, to: Place::Artifact("NEED-A.B".into()) }));
        go(&mut t, true);
        assert_eq!(go(&mut t, true), a("DES-A.C"));
        assert_eq!(t.forward(all), None);
    }

    #[test]
    fn a_new_view_ends_the_way_forward() {
        let mut t = went(&[a("NEED-A.B"), a("DES-A.C")]);
        go(&mut t, false);
        t.add(a("DES-A.D"));
        assert_eq!(t.forward(all), None);
        assert_eq!(t.back(all).map(|s| s.to), a("NEED-A.B"));
    }

    #[test]
    fn views_of_nothing_and_places_gone_are_passed_over() {
        let mut t = went(&[a("NEED-A.B"), None, a("DES-A.GONE"), None, a("DES-A.C")]);
        let holds = |p: &Place| *p != Place::Artifact("DES-A.GONE".into());
        assert_eq!(t.back(holds), Some(Step { by: -4, to: Place::Artifact("NEED-A.B".into()) }));
        // From a view of nothing, the last place is the way back.
        t.add(None);
        assert_eq!(t.back(all), Some(Step { by: -1, to: Place::Artifact("DES-A.C".into()) }));
    }

    #[test]
    fn the_way_back_reaches_fifty_views() {
        let mut t = went(&[a("NEED-A.0")]);
        for i in 1..60 {
            t.add(a(&format!("NEED-A.{i}")));
        }
        let mut reached = vec![];
        while let Some(place) = go(&mut t, false) {
            reached.push(place);
        }
        assert_eq!(reached.len(), KEPT - 1);
        assert_eq!(reached.first(), a("NEED-A.58").as_ref());
        assert_eq!(reached.last(), a("NEED-A.10").as_ref());
    }

    #[test]
    fn the_notes_follow_the_browser_and_outlast_a_reload() {
        let mut t = went(&[a("NEED-A.B"), a("DES-A.C"), a("DES-A.D")]);
        // The browser goes back by its own button, a view at a time.
        let (first, second) = (t.entries[0].number, t.entries[1].number);
        assert_eq!(t.arrive(Some(second), a("DES-A.C")), None);
        assert_eq!(t.back(all).map(|s| s.to), a("NEED-A.B"));
        assert_eq!(t.forward(all).map(|s| s.to), a("DES-A.D"));
        // The page is loaded again at the same entry, from what it kept.
        let kept = serde_json::to_string(&t).unwrap();
        let mut again: Trail = serde_json::from_str(&kept).unwrap();
        assert_eq!(again.begin(Some(second), a("DES-A.C")), None);
        assert_eq!(again, t);
        // An address typed adds an entry that the page numbers then.
        let typed = again.arrive(None, s("intro"));
        assert_eq!(typed, again.number());
        assert_eq!(again.forward(all), None);
        assert_eq!(again.back(all).map(|s| s.to), a("DES-A.C"));
        // An entry from before the notes starts them again, and no later one
        // takes its number.
        assert_eq!(again.arrive(Some(7), a("NEED-A.B")), None);
        assert_eq!(again.back(all), None);
        assert!(again.add(a("DES-A.C")) > first.max(7));
        // So does a reload where the browser kept nothing for the page.
        let mut fresh = Trail::starting_at(500);
        assert_eq!(fresh.begin(Some(second), a("DES-A.C")), None);
        assert_eq!(fresh.add(None), 500);
    }

    #[test]
    fn a_replaced_address_keeps_its_entry() {
        let mut t = went(&[a("NEED-A.B"), a("DES-A.C")]);
        let n = t.number();
        assert_eq!(Some(t.replace(None)), n);
        assert_eq!(t.back(all).map(|s| s.to), a("NEED-A.B"));
        assert_eq!(t.entries.len(), 2);
    }

    #[test]
    fn pins_keep_their_order_and_come_back() {
        let mut pins = Pins::default();
        assert!(pins.is_empty());
        for p in [a("NEED-A.B"), s("intro"), a("DES-A.C")] {
            pins.toggle(p.unwrap());
        }
        let order = |p: &Pins| p.iter().cloned().map(Some).collect::<Vec<_>>();
        assert_eq!(order(&pins), [a("NEED-A.B"), s("intro"), a("DES-A.C")]);
        // Pinned again, a place is unpinned.
        pins.toggle(Place::Section("intro".into()));
        pins.remove(&Place::Artifact("DES-A.C".into()));
        assert_eq!(order(&pins), [a("NEED-A.B")]);
        pins.toggle(Place::Artifact("DES-A.C".into()));
        // The browser gives back what it kept, and nothing of what it garbled.
        let back = Pins::read(&pins.write());
        assert_eq!(back, pins);
        assert_eq!(order(&back), [a("NEED-A.B"), a("DES-A.C")]);
        assert!(Pins::read("[{\"Artifact\": 3}").is_empty());
        assert_eq!(Pins::read(r#"[{"Section":"intro"},{"Section":"intro"}]"#).iter().count(), 1);
    }

    #[test]
    fn a_pin_follows_its_artifact_to_its_new_key() {
        let mut spec = crate::index::tests::sample().spec;
        spec.artifacts[0].formerly = vec!["NEED-POWER.COLD".into()];
        let ix = crate::index::Index::new(spec);
        let renamed = |p: &Place| match p {
            Place::Artifact(k) => ix.renamed(k).map(|k| Place::Artifact(k.to_string())),
            Place::Section(_) => None,
        };
        let mut pins = Pins::default();
        for p in [a("NEED-POWER.COLD"), s("intro"), a("NEED-POWER.START"), a("DES-POWER.CELL")] {
            pins.toggle(p.unwrap());
        }
        assert!(pins.follow(renamed));
        let order: Vec<Option<Place>> = pins.iter().cloned().map(Some).collect();
        assert_eq!(order, [a("NEED-POWER.START"), s("intro"), a("DES-POWER.CELL")]);
        assert!(!pins.follow(renamed), "nothing more to follow");
    }

    #[test]
    fn a_place_is_what_an_address_displays() {
        for shown in [Shown::Artifact("NEED-A.B".into()), Shown::Section("intro".into())] {
            assert_eq!(Place::of(&shown).map(|p| p.shown()), Some(shown));
        }
        // The edit of a section's text is a view of the section.
        assert_eq!(Place::of(&Shown::Passage("intro".into(), Some(1))), s("intro"));
        for shown in [Shown::Nothing, Shown::New(2), Shown::Between("A".into(), "B".into())] {
            assert_eq!(Place::of(&shown), None);
        }
    }
}

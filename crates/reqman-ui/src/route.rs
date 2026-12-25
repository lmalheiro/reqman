//! Where the user is: what the graph shows and what is open beside it. It is
//! written in the page's address, so that the browser's back and forward
//! buttons move through it, and an address leads back to the same place.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Route {
    pub scope: Scope,
    pub show: Shown,
    /// The page of the help that shows in the place of the graph, by its
    /// name (FDS-EDIT.HELP-01).
    pub help: Option<String>,
}

/// What the graph shows.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Scope {
    /// The domains, and how many relationships join them.
    #[default]
    Domains,
    Domain(String),
    /// An artifact and those that its relationships lead to.
    Around(Around),
    Everything,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Around {
    pub key: String,
    pub depth: u32,
    pub direction: Direction,
}

/// Which way to follow relationships from an artifact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Direction {
    /// To the artifacts that it points at: what it derives from.
    Up,
    /// To the artifacts that point at it: what derives from it.
    Down,
    #[default]
    Both,
}

/// What is open beside the graph.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Shown {
    #[default]
    Nothing,
    Artifact(String),
    /// An artifact that is not in the files yet, by its number.
    New(u32),
    Section(String),
    /// The edit of a text that a section has of its own: one of its passages,
    /// or its title.
    Passage(String, Option<usize>),
    /// The relationships between two domains.
    Between(String, String),
}

/// How far the graph around an artifact reaches unless the user says
/// otherwise. At 2, half of the artifacts of reqman's own specification have
/// 8 or fewer around them.
pub const DEPTH: u32 = 2;
pub const DEEPEST: u32 = 9;

impl Around {
    pub fn new(key: &str) -> Around {
        Around { key: key.to_string(), depth: DEPTH, direction: Direction::Both }
    }
}

impl Direction {
    pub fn name(self) -> &'static str {
        match self {
            Direction::Up => "up",
            Direction::Down => "down",
            Direction::Both => "both",
        }
    }
}

impl Shown {
    pub fn artifact(&self) -> Option<&str> {
        match self {
            Shown::Artifact(k) => Some(k),
            _ => None,
        }
    }

    /// The section whose text is open, to read or to edit.
    pub fn section(&self) -> Option<&str> {
        match self {
            Shown::Section(name) | Shown::Passage(name, _) => Some(name),
            _ => None,
        }
    }

    /// The same where a section that it names took another name.
    pub fn retitled(&self, renamed: &[(String, String)]) -> Option<Shown> {
        let to = |name: &String| renamed.iter().find(|(from, _)| from == name).map(|(_, to)| to.clone());
        match self {
            Shown::Section(name) => to(name).map(Shown::Section),
            Shown::Passage(name, at) => to(name).map(|name| Shown::Passage(name, *at)),
            _ => None,
        }
    }
}

impl Route {
    /// The route with each artifact that it names by a key of before a rename
    /// named by its current key, which `renamed` gives, if it names one so
    /// (FDS-EDIT.RENAME-01).
    pub fn renamed(&self, renamed: impl Fn(&str) -> Option<String>) -> Option<Route> {
        let mut out = self.clone();
        let mut changed = false;
        if let Shown::Artifact(k) = &mut out.show
            && let Some(now) = renamed(k)
        {
            *k = now;
            changed = true;
        }
        if let Scope::Around(a) = &mut out.scope
            && let Some(now) = renamed(&a.key)
        {
            a.key = now;
            changed = true;
        }
        changed.then_some(out)
    }

    /// The place that the fragment of an address names. What it does not
    /// name, or names badly, is as at the start.
    pub fn parse(fragment: &str) -> Route {
        let mut out = Route::default();
        let part = |name: &str| {
            fragment
                .trim_start_matches('#')
                .split('&')
                .find_map(|p| p.strip_prefix(name)?.strip_prefix('='))
                .filter(|v| !v.is_empty())
        };
        if let Some(d) = part("domain") {
            out.scope = Scope::Domain(d.to_string());
        } else if let Some(key) = part("around") {
            out.scope = Scope::Around(Around {
                key: key.to_string(),
                depth: part("depth").and_then(|d| d.parse().ok()).unwrap_or(DEPTH).clamp(1, DEEPEST),
                direction: match part("way") {
                    Some("up") => Direction::Up,
                    Some("down") => Direction::Down,
                    _ => Direction::Both,
                },
            });
        } else if part("scope") == Some("all") {
            out.scope = Scope::Everything;
        }
        if let Some(key) = part("show") {
            out.show = Shown::Artifact(key.to_string());
        } else if let Some(n) = part("new").and_then(|n| n.parse().ok()) {
            out.show = Shown::New(n);
        } else if let Some(name) = part("section") {
            out.show = match part("passage") {
                Some("title") => Shown::Passage(name.to_string(), None),
                Some(n) if n.parse::<usize>().is_ok() => Shown::Passage(name.to_string(), n.parse().ok()),
                _ => Shown::Section(name.to_string()),
            };
        } else if let Some((a, b)) = part("between").and_then(|p| p.split_once('+')) {
            out.show = Shown::Between(a.to_string(), b.to_string());
        }
        out.help = part("help").map(str::to_string);
        out
    }
}

impl fmt::Display for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.scope {
            Scope::Domains => write!(f, "scope=domains")?,
            Scope::Domain(d) => write!(f, "domain={d}")?,
            Scope::Around(a) => {
                write!(f, "around={}&depth={}", a.key, a.depth)?;
                if a.direction != Direction::Both {
                    write!(f, "&way={}", a.direction.name())?;
                }
            }
            Scope::Everything => write!(f, "scope=all")?,
        }
        match &self.show {
            Shown::Nothing => Ok(()),
            Shown::Artifact(k) => write!(f, "&show={k}"),
            Shown::New(n) => write!(f, "&new={n}"),
            Shown::Section(s) => write!(f, "&section={s}"),
            Shown::Passage(s, None) => write!(f, "&section={s}&passage=title"),
            Shown::Passage(s, Some(n)) => write!(f, "&section={s}&passage={n}"),
            Shown::Between(a, b) => write!(f, "&between={a}+{b}"),
        }?;
        match &self.help {
            Some(page) => write!(f, "&help={page}"),
            None => Ok(()),
        }
    }
}

/// The page of the help that a link of another one leads to.
pub fn help_at(href: &str) -> Option<&str> {
    href.strip_prefix("#help=")
}

#[cfg(test)]
mod tests {
    // IMP-TEST.ADDRESS-01: satisfy TC-VIEW.WORKSPACE-01 partial: the addresses of step 3; the page itself has no automatic test yet
    // IMP-TEST.FORMERADDRESS-01: satisfy TC-EDIT.RENAMES-01 partial: the address of step 8

    use super::*;

    #[test]
    fn an_address_leads_back_to_its_place() {
        let scopes = [
            Scope::Domains,
            Scope::Domain("POWER".into()),
            Scope::Around(Around::new("NEED-POWER.START")),
            Scope::Around(Around { key: "NEED-POWER.START".into(), depth: 4, direction: Direction::Up }),
            Scope::Everything,
        ];
        let shown = [
            Shown::Nothing,
            Shown::Artifact("DES-POWER.CELL".into()),
            Shown::New(3),
            Shown::Section("need-power".into()),
            Shown::Passage("need-power".into(), Some(2)),
            Shown::Passage("need-power".into(), None),
            Shown::Between("HEAT".into(), "POWER".into()),
        ];
        for scope in &scopes {
            for show in &shown {
                for help in [None, Some("diagrams".to_string())] {
                    let route = Route { scope: scope.clone(), show: show.clone(), help };
                    assert_eq!(Route::parse(&format!("#{route}")), route);
                }
            }
        }
    }

    #[test]
    fn an_address_that_names_an_earlier_key_leads_to_the_current_one() {
        let mut spec = crate::index::tests::sample().spec;
        spec.artifacts[0].formerly = vec!["NEED-POWER.COLD".into()];
        let ix = crate::index::Index::new(spec);
        let renamed = |k: &str| ix.renamed(k).map(str::to_string);
        let route = Route::parse("#around=NEED-POWER.COLD&depth=3&show=NEED-POWER.COLD");
        let now = route.renamed(renamed).unwrap();
        assert_eq!(format!("{now}"), "around=NEED-POWER.START&depth=3&show=NEED-POWER.START");
        assert_eq!(now.renamed(renamed), None);
        assert_eq!(Route::parse("#around=NEED-GONE.X").renamed(renamed), None);
    }

    // IMP-TEST.RETITLED-01: satisfy TC-EDIT.NARRATIVE-01 partial: the address of step 5
    #[test]
    fn an_address_follows_a_section_to_its_new_name() {
        let renamed = [("a".to_string(), "b".to_string()), ("a.x".into(), "b.x".into())];
        let to = |s: Shown| s.retitled(&renamed);
        assert_eq!(to(Shown::Section("a.x".into())), Some(Shown::Section("b.x".into())));
        assert_eq!(to(Shown::Passage("a".into(), Some(1))), Some(Shown::Passage("b".into(), Some(1))));
        assert_eq!((to(Shown::Section("c".into())), to(Shown::Artifact("a".into()))), (None, None));
        assert_eq!(Route::parse("#section=a&passage=x").show, Shown::Section("a".into()));
    }

    #[test]
    fn a_bad_address_leads_to_the_start() {
        assert_eq!(Route::parse(""), Route::default());
        assert_eq!(Route::parse("#around=&depth=x&show="), Route::default());
        let Scope::Around(a) = Route::parse("#around=NEED-A.B&depth=99&way=sideways").scope else { panic!() };
        assert_eq!((a.depth, a.direction), (DEEPEST, Direction::Both));
    }
}

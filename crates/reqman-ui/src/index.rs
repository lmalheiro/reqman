//! The index of the specification, as the front end looks things up in it.

// IMP-UI.INDEX-01: satisfy SDS-EDIT.CLIENTINDEX-03 partial: the project index, the attribute form, the link editor and the body editor; the index also holds the texts, to search them, and the checker runs in the editor's local server, not in a worker
// IMP-UI.FORMER-01: satisfy FDS-EDIT.RENAME-02 partial: step 7, an artifact found by a former key; page/store.rs writes the current key into addresses and pins

use crate::marks::Mark;
use reqman_api::{Artifact, Change, Field, Link, Problem, SectionInfo, Severity, Spec, TypeInfo};
use std::collections::{BTreeMap, HashMap};

/// A specification with what leads from one part of it to another. Artifacts
/// are named by their positions in `spec.artifacts`.
#[derive(Debug, Default, PartialEq)]
pub struct Index {
    pub spec: Spec,
    by_key: HashMap<String, usize>,
    /// Each former key, with the artifact that keeps it.
    formerly: HashMap<String, usize>,
    /// For each artifact, the relationships that point at it: their sources,
    /// with the positions among the sources' links.
    incoming: Vec<Vec<(usize, usize)>>,
    sections: HashMap<String, usize>,
    types: HashMap<String, usize>,
    pub domains: Vec<Domain>,
    /// The identifier, the title and the text in small letters, to search.
    small: Vec<(String, String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Domain {
    pub name: String,
    /// The title of the section that holds its first artifacts, if that
    /// section is the domain's alone.
    pub title: String,
    pub artifacts: Vec<usize>,
}

/// An artifact that a search found.
#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    pub artifact: usize,
    /// The passage that holds the words, where neither the identifier nor
    /// the title does.
    pub passage: Option<String>,
}

impl Index {
    pub fn new(spec: Spec) -> Index {
        let by_key: HashMap<String, usize> =
            spec.artifacts.iter().enumerate().map(|(i, a)| (a.key.clone(), i)).collect();
        let mut formerly = HashMap::new();
        for (i, a) in spec.artifacts.iter().enumerate() {
            for f in &a.formerly {
                formerly.entry(f.clone()).or_insert(i);
            }
        }
        let mut incoming = vec![Vec::new(); spec.artifacts.len()];
        for (i, a) in spec.artifacts.iter().enumerate() {
            for (l, link) in a.links.iter().enumerate() {
                if let Some(&t) = by_key.get(&link.to).or_else(|| formerly.get(&link.to)) {
                    incoming[t].push((i, l));
                }
            }
        }
        let sections: HashMap<String, usize> =
            spec.sections.iter().enumerate().map(|(i, s)| (s.name.clone(), i)).collect();
        let mut domains: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (i, a) in spec.artifacts.iter().enumerate() {
            domains.entry(&a.domain).or_default().push(i);
        }
        let domains = domains
            .into_iter()
            .map(|(name, artifacts)| {
                let home = sections.get(&spec.artifacts[artifacts[0]].section).map(|&s| &spec.sections[s]);
                let own = home.filter(|s| {
                    s.artifacts.iter().all(|k| by_key.get(k).is_some_and(|&i| spec.artifacts[i].domain == name))
                });
                Domain { name: name.to_string(), title: own.map(|s| s.title.clone()).unwrap_or_default(), artifacts }
            })
            .collect();
        Index {
            small: spec
                .artifacts
                .iter()
                .map(|a| (a.id.to_lowercase(), a.title.to_lowercase(), a.text.to_lowercase()))
                .collect(),
            types: spec.types.iter().enumerate().map(|(i, t)| (t.prefix.clone(), i)).collect(),
            by_key,
            formerly,
            incoming,
            sections,
            domains,
            spec,
        }
    }

    /// Whether its reader may edit it: their role lets them, and the
    /// specification lies in a Git repository (FDS-ARCH.NOREPO-02).
    pub fn writes(&self) -> bool {
        self.spec.read_only.is_none() && self.spec.user.as_ref().is_none_or(|u| u.writes)
    }

    pub fn artifact(&self, i: usize) -> &Artifact {
        &self.spec.artifacts[i]
    }

    /// The artifact of a key, or of a key that it had before a rename: an
    /// address, a pin or a link that names the earlier key leads to it.
    pub fn find(&self, key: &str) -> Option<usize> {
        self.by_key.get(key).or_else(|| self.formerly.get(key)).copied()
    }

    pub fn get(&self, key: &str) -> Option<&Artifact> {
        self.find(key).map(|i| self.artifact(i))
    }

    /// The current key of the artifact that `key` named before a rename, if
    /// it is not `key` itself.
    pub fn renamed(&self, key: &str) -> Option<&str> {
        self.get(key).map(|a| a.key.as_str()).filter(|k| *k != key)
    }

    pub fn incoming(&self, i: usize) -> &[(usize, usize)] {
        &self.incoming[i]
    }

    pub fn section(&self, name: &str) -> Option<&SectionInfo> {
        self.sections.get(name).map(|&i| &self.spec.sections[i])
    }

    /// The sections that hold a section, from its chapter to itself.
    pub fn section_path(&self, name: &str) -> Vec<&SectionInfo> {
        let mut out: Vec<&SectionInfo> = Vec::new();
        for s in self.spec.sections.iter().take(self.sections.get(name).map_or(0, |i| i + 1)) {
            out.retain(|above| above.depth < s.depth);
            out.push(s);
        }
        out
    }

    /// The artifacts of a section and of all below it, in their order.
    pub fn below(&self, name: &str) -> impl Iterator<Item = &Artifact> {
        let from = self.sections.get(name).copied().unwrap_or(self.spec.sections.len());
        let mut sections = self.spec.sections[from..].iter();
        let own = sections.next();
        let depth = own.map_or(0, |s| s.depth);
        let all = own.into_iter().chain(sections.take_while(move |s| s.depth > depth));
        all.flat_map(|s| &s.artifacts).filter_map(|k| self.get(k))
    }

    pub fn domain(&self, name: &str) -> Option<usize> {
        self.domains.iter().position(|d| d.name == name)
    }

    /// The position of a type in the order of their declarations, which
    /// gives its colour. None for a type that is not declared.
    pub fn type_at(&self, prefix: &str) -> Option<usize> {
        self.types.get(prefix).copied()
    }

    pub fn type_info(&self, prefix: &str) -> Option<&TypeInfo> {
        self.type_at(prefix).map(|i| &self.spec.types[i])
    }

    /// The words for a kind of relationship, read from its source or from
    /// its target.
    pub fn kind_label<'a>(&'a self, kind: &'a str, incoming: bool) -> &'a str {
        match self.spec.kinds.iter().find(|k| k.name == kind) {
            Some(k) if incoming => &k.incoming,
            Some(k) => &k.outgoing,
            None => kind,
        }
    }

    pub fn kind_at(&self, kind: &str) -> usize {
        self.spec.kinds.iter().position(|k| k.name == kind).unwrap_or(self.spec.kinds.len())
    }

    /// The rule that a relationship breaks, given its source and which of the
    /// source's it is.
    pub fn breach(&self, source: usize, link: usize) -> Option<&Problem> {
        let here = |p: &&Problem| p.field == Field::Relationship(link) && p.severity != Severity::Open;
        self.artifact(source).problems.iter().find(here)
    }

    /// A text in pieces, each with the artifact that it names, if it is the
    /// identifier of one, at whatever version.
    pub fn named(&self, text: &str) -> Vec<(String, Option<usize>)> {
        let within = |c: char| c.is_alphanumeric() || matches!(c, '-' | '.' | '_');
        let of = |word: &str| {
            let (key, version) = word.rsplit_once('-')?;
            let counts = !version.is_empty() && version.bytes().all(|b| b.is_ascii_digit());
            self.find(if counts { key } else { word })
        };
        let mut out: Vec<(String, Option<usize>)> = Vec::new();
        let mut add = |piece: &str, names: Option<usize>| match out.last_mut() {
            Some((t, None)) if names.is_none() => t.push_str(piece),
            _ if piece.is_empty() => {}
            _ => out.push((piece.to_string(), names)),
        };
        let mut rest = text;
        while let Some(start) = rest.find(within) {
            let end = rest[start..].find(|c| !within(c)).map_or(rest.len(), |e| start + e);
            // A full stop after it is the sentence's.
            let word = rest[start..end].trim_end_matches(['.', '-']);
            add(&rest[..start], None);
            add(word, of(word));
            add(&rest[start + word.len()..end], None);
            rest = &rest[end..];
        }
        add(rest, None);
        out
    }

    /// Whether an artifact carries a mark.
    pub fn marked(&self, i: usize, mark: &Mark) -> bool {
        let a = self.artifact(i);
        match mark {
            Mark::Breach => a.problems.iter().any(|p| p.severity != Severity::Open),
            Mark::Unmet => a.obligations.iter().any(|o| !o.met),
            Mark::New => a.change == Change::New,
            Mark::Altered => a.change == Change::Altered,
            Mark::Edited => a.change == Change::Edited,
            Mark::Affected => !a.affected_by.is_empty(),
            Mark::Conflict => {
                let conflicts = |l: &Link| l.kind == "conflictsWith";
                a.links.iter().any(conflicts)
                    || self.incoming[i].iter().any(|&(s, l)| conflicts(&self.artifact(s).links[l]))
            }
            Mark::Status(s) => a.status == *s,
        }
    }

    /// The marks that an artifact carries, its status apart.
    pub fn marks(&self, i: usize) -> Vec<Mark> {
        Mark::SHOWN.iter().filter(|m| self.marked(i, m)).cloned().collect()
    }

    /// The artifacts whose identifier or title holds the text, letter case
    /// aside: those that open with it first, then the others, then those that
    /// hold its words apart. All of them in document order if it is empty.
    pub fn offer(&self, text: &str) -> Vec<usize> {
        let text = text.trim().to_lowercase();
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut found: Vec<(u8, usize)> = self
            .small
            .iter()
            .enumerate()
            .filter_map(|(i, (id, title, _))| {
                let subid = id.split_once('-').map(|(_, s)| s).unwrap_or(id);
                let name = subid.split_once('.').map(|(_, s)| s).unwrap_or(subid);
                let rank = if id.starts_with(&text) || subid.starts_with(&text) || name.starts_with(&text) {
                    0
                } else if title.starts_with(&text) {
                    1
                } else if id.contains(&text) || title.contains(&text) {
                    2
                } else if words.iter().all(|w| id.contains(w) || title.contains(w)) {
                    3
                } else {
                    return None;
                };
                Some((rank, i))
            })
            .collect();
        found.sort();
        found.into_iter().map(|(_, i)| i).collect()
    }

    /// What a search finds: the artifacts that `offer` gives, then those
    /// whose text holds the words.
    pub fn search(&self, text: &str) -> Vec<Match> {
        let text = text.trim().to_lowercase();
        if text.is_empty() {
            return Vec::new();
        }
        let named = self.offer(&text);
        let mut seen = vec![false; self.small.len()];
        let mut out: Vec<Match> = named
            .into_iter()
            .map(|i| {
                seen[i] = true;
                Match { artifact: i, passage: None }
            })
            .collect();
        let words: Vec<&str> = text.split_whitespace().collect();
        for (i, (id, title, body)) in self.small.iter().enumerate() {
            if seen[i] || !words.iter().all(|w| body.contains(w) || title.contains(w) || id.contains(w)) {
                continue;
            }
            let at = body.find(&text).or_else(|| words.iter().filter_map(|w| body.find(w)).min());
            out.push(Match { artifact: i, passage: at.map(|at| passage(&self.artifact(i).text, body, at)) });
        }
        out
    }

    /// The artifact before or after one, in document order.
    pub fn beside(&self, key: &str, after: bool) -> Option<&str> {
        let i = self.find(key)?;
        let j = if after { i + 1 } else { i.checked_sub(1)? };
        self.spec.artifacts.get(j).map(|a| a.key.as_str())
    }

    /// The main file's path as the user's machine writes it: the root comes
    /// so (`/home/…`, or `D:\…` on Windows), and the main file as Git writes
    /// it. Where the page is not told the root, the path from the root.
    pub fn main_path(&self) -> String {
        let main = &self.spec.main;
        match self.spec.root.as_str() {
            "" => main.clone(),
            // Every absolute path of Unix starts with `/`, and none of Windows.
            root if root.starts_with('/') => format!("{}/{main}", root.trim_end_matches('/')),
            root => format!("{}\\{}", root.trim_end_matches('\\'), main.replace('/', "\\")),
        }
    }

    /// The address that opens `file`, a path from the root as Git writes it,
    /// at `line` in Visual Studio Code: `vscode://file/D:/…/docs/a.tex:12` on
    /// Windows. None where the page is not told the root.
    pub fn code_link(&self, file: &str, line: u32) -> Option<String> {
        if self.spec.root.is_empty() {
            return None;
        }
        // The path of an address takes `/` alone, and starts with one.
        let root = self.spec.root.replace('\\', "/");
        let lead = if root.starts_with('/') { "" } else { "/" };
        let path = format!("{lead}{}/{file}", root.trim_end_matches('/'));
        // What would end the path, or stand for another character.
        let path = path.replace('%', "%25").replace('#', "%23").replace('?', "%3F");
        Some(format!("vscode://file{path}:{line}"))
    }

    // IMP-UI.PROJECT-01: satisfy FDS-EDIT.SWITCH-02 partial: step 2, the entries of the menu of the project; page/navigator.rs shows them, and page/store.rs posts the choice
    /// The entries of the menu of the project, in order: those that switch
    /// the specification where the desktop client shows the page, the PDF in
    /// every client, and the skills for whoever has the repository at hand.
    pub fn project(&self) -> Vec<Entry> {
        let switches = self.spec.desktop.as_ref().map(|d| {
            let recent = (0..d.recent.len()).map(Entry::Recent);
            [Entry::Start, Entry::Open].into_iter().chain(recent).chain([Entry::Close])
        });
        // Their role counts alone: a build changes no source, and so it takes
        // no Git repository.
        let builds = self.spec.user.as_ref().is_none_or(|u| u.writes).then_some(Entry::Build);
        let skills = self.spec.skills.is_some().then_some(Entry::Skills);
        switches.into_iter().flatten().chain(builds).chain([Entry::Pdf]).chain(skills).collect()
    }
}

/// An entry of the menu of the project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A new specification.
    Start,
    /// A specification, by its main file.
    Open,
    /// The specification at that position among those opened last.
    Recent(usize),
    /// None: the client shows the page that it starts with.
    Close,
    /// The PDF, to build, or, while a build is under way, to end that.
    Build,
    /// The PDF, to download.
    Pdf,
    /// The skills for coding agents, to install and update.
    Skills,
}

impl Entry {
    /// What the menu says for it, or over those opened last.
    pub fn words(self) -> &'static str {
        match self {
            Entry::Start => "New specification…",
            Entry::Open => "Open specification…",
            Entry::Recent(_) => "Opened lately",
            Entry::Close => "Close",
            Entry::Build => "Build the PDF",
            Entry::Pdf => "Download the PDF",
            Entry::Skills => "Skills for coding agents…",
        }
    }
}

/// What the menu says for the build that is under way.
pub const STOP: &str = "Stop building the PDF";

/// A text in pieces, each with whether it is something that a search for
/// `query` looks for: the whole of it, or else each of its words.
pub fn marked(text: &str, query: &str) -> Vec<(String, bool)> {
    let small = |t: &str| t.chars().map(|c| c.to_lowercase().collect::<String>()).collect::<Vec<_>>();
    let (chars, lower) = (text.chars().collect::<Vec<_>>(), small(text));
    let whole = small(query.trim());
    let holds = |w: &[String], at: usize| !w.is_empty() && lower[at..].starts_with(w);
    let mut sought = vec![whole];
    if !(0..lower.len()).any(|i| holds(&sought[0], i)) {
        sought = query.split_whitespace().map(small).collect();
        sought.sort_by_key(|w| std::cmp::Reverse(w.len()));
    }
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut add = |piece: &[char], found: bool| match out.last_mut() {
        Some((t, f)) if *f == found => t.extend(piece),
        _ => out.push((piece.iter().collect(), found)),
    };
    let mut i = 0;
    while i < chars.len() {
        let n = sought.iter().find(|w| holds(w, i)).map(Vec::len);
        add(&chars[i..i + n.unwrap_or(1)], n.is_some());
        i += n.unwrap_or(1);
    }
    out
}

/// Some words of `text` around a place found in `small`, the same text in
/// small letters.
fn passage(text: &str, small: &str, at: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    // Counted in characters, since a small letter may take more bytes than
    // its capital. The few that become two characters move the place a
    // little.
    let at = small[..at].chars().count().min(chars.len());
    let mut start = at.saturating_sub(36);
    while start > 0 && start < at && !chars[start - 1].is_whitespace() {
        start += 1;
    }
    let words: String = chars[start..].iter().take(130).collect();
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if start > 0 { format!("…{words}") } else { words }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use reqman_api::{Desktop, KindInfo, Obligation, Recent, User};

    /// A small specification: needs, designs that satisfy them, and tests.
    pub fn sample() -> Index {
        let artifact = |id: &str, title: &str, links: &[(&str, &str)]| {
            let key = id.rsplit_once('-').unwrap().0;
            let (prefix, subid) = key.split_once('-').unwrap();
            Artifact {
                key: key.to_string(),
                id: id.to_string(),
                prefix: prefix.to_string(),
                domain: subid.split('.').next().unwrap().to_string(),
                title: title.to_string(),
                status: "draft".to_string(),
                section: format!("{}-{}", prefix.to_lowercase(), subid.split('.').next().unwrap().to_lowercase()),
                links: links
                    .iter()
                    .map(|(kind, to)| Link {
                        kind: kind.to_string(),
                        to: to.rsplit_once('-').unwrap().0.to_string(),
                        id: to.to_string(),
                    })
                    .collect(),
                text: format!("The text of {title}, which says more than its name."),
                ..Default::default()
            }
        };
        let mut artifacts = vec![
            artifact("NEED-POWER.START-01", "Cold start", &[]),
            artifact("NEED-POWER.STOP-01", "Clean stop", &[]),
            artifact("NEED-HEAT.LIMIT-02", "Heat limit", &[("trace", "NEED-POWER.START-01")]),
            artifact(
                "DES-POWER.CELL-01",
                "Cell stack",
                &[("satisfy", "NEED-POWER.START-01"), ("satisfy", "NEED-HEAT.LIMIT-02")],
            ),
            artifact("DES-HEAT.PUMP-01", "Coolant pump", &[("satisfy", "NEED-HEAT.LIMIT-02")]),
            artifact(
                "TEST-POWER.START-01",
                "Start at –20 °C",
                &[("verify", "NEED-POWER.START-01"), ("verify", "DES-POWER.CELL-01")],
            ),
        ];
        artifacts[1].obligations.push(Obligation {
            kind: "satisfy".into(),
            target: "DES".into(),
            of_type: true,
            ..Default::default()
        });
        artifacts[4].change = Change::New;
        let kind = |name: &str, outgoing: &str, incoming: &str| KindInfo {
            name: name.into(),
            outgoing: outgoing.into(),
            incoming: incoming.into(),
        };
        let ty = |prefix: &str, terminal| TypeInfo {
            prefix: prefix.into(),
            name: prefix.to_lowercase(),
            terminal,
            ..Default::default()
        };
        let section = |depth: usize, name: &str, title: &str, keys: &[&str]| SectionInfo {
            name: name.into(),
            title: title.into(),
            depth,
            artifacts: keys.iter().map(|k| k.to_string()).collect(),
            ..Default::default()
        };
        Index::new(Spec {
            types: vec![ty("NEED", false), ty("DES", false), ty("TEST", true)],
            kinds: vec![
                kind("satisfy", "satisfies", "satisfied by"),
                kind("verify", "verifies", "verified by"),
                kind("trace", "traces to", "traced by"),
            ],
            sections: vec![
                section(1, "needs", "Needs", &[]),
                section(2, "need-power", "Power", &["NEED-POWER.START", "NEED-POWER.STOP"]),
                section(2, "need-heat", "Heat", &["NEED-HEAT.LIMIT", "DES-POWER.CELL"]),
                section(2, "need-more", "More", &[]),
                section(1, "tests", "Tests", &[]),
            ],
            artifacts,
            ..Default::default()
        })
    }

    #[test]
    fn a_section_knows_what_holds_it_and_what_it_holds() {
        let ix = sample();
        let path = |name: &str| ix.section_path(name).iter().map(|s| s.title.clone()).collect::<Vec<_>>();
        assert_eq!(path("need-heat"), ["Needs", "Heat"]);
        assert_eq!(path("tests"), ["Tests"]);
        assert!(path("gone").is_empty());
        let below = |name: &str| ix.below(name).map(|a| a.key.as_str()).collect::<Vec<_>>();
        assert_eq!(below("needs"), ["NEED-POWER.START", "NEED-POWER.STOP", "NEED-HEAT.LIMIT", "DES-POWER.CELL"]);
        assert_eq!(below("need-power"), ["NEED-POWER.START", "NEED-POWER.STOP"]);
        assert!(below("tests").is_empty() && below("gone").is_empty());
    }

    #[test]
    fn links_are_read_from_both_ends() {
        let ix = sample();
        let start = ix.find("NEED-POWER.START").unwrap();
        let from: Vec<&str> = ix.incoming(start).iter().map(|&(s, _)| ix.artifact(s).key.as_str()).collect();
        assert_eq!(from, ["NEED-HEAT.LIMIT", "DES-POWER.CELL", "TEST-POWER.START"]);
        assert_eq!(ix.kind_label("satisfy", true), "satisfied by");
        assert_eq!(ix.kind_label("satisfy", false), "satisfies");
        assert_eq!(ix.type_at("DES"), Some(1));
        assert_eq!(ix.type_at("IDEA"), None);
        assert_eq!(ix.beside("NEED-POWER.STOP", true), Some("NEED-HEAT.LIMIT"));
        assert_eq!(ix.beside("NEED-POWER.START", false), None);
    }

    #[test]
    fn domains_take_the_title_of_a_section_of_their_own() {
        let ix = sample();
        let names: Vec<(&str, &str, usize)> =
            ix.domains.iter().map(|d| (d.name.as_str(), d.title.as_str(), d.artifacts.len())).collect();
        assert_eq!(names, [("HEAT", "", 2), ("POWER", "Power", 4)]);
    }

    #[test]
    fn a_search_looks_at_names_first_and_then_at_texts() {
        let ix = sample();
        let keys =
            |found: Vec<usize>| -> Vec<String> { found.into_iter().map(|i| ix.artifact(i).key.clone()).collect() };
        assert_eq!(keys(ix.offer("start")), ["NEED-POWER.START", "TEST-POWER.START"]);
        assert_eq!(keys(ix.offer("stack")), ["DES-POWER.CELL"]);
        assert_eq!(keys(ix.offer("stack des")), ["DES-POWER.CELL"]);
        assert_eq!(ix.offer("").len(), 6);
        let found = ix.search("says MORE");
        assert_eq!(found.len(), 6);
        assert!(found[0].passage.as_deref().unwrap().contains("which says more"), "{found:?}");
        assert_eq!(ix.search("cold")[0].passage, None);
        assert!(ix.search("  ").is_empty());
        // Letters whose small forms are longer.
        let text = format!("{} word", "İ".repeat(60));
        let small = text.to_lowercase();
        assert!(passage(&text, &small, small.find("word").unwrap()).len() < text.len() + 4);
    }

    #[test]
    fn a_search_marks_what_it_found() {
        let of = |text: &str, query: &str| {
            marked(text, query).into_iter().map(|(t, f)| if f { format!("[{t}]") } else { t }).collect::<String>()
        };
        assert_eq!(
            of("What each Offered artifact shows", " offered  artifact "),
            "What each [Offered] [artifact] shows"
        );
        assert_eq!(of("What each offered artifact shows", "offered Artifact"), "What each [offered artifact] shows");
        assert_eq!(of("One artifact", "artifact one"), "[One] [artifact]");
        assert_eq!(of("Nothing", "else"), "Nothing");
        assert_eq!(of("Words", "  "), "Words");
        assert_eq!(of("", "x"), "");
        assert_eq!(of("İstanbul and more", "MORE"), "İstanbul and [more]");
    }

    #[test]
    fn a_text_names_artifacts_at_any_version() {
        let ix = sample();
        let of = |text: &str| -> String {
            let piece = |(t, at): (String, Option<usize>)| match at {
                Some(i) => format!("[{t}={}]", ix.artifact(i).title),
                None => t,
            };
            ix.named(text).into_iter().map(piece).collect()
        };
        assert_eq!(
            of(
                "satisfy relationship to NEED-HEAT.LIMIT-01, an earlier version; the current one is NEED-HEAT.LIMIT-02."
            ),
            "satisfy relationship to [NEED-HEAT.LIMIT-01=Heat limit], an earlier version; the current one is \
             [NEED-HEAT.LIMIT-02=Heat limit]."
        );
        assert_eq!(
            of("DES-POWER.CELL → (DES-HEAT.PUMP-01)"),
            "[DES-POWER.CELL=Cell stack] → ([DES-HEAT.PUMP-01=Coolant pump])"
        );
        // What only holds a name is not one, nor is what no artifact has.
        for plain in ["MY-DES-POWER.CELL-01", "DES-POWER.CELLS-01", "NEED-GONE-01 – none…", "-", "", "a--b. ..", "é-01"]
        {
            assert_eq!(of(plain), plain);
        }
    }

    #[test]
    fn a_relationship_has_the_problem_that_names_it() {
        let mut spec = sample().spec;
        let problem =
            |field, severity| Problem { field, severity, message: format!("{field:?}"), ..Default::default() };
        spec.artifacts[3].problems = vec![
            problem(Field::Title, Severity::Breach),
            problem(Field::Relationship(0), Severity::Open),
            problem(Field::Relationship(1), Severity::Blocking),
        ];
        let ix = Index::new(spec);
        assert_eq!(ix.breach(3, 1).unwrap().message, "Relationship(1)");
        assert_eq!((ix.breach(3, 0), ix.breach(4, 0)), (None, None));
    }

    #[test]
    fn a_reader_writes_nothing() {
        let mut ix = sample();
        // Whoever runs the editor for themselves has no role in it.
        assert!(ix.writes());
        for writes in [true, false] {
            ix.spec.user = Some(User { writes, ..Default::default() });
            assert_eq!(ix.writes(), writes);
        }
    }

    // IMP-TEST.NOREPO-02: satisfy TC-ARCH.NOREPO-02 partial: step 1, the page offers no edit of a specification outside Git
    #[test]
    fn nobody_writes_a_specification_outside_git() {
        let mut ix = sample();
        ix.spec.read_only = Some("Edits need a Git repository.".into());
        assert!(!ix.writes());
        ix.spec.user = Some(User { writes: true, ..Default::default() });
        assert!(!ix.writes());
    }

    #[test]
    fn paths_are_written_as_the_users_machine_writes_them() {
        let mut ix = sample();
        ix.spec.main = "docs/main.tex".into();
        // A shared page is not told where the files lie.
        assert_eq!((ix.main_path(), ix.code_link("src/a.rs", 3)), ("docs/main.tex".into(), None));
        for (root, main, link) in [
            ("/home/user/spec", "/home/user/spec/docs/main.tex", "vscode://file/home/user/spec/src/a.rs:3"),
            (r"D:\work\spec", r"D:\work\spec\docs\main.tex", "vscode://file/D:/work/spec/src/a.rs:3"),
            // The roots of the file systems, and a share on a network.
            ("/", "/docs/main.tex", "vscode://file/src/a.rs:3"),
            (r"D:\", r"D:\docs\main.tex", "vscode://file/D:/src/a.rs:3"),
            (r"\\host\share", r"\\host\share\docs\main.tex", "vscode://file//host/share/src/a.rs:3"),
        ] {
            ix.spec.root = root.into();
            assert_eq!((ix.main_path(), ix.code_link("src/a.rs", 3)), (main.into(), Some(link.into())), "{root}");
        }
        // Characters that would end the path of an address, or stand for others.
        ix.spec.root = "/home/user/50% #2?".into();
        assert_eq!(ix.code_link("a.rs", 1).unwrap(), "vscode://file/home/user/50%25 %232%3F/a.rs:1");
    }

    // IMP-TEST.PROJECT-01: satisfy TC-EDIT.SWITCH-02 partial: steps 1 and 7, the entries of the menu with and without the desktop client
    // IMP-TEST.BUILDENTRY-01: satisfy TC-VIEW.BUILDPDF-01 partial: of step 9, that a reader is offered no build
    #[test]
    fn the_menu_switches_specifications_in_the_desktop_client_alone() {
        let mut ix = sample();
        // In a web browser, or for somebody signed in to a shared editor.
        assert_eq!(ix.project(), [Entry::Build, Entry::Pdf]);
        // The server offers the skills in a repository, to its own user alone.
        ix.spec.skills = Some(vec![]);
        assert_eq!(ix.project(), [Entry::Build, Entry::Pdf, Entry::Skills]);
        ix.spec.skills = None;
        ix.spec.user = Some(User { writes: true, ..Default::default() });
        // No repository keeps an author from edits, and not from a build.
        ix.spec.read_only = Some("It lies in none.".into());
        assert_eq!(ix.project(), [Entry::Build, Entry::Pdf]);
        ix.spec.user = Some(User::default());
        assert_eq!(ix.project(), [Entry::Pdf]);
        (ix.spec.user, ix.spec.read_only) = (None, None);
        ix.spec.desktop = Some(Desktop::default());
        assert_eq!(ix.project(), [Entry::Start, Entry::Open, Entry::Close, Entry::Build, Entry::Pdf]);
        let recent = |title: &str| Recent { title: title.into(), path: format!("/specs/{title}/docs/main.tex") };
        ix.spec.desktop = Some(Desktop { recent: vec![recent("b"), recent("c")] });
        assert_eq!(
            ix.project(),
            [Entry::Start, Entry::Open, Entry::Recent(0), Entry::Recent(1), Entry::Close, Entry::Build, Entry::Pdf]
        );
    }

    #[test]
    fn marks_say_what_stands_out() {
        let ix = sample();
        assert_eq!(ix.marks(1), [Mark::Unmet]);
        assert_eq!(ix.marks(4), [Mark::New]);
        assert!(ix.marked(0, &Mark::Status("draft".into())));
        assert!(ix.marks(0).is_empty());
    }
}

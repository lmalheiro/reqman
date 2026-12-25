//! The diagrams that the text editor inserts at the cursor: their LaTeX, the
//! key of each, and the package that it takes.

// IMP-UI.SNIPPETS-01: satisfy FDS-EDIT.INSERT-01 partial: the texts of step 2, and the keys and the packages of steps 1 and 4; body.rs holds the menu and inserts them

/// A kind of diagram that can be inserted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Snippet {
    Local,
    Domain,
    Class,
    Package,
    Sequence,
}

/// The artifact that a local diagram is drawn around, and whose domain the
/// diagram of a domain shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Around {
    pub id: String,
    /// Whether the text is that artifact's own body, where `\reqid` names it
    /// whatever its version. The text of a section starts from its first
    /// artifact.
    pub own: bool,
    /// Whether the files hold it already.
    pub saved: bool,
}

/// What an insertion puts into the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inserted {
    pub text: String,
    /// The first words of it that the author will want to change.
    pub select: String,
}

const CLASS: &str = include_str!("snippets/class.tex");
const PACKAGE: &str = include_str!("snippets/package.tex");
const SEQUENCE: &str = include_str!("snippets/sequence.tex");

impl Snippet {
    pub const ALL: [Snippet; 5] =
        [Snippet::Local, Snippet::Domain, Snippet::Class, Snippet::Package, Snippet::Sequence];

    pub fn name(self) -> &'static str {
        match self {
            Snippet::Local => "Local diagram",
            Snippet::Domain => "Diagram of the domain",
            Snippet::Class => "Class diagram",
            Snippet::Package => "Package diagram",
            Snippet::Sequence => "Sequence diagram",
        }
    }

    /// What it shows, as the menu says beside its name.
    pub fn shows(self) -> &'static str {
        match self {
            Snippet::Local => "the artifacts around this one",
            Snippet::Domain => "all the artifacts of its domain",
            Snippet::Class => "two classes, and what joins them",
            Snippet::Package => "two packages, one of which uses the other",
            Snippet::Sequence => "three objects, and the calls between them",
        }
    }

    /// The letter that inserts it, with Alt and Shift.
    pub fn letter(self) -> char {
        match self {
            Snippet::Local => 'L',
            Snippet::Domain => 'D',
            Snippet::Class => 'C',
            Snippet::Package => 'P',
            Snippet::Sequence => 'S',
        }
    }

    /// The snippet of a key, as the browser names the key itself (`KeyL`),
    /// whatever the layout writes with Alt and Shift.
    pub fn of_code(code: &str) -> Option<Snippet> {
        let letter = code.strip_prefix("Key")?;
        Snippet::ALL.into_iter().find(|s| letter.len() == 1 && letter.starts_with(s.letter()))
    }

    /// The package whose macros it takes.
    pub fn package(self) -> &'static str {
        match self {
            Snippet::Local | Snippet::Domain => "reqman",
            Snippet::Class | Snippet::Package => "reqman-uml",
            Snippet::Sequence => "pgf-umlsd",
        }
    }

    /// Why it cannot be inserted, if it cannot: the main file loads no package
    /// for it, or it shows artifacts and there is none to start from.
    pub fn hindrance(self, packages: &[String], around: Option<&Around>) -> Option<String> {
        if !packages.iter().any(|p| p == self.package()) {
            return Some(format!("The main file does not load the package {}.", self.package()));
        }
        let of = around.filter(|a| parts(&a.id).is_some());
        match (self, of) {
            (Snippet::Local | Snippet::Domain, None) => Some("It needs an artifact to start from.".to_string()),
            (Snippet::Local, Some(a)) if !a.saved => Some("It needs the artifact saved first.".to_string()),
            _ => None,
        }
    }

    /// Its LaTeX, in a text that has something to do with `around`.
    pub fn insert(self, around: Option<&Around>) -> Option<Inserted> {
        let of = around.and_then(|a| parts(&a.id));
        let label = of.as_ref().map_or_else(|| "new".to_string(), |(_, label)| label.clone());
        Some(match self {
            Snippet::Local => {
                of?;
                let id = around.filter(|a| !a.own).map_or("\\reqid", |a| a.id.as_str());
                let caption = format!("The artifacts around {id}");
                Inserted { text: format!("\\localreqdiagram*{{{label}-around}}{{{id}}}{{{caption}}}"), select: caption }
            }
            Snippet::Domain => {
                let (domain, _) = of?;
                let caption = format!("The artifacts of {domain}");
                Inserted { text: format!("\\reqdomaindiagram{{{domain}}}{{{caption}}}"), select: caption }
            }
            Snippet::Class => filled(CLASS, &label, "Notebook"),
            Snippet::Package => filled(PACKAGE, &label, "what the writer sees"),
            Snippet::Sequence => filled(SEQUENCE, &label, "Writer"),
        })
    }
}

/// A template with its label. Built on Windows, the program took it in as Git
/// wrote it there; its lines end in `\n` alone here, since the place of
/// `select` counts every character.
fn filled(template: &str, label: &str, select: &str) -> Inserted {
    let text = template.trim_end().replace("\r\n", "\n").replace("@LABEL@", label);
    Inserted { text, select: select.to_string() }
}

/// The domain of an identifier, and the label that its diagrams start with.
/// The label names files, and holds letters, digits and hyphens alone.
fn parts(id: &str) -> Option<(String, String)> {
    let (kind, rest) = id.split_once('-')?;
    let (subid, _version) = rest.rsplit_once('-')?;
    let domain = subid.split('.').next().filter(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_alphanumeric()))?;
    let label = format!("{kind}-{subid}").to_ascii_lowercase().replace(|c: char| !c.is_ascii_alphanumeric(), "-");
    (!kind.is_empty()).then(|| (domain.to_string(), label))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn around(id: &str, own: bool, saved: bool) -> Around {
        Around { id: id.to_string(), own, saved }
    }

    fn own() -> Around {
        around("DES-STORE.WRITE.FAST-02", true, true)
    }

    #[test]
    fn a_diagram_is_that_of_the_artifact_or_of_its_domain() {
        let local = Snippet::Local.insert(Some(&own())).unwrap();
        assert_eq!(
            local.text,
            "\\localreqdiagram*{des-store-write-fast-around}{\\reqid}{The artifacts around \\reqid}"
        );
        let first = around("DES-STORE.WRITE.FAST-02", false, true);
        assert_eq!(
            Snippet::Local.insert(Some(&first)).unwrap().text,
            "\\localreqdiagram*{des-store-write-fast-around}{DES-STORE.WRITE.FAST-02}\
             {The artifacts around DES-STORE.WRITE.FAST-02}"
        );
        let domain = Snippet::Domain.insert(Some(&own())).unwrap();
        assert_eq!(domain.text, "\\reqdomaindiagram{STORE}{The artifacts of STORE}");
        let (empty, half) = (around("", true, true), around("DES-", true, true));
        for none in [None, Some(&empty), Some(&half)] {
            assert_eq!((Snippet::Local.insert(none), Snippet::Domain.insert(none)), (None, None));
            assert!(Snippet::Class.insert(none).unwrap().text.contains("fig:new-classes"));
        }
    }

    #[test]
    fn each_has_what_it_should_and_selects_what_it_holds() {
        for snippet in Snippet::ALL {
            let i = snippet.insert(Some(&own())).unwrap();
            assert!(i.text.contains(&i.select) && !i.text.contains(['@', '\r']) && !i.text.ends_with('\n'), "{i:?}");
        }
        let text = |s: Snippet| s.insert(Some(&own())).unwrap().text;
        let count = |s: Snippet, what: &str| text(s).matches(what).count();
        assert_eq!(count(Snippet::Class, "\\begin{umlclass}"), 2);
        // A public and a private field in each, and what joins the two.
        assert!(count(Snippet::Class, "\\- ") == 2 && count(Snippet::Class, "\\+ ") >= 4);
        assert!(text(Snippet::Class).contains("\\umlhas") && text(Snippet::Class).contains("\\umluses"));
        assert_eq!(count(Snippet::Package, "\\umlpackage"), 2);
        assert_eq!(count(Snippet::Sequence, "\\newinst") + count(Snippet::Sequence, "\\newthread"), 3);
        for call in ["\\begin{call}", "\\begin{callself}", "\\mess"] {
            assert!(text(Snippet::Sequence).contains(call), "{call}");
        }
    }

    #[test]
    fn a_template_loses_the_line_ends_of_windows() {
        let text = |end: &str| filled(&["A", "  @LABEL@", "", "B", ""].join(end), "des-x", "B").text;
        assert_eq!(text("\n"), "A\n  des-x\n\nB");
        assert_eq!(text("\r\n"), text("\n"));
    }

    #[test]
    fn an_entry_says_why_it_is_not_offered() {
        let packages = ["reqman".to_string(), "reqman-uml".to_string()];
        let own = own();
        let why = Snippet::Sequence.hindrance(&packages, Some(&own)).unwrap();
        assert!(why.contains("pgf-umlsd"), "{why}");
        assert_eq!(Snippet::Class.hindrance(&packages, None), None);
        assert_eq!(Snippet::Local.hindrance(&packages, Some(&own)), None);
        assert!(Snippet::Local.hindrance(&packages, None).is_some());
        let new = Around { saved: false, ..own };
        assert!(Snippet::Local.hindrance(&packages, Some(&new)).is_some_and(|w| w.contains("saved")));
        assert_eq!(Snippet::Domain.hindrance(&packages, Some(&new)), None);
    }

    #[test]
    fn a_key_is_known_by_where_it_is() {
        assert_eq!(Snippet::of_code("KeyL"), Some(Snippet::Local));
        assert_eq!((Snippet::of_code("KeyX"), Snippet::of_code("Digit1"), Snippet::of_code("Key")), (None, None, None));
        let mut letters: Vec<char> = Snippet::ALL.iter().map(|s| s.letter()).collect();
        letters.sort_unstable();
        letters.dedup();
        assert_eq!(letters.len(), Snippet::ALL.len());
    }
}

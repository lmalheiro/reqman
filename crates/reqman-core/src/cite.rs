//! The matching of citations in a line of text, without reading files
//! (ADR-CODE.CITATIONS-02): implementation markers, test names in the form
//! that the project sets, and any other occurrence of an identifier.

// IMP-CORE.CITE-01: satisfy FDS-CODE.SCAN-02 steps 2 to 4: the patterns for identifiers, markers and test names, applied line by line

use crate::ident::{Ident, find_idents};
use crate::model::RelKind;
use serde::{Serialize, Serializer};
use std::collections::HashMap;

impl Serialize for RelKind {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.name())
    }
}

impl Serialize for crate::ident::Key {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl Serialize for Ident {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

/// The kind of a citation (FRE-IMPACT.CITEDETAIL-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CiteKind {
    Marker,
    TestName,
    Mention,
}

/// What an implementation marker declares (FRE-CODE.MARKERS-01).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MarkerInfo {
    /// The marker's own identifier, of a type whose role is implementation.
    pub id: Ident,
    pub rel: RelKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A citation of an artifact at a line of a file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Citation {
    pub file: String,
    pub line: u32,
    pub kind: CiteKind,
    /// The identifier cited, with the version it cites.
    pub cited: Ident,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marker: Option<MarkerInfo>,
}

/// The leaders of a comment that comes first on its line: two slashes, a
/// hash sign, two hyphens, a semicolon or a percent sign (FDS-CODE.SCAN-02).
pub const COMMENT_LEADERS: [&str; 5] = ["//", "#", "--", ";", "%"];

/// The implementation marker that a line holds, if it holds one: a comment
/// alone on its line, whose text is an identifier of an implementation type,
/// a colon, a relationship kind, a target and an optional note.
pub fn parse_marker(
    line: &str,
    implementation_prefixes: &[String],
) -> Option<(MarkerInfo, Ident)> {
    let t = line.trim_start();
    let rest = COMMENT_LEADERS.iter().find_map(|l| t.strip_prefix(l))?;
    let rest = rest.trim_start_matches(['/', '!', '#', '-', '%', ';']).trim();
    let (id_text, after) = rest.split_once(':')?;
    let id = Ident::parse(id_text.trim()).ok()?;
    if !implementation_prefixes.contains(&id.key.prefix) {
        return None;
    }
    let after = after.trim();
    let (rel_text, after) = after.split_once(char::is_whitespace)?;
    let rel = RelKind::parse(rel_text)?;
    let after = after.trim_start();
    let (target_text, note) = match after.split_once(char::is_whitespace) {
        Some((t, n)) => (t, Some(n.trim().to_string()).filter(|n| !n.is_empty())),
        None => (after, None),
    };
    let target = Ident::parse(target_text.trim_end_matches(['.', ','])).ok()?;
    Some((MarkerInfo { id, rel, note }, target))
}

/// The test names that cite artifacts, in the form the project sets.
#[derive(Clone, Debug, Default)]
pub struct TestNames {
    names: HashMap<String, Ident>,
}

impl TestNames {
    /// A test name in a form with `{prefix}`, `{subid}` and `{version}`,
    /// written in small letters with dots as underscores.
    pub fn render(form: &str, id: &Ident) -> String {
        form.replace("{prefix}", &id.key.prefix.to_lowercase())
            .replace("{subid}", &id.key.subid.to_lowercase().replace('.', "_"))
            .replace("{version}", &format!("{:02}", id.version))
    }

    pub fn new<'a>(form: &str, ids: impl IntoIterator<Item = &'a Ident>) -> TestNames {
        TestNames {
            names: ids
                .into_iter()
                .map(|id| (TestNames::render(form, id), id.clone()))
                .collect(),
        }
    }

    fn lookup(&self, token: &str) -> Option<&Ident> {
        self.names.get(token)
    }
}

/// The citations on one line of a file.
pub fn scan_line(
    file: &str,
    line_no: u32,
    line: &str,
    declared: &dyn Fn(&str) -> bool,
    implementation_prefixes: &[String],
    tests: Option<&TestNames>,
) -> Vec<Citation> {
    let mut out = Vec::new();
    let mut skip_spans: Vec<(usize, usize)> = Vec::new();
    if let Some((marker, target)) = parse_marker(line, implementation_prefixes) {
        // The marker's identifier and its target are the marker itself, not
        // mentions.
        let mut claimed = 0;
        for f in find_idents(line) {
            if claimed < 2 && (f.ident == marker.id || f.ident == target) {
                skip_spans.push((f.start, f.end));
                claimed += 1;
            }
        }
        out.push(Citation {
            file: file.to_string(),
            line: line_no,
            kind: CiteKind::Marker,
            cited: target,
            marker: Some(marker),
        });
    }
    for f in find_idents(line) {
        if skip_spans.iter().any(|&(s, e)| s == f.start && e == f.end) {
            continue;
        }
        if declared(&f.ident.key.prefix) {
            out.push(Citation {
                file: file.to_string(),
                line: line_no,
                kind: CiteKind::Mention,
                cited: f.ident,
                marker: None,
            });
        }
    }
    if let Some(tests) = tests {
        for token in line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if token.is_empty() {
                continue;
            }
            if let Some(id) = tests.lookup(token) {
                out.push(Citation {
                    file: file.to_string(),
                    line: line_no,
                    kind: CiteKind::TestName,
                    cited: id.clone(),
                    marker: None,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn impls() -> Vec<String> {
        vec!["IMPX".to_string()]
    }

    #[test]
    fn markers_in_several_languages() {
        for line in [
            "    // IMPX-A.B-01: satisfy DES-C-02 the note",
            "# IMPX-A.B-01: satisfy DES-C-02 the note",
            "-- IMPX-A.B-01: satisfy DES-C-02 the note",
            "%% IMPX-A.B-01: satisfy DES-C-02 the note",
        ] {
            let (m, target) = parse_marker(line, &impls()).expect(line);
            assert_eq!(m.id.to_string(), "IMPX-A.B-01");
            assert_eq!(m.rel, RelKind::Satisfy);
            assert_eq!(target.to_string(), "DES-C-02");
            assert_eq!(m.note.as_deref(), Some("the note"));
        }
        assert!(parse_marker("let x = 1; // IMPX-A.B-01: satisfy DES-C-02", &impls()).is_none());
        assert!(parse_marker("// IMPX-A.B-01: implements DES-C-02", &impls()).is_none());
    }

    #[test]
    fn a_line_with_a_marker_and_a_mention() {
        let declared = |p: &str| p == "DES" || p == "IMPX";
        let line = "// IMPX-A-01: satisfy DES-C-02 see also DES-D-01";
        let cites = scan_line("f.rs", 3, line, &declared, &impls(), None);
        assert_eq!(cites.len(), 2);
        assert_eq!(cites[0].kind, CiteKind::Marker);
        assert_eq!(cites[1].kind, CiteKind::Mention);
        assert_eq!(cites[1].cited.to_string(), "DES-D-01");
    }

    #[test]
    fn test_names_in_the_project_form() {
        let id = Ident::parse("TST-MODEL.IDENT-02").unwrap();
        let tests = TestNames::new("{prefix}_{subid}_{version}", [&id]);
        let declared = |_: &str| false;
        let cites = scan_line("t.rs", 1, "fn tst_model_ident_02() {", &declared, &[], Some(&tests));
        assert_eq!(cites.len(), 1);
        assert_eq!(cites[0].kind, CiteKind::TestName);
    }
}

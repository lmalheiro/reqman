//! The domain overview, which the toolchain draws of the whole specification:
//! how many artifacts of each type each domain holds, and how many
//! relationships join the domains. And the diagram of a domain: its artifacts
//! and the relationships between them (FDS-VIEW.DOCDOMAIN-01). And a local
//! diagram: the artifacts that it names, or what lies around them
//! (FDS-EDIT.INSERT-01).
//!
//! In the document, the post-processor writes them from what LaTeX noted of
//! the artifacts. Here the same program writes them from what the editor
//! holds, so that they are the document's pictures, as the specification is
//! now.

// IMP-EDITOR.DOCDOMAIN-01: satisfy FDS-VIEW.DOCDOMAIN-01 partial: what a client draws of step 5, from the editor's state; the package and the post-processor, under docs/tools, do the rest
// IMP-EDITOR.LOCALDIAGRAM-01: satisfy FDS-EDIT.INSERT-01 partial: step 5, the local diagrams from the editor's state; their prologue is in drawing.rs, and steps 1 to 4 are in reqman-ui

use reqman_core::State;
use reqman_core::model::{Artifact, RelKind};
use reqman_import::convert::{self, Local};
use std::path::Path;

/// The toolchain's post-processor. The editor has its own copy: a program
/// that comes with a specification does not run because someone reads that. A
/// new specification starts with a copy of it, for its builds.
pub(crate) const REPORT: &str = include_str!("../../../docs/tools/reqman-report.py");

/// Has it draw the overview, and nothing else.
const PROGRAM: &str = include_str!("overview.py");

/// The file where that says why there is no picture.
pub const WHY: &str = "why.txt";

/// A kind of relationship, as the post-processor writes it: one of them in
/// words.
pub(crate) fn kind(kind: RelKind) -> &'static str {
    if kind == RelKind::ConflictsWith { "conflicts with" } else { kind.name() }
}

/// What the pictures show of a specification, as JSON.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overview(String);

/// What the card of an artifact shows in a domain's diagram, or in a local
/// one, besides its identifier and status.
pub struct Card {
    /// As LaTeX.
    pub title: String,
    /// Whether all its obligations are met, where it has any.
    pub met: Option<bool>,
    /// Its stereotype, which colours its card in a local diagram.
    pub stereotype: String,
}

impl Overview {
    /// In document order, which the post-processor has the artifacts in.
    pub fn of(st: &State) -> Overview {
        Overview(Self::given(st).to_string())
    }

    /// The diagrams of `domains` and the local diagrams `locals` too, and the
    /// overview where `overview` says so.
    pub fn with_domains(
        st: &State,
        overview: bool,
        domains: &[String],
        locals: &[Local],
        card: &dyn Fn(&Artifact) -> Card,
    ) -> Overview {
        let mut given = Self::given(st);
        let cards: serde_json::Map<String, serde_json::Value> = st
            .artifacts_in_order()
            .iter()
            .map(|a| {
                let Card { title, met, stereotype } = card(a);
                let shown = serde_json::json!({
                    "title": title, "status": a.status.name(), "met": met, "stereotype": stereotype,
                });
                (a.id.to_string(), shown)
            })
            .collect();
        given["cards"] = cards.into();
        given["domains"] = domains.into();
        let locals: Vec<serde_json::Value> =
            locals.iter().map(|l| serde_json::json!({ "label": l.label, "ids": l.ids, "star": l.star })).collect();
        given["locals"] = locals.into();
        given["overview"] = overview.into();
        Overview(given.to_string())
    }

    /// What the toolchain's own pictures in a drawing show, if it has any: the
    /// domain overview, the diagrams of domains and the local diagrams. `id` is
    /// what `\reqid` stands for in the drawing, in an artifact's body.
    pub fn drawn(source: &str, id: Option<&str>, st: &State, card: &dyn Fn(&Artifact) -> Card) -> Option<Overview> {
        let overview = convert::holds(source, convert::OVERVIEW);
        let domains = convert::domains(source);
        let mut locals = convert::locals(source);
        for ids in locals.iter_mut().map(|l| &mut l.ids) {
            ids.retain(|i| i != "\\reqid" || id.is_some());
            ids.iter_mut().filter(|i| *i == "\\reqid").for_each(|i| *i = id.unwrap_or_default().to_string());
        }
        locals.retain(|l| !l.ids.is_empty());
        if domains.is_empty() && locals.is_empty() {
            return overview.then(|| Overview::of(st));
        }
        Some(Overview::with_domains(st, overview, &domains, &locals, card))
    }

    fn given(st: &State) -> serde_json::Value {
        let artifacts = st.artifacts_in_order();
        let ids: Vec<String> = artifacts.iter().map(|a| a.id.to_string()).collect();
        let relationships = artifacts.iter().flat_map(|a| a.relationships.iter().map(|r| (&a.id, r)));
        let links: Vec<[String; 3]> =
            relationships.map(|(from, r)| [from.to_string(), kind(r.kind).to_string(), r.target.to_string()]).collect();
        let types = &st.project.types;
        let names: Vec<&str> = types.iter().map(|t| t.prefix.as_str()).collect();
        let terminal: Vec<&str> = types.iter().filter(|t| t.terminal).map(|t| t.prefix.as_str()).collect();
        serde_json::json!({ "artifacts": ids, "links": links, "types": names, "terminal": terminal })
    }

    pub fn json(&self) -> &str {
        &self.0
    }

    /// Puts what the program needs into the directory where it will run, and
    /// says what it is called there.
    pub fn lay_out(&self, dir: &Path) -> std::io::Result<&'static str> {
        std::fs::write(dir.join("reqman-report.py"), REPORT)?;
        std::fs::write(dir.join("overview.json"), &self.0)?;
        std::fs::write(dir.join("overview.py"), PROGRAM)?;
        Ok("overview.py")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Stdio;

    #[test]
    fn arrows_keep_their_labels_beside_a_domain_that_stands_alone() {
        let given = serde_json::json!({
            "artifacts": ["ABC-ONE.X-01", "DES-TWO.X-01", "DES-THREE.X-01", "ABC-ALONE.X-01"],
            "links": [
                ["DES-TWO.X-01", "satisfy", "ABC-ONE.X-01"],
                ["DES-THREE.X-01", "satisfy", "ABC-ONE.X-01"],
            ],
            "types": ["ABC", "DES"],
            "terminal": [],
        });
        let dir = tempfile::tempdir().unwrap();
        let program = Overview(given.to_string()).lay_out(dir.path()).unwrap();
        let ran = reqman_git::programs::command("python3")
            .args(["-B", program])
            .current_dir(dir.path())
            .stdout(Stdio::null())
            .status();
        let why = std::fs::read_to_string(dir.path().join(WHY)).unwrap_or_default();
        if ran.is_err() || why.ends_with("which is not on this machine.") {
            return eprintln!("Not checked: {why}");
        }
        let picture = std::fs::read_to_string(dir.path().join("drawing-overview-tikz.tikz")).unwrap();
        let arrows = picture.lines().filter(|l| l.starts_with("\\draw[link"));
        let places: Vec<&str> = arrows.map(|l| l.split("node[count] at ").nth(1).unwrap()).collect();
        assert!(places.len() == 2 && places[0] != places[1], "{places:?}");
    }

    /// The cards of a part of a domain's diagram: the identifier that each
    /// leads to, and its centre.
    fn cards(picture: &str) -> Vec<(String, f64, f64)> {
        let card = |l: &str| {
            let rest = l.strip_prefix("\\node[inner sep=0pt] at (")?;
            let (place, rest) = rest.split_once(") {\\hyperlink{req:")?;
            let (x, y) = place.split_once(", ")?;
            Some((rest.split_once('}')?.0.to_string(), x.parse().ok()?, y.parse().ok()?))
        };
        picture.lines().filter_map(card).collect()
    }

    // IMP-TEST.DOCDOMAIN-01: satisfy TC-VIEW.DOCDOMAIN-01 partial: steps 1, 3 and 5 on what the post-processor writes, and the links of step 2; step 4 is in tests/drawing.rs
    #[test]
    fn a_domain_is_drawn_in_columns_and_parts_and_counts_what_leads_out() {
        let mut ids = vec!["ABC-ONE.A-01".to_string(), "ABC-ONE.B-01".into(), "ABC-TWO.C-01".into()];
        let mut links = vec![
            ["DES-ONE.A0-01", "satisfy", "ABC-TWO.C-01"].map(String::from),
            ["CHK-ONE.A0-01", "verify", "DES-ONE.A0-01"].map(String::from),
            ["DES-ONE.B1-01", "trace", "DES-ONE.B0-01"].map(String::from),
        ];
        // Ten designs answer the first need, and six the second: together,
        // more than a part holds in a column.
        for (need, n) in [("A", 10), ("B", 6)] {
            for i in 0..n {
                ids.push(format!("DES-ONE.{need}{i}-01"));
                links.push([format!("DES-ONE.{need}{i}-01"), "satisfy".into(), format!("ABC-ONE.{need}-01")]);
            }
        }
        ids.push("CHK-ONE.A0-01".into());
        let mut shown: serde_json::Map<String, serde_json::Value> = ids
            .iter()
            .map(|id| (id.clone(), serde_json::json!({"title": "Keep & find", "status": "draft", "met": null})))
            .collect();
        shown["ABC-ONE.A-01"]["met"] = true.into();
        shown["ABC-ONE.B-01"]["met"] = false.into();
        let given = serde_json::json!({
            "artifacts": ids, "links": links, "types": ["ABC", "DES", "CHK"], "terminal": ["CHK"],
            "cards": shown, "domains": ["ONE", "NONE"], "overview": false,
        });
        let dir = tempfile::tempdir().unwrap();
        let program = Overview(given.to_string()).lay_out(dir.path()).unwrap();
        let ran = reqman_git::programs::command("python3")
            .args(["-B", program])
            .current_dir(dir.path())
            .stdout(Stdio::null())
            .status();
        let why = std::fs::read_to_string(dir.path().join(WHY)).unwrap_or_default();
        if ran.is_err() || why.ends_with("which is not on this machine.") {
            return eprintln!("Not checked: {why}");
        }
        assert!(why.is_empty(), "{why}");
        let part = |domain: &str, k: usize| {
            std::fs::read_to_string(dir.path().join(format!("drawing-partial-domain-{domain}-p{k}-tikz.tikz")))
        };
        let (first, second) = (part("ONE", 1).unwrap(), part("ONE", 2).unwrap());
        assert!(part("ONE", 3).is_err() && !dir.path().join("drawing-overview-tikz.tikz").exists());

        // Each artifact in one part alone, each need with what answers it.
        let (one, two) = (cards(&first), cards(&second));
        assert_eq!(one.len() + two.len(), ids.len() - 1, "{one:?} {two:?}");
        assert!(one.iter().all(|(id, ..)| id.contains(".A")) && two.iter().all(|(id, ..)| id.contains(".B")));
        // What answers stands to the right of what it answers.
        let x = |id: &str| one.iter().find(|(i, ..)| i == id).map(|(_, x, _)| *x).unwrap();
        assert!(x("ABC-ONE.A-01") < x("DES-ONE.A0-01") && x("DES-ONE.A0-01") < x("CHK-ONE.A0-01"));
        // The design that also answers another domain counts that.
        assert_eq!(first.matches("\\node[count]").count(), 1);
        assert!(first.contains("{+1};"));
        // The signs of the coverage, whole and hollow; the legend; the title.
        assert!(first.contains("circle (1.5pt)") && !first.contains("circle (1.2pt)"));
        assert!(second.contains("circle (1.2pt)") && !second.contains("circle (1.5pt)"));
        assert!(first.contains("{satisfy, verify}") && second.contains("{satisfy}") && second.contains("{trace}"));
        assert!(first.contains("Keep \\& find\\par"));

        let said = part("NONE", 1).unwrap();
        assert!(said.contains("No artifact belongs to the domain NONE."), "{said}");
    }
}

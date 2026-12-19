//! The domain overview, which the toolchain draws of the whole specification:
//! how many artifacts of each type each domain holds, and how many
//! relationships join the domains.
//!
//! In the document, the post-processor writes it from what LaTeX noted of the
//! artifacts. Here the same program writes it from what the editor holds, so
//! that it is the document's picture, as the specification is now.

use reqman_core::State;
use reqman_core::model::RelKind;
use std::path::Path;

/// The toolchain's post-processor. The editor has its own copy: a program
/// that comes with a specification does not run because someone reads that.
const REPORT: &str = include_str!("../../../docs/tools/reqman-report.py");

/// Has it draw the overview, and nothing else.
const PROGRAM: &str = include_str!("overview.py");

/// The file where that says why there is no picture.
pub const WHY: &str = "why.txt";

/// What the picture shows of a specification, as JSON.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overview(String);

impl Overview {
    /// In document order, which the post-processor has the artifacts in.
    pub fn of(st: &State) -> Overview {
        // The post-processor writes this one kind in words.
        let kind = |k: RelKind| if k == RelKind::ConflictsWith { "conflicts with" } else { k.name() };
        let artifacts = st.artifacts_in_order();
        let ids: Vec<String> = artifacts.iter().map(|a| a.id.to_string()).collect();
        let relationships = artifacts.iter().flat_map(|a| a.relationships.iter().map(|r| (&a.id, r)));
        let links: Vec<[String; 3]> =
            relationships.map(|(from, r)| [from.to_string(), kind(r.kind).to_string(), r.target.to_string()]).collect();
        let types = &st.project.types;
        let names: Vec<&str> = types.iter().map(|t| t.prefix.as_str()).collect();
        let terminal: Vec<&str> = types.iter().filter(|t| t.terminal).map(|t| t.prefix.as_str()).collect();
        let given = serde_json::json!({ "artifacts": ids, "links": links, "types": names, "terminal": terminal });
        Overview(given.to_string())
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
    use std::process::{Command, Stdio};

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
        let ran = Command::new("python3").args(["-B", program]).current_dir(dir.path()).stdout(Stdio::null()).status();
        let why = std::fs::read_to_string(dir.path().join(WHY)).unwrap_or_default();
        if ran.is_err() || why.ends_with("which is not on this machine.") {
            return eprintln!("Not checked: {why}");
        }
        let picture = std::fs::read_to_string(dir.path().join("drawing-overview-tikz.tikz")).unwrap();
        let arrows = picture.lines().filter(|l| l.starts_with("\\draw[link"));
        let places: Vec<&str> = arrows.map(|l| l.split("node[count] at ").nth(1).unwrap()).collect();
        assert!(places.len() == 2 && places[0] != places[1], "{places:?}");
    }
}

//! The citation scan: every text file of the governed system's repository,
//! outside the specification's directory, the directories named `.claude`
//! and the paths the project excludes, read line by line for citations
//! (ADR-CODE.CITATIONS-03, FDS-CODE.SCAN-03).

// IMP-CODE.SCAN-01: satisfy FDS-CODE.SCAN-03 steps 1 to 4: the files listed, those left out, and each line matched; steps 5 and 6 are the checks and the links of reqman-core
// IMP-CODE.CITEFILES-01: satisfy ADR-CODE.CITATIONS-03 the text scan of every file whatever its language, the specification's own directory, the directories named .claude and the excluded paths left out

use reqman_core::cite::{self, Citation, TestNames};
use reqman_core::{glob_match, State};

/// The directory of a coding agent's settings and skills, wherever it lies:
/// the examples of the skills cite another project's artifacts.
const AGENT: &str = ".claude";

/// Whether the scan leaves out a path, relative to the repository's root.
pub fn excluded(path: &str, spec_dir: &str, state: &State) -> bool {
    let spec = spec_dir.trim_end_matches('/');
    if !spec.is_empty() && spec != "." && (path == spec || path.starts_with(&format!("{spec}/"))) {
        return true;
    }
    if path.split('/').any(|part| part == AGENT) {
        return true;
    }
    state.project.source.exclude.iter().any(|p| glob_match(p, path))
}

/// Whether a file's first eight kilobytes hold a zero byte.
pub fn is_binary(content: &[u8]) -> bool {
    content.iter().take(8192).any(|&b| b == 0)
}

/// The citations in the given files, each a path relative to the
/// repository's root and its content.
pub fn scan<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a [u8])>,
    spec_dir: &str,
    state: &State,
) -> Vec<Citation> {
    let project = &state.project;
    let implementation = project.implementation_prefixes();
    let declared = |p: &str| project.declares(p);
    let form = project.source.test_name.as_str();
    let tests = (!form.is_empty()).then(|| TestNames::new(form, state.artifacts.values().map(|a| &a.id)));
    let mut out = Vec::new();
    for (path, content) in files {
        if excluded(path, spec_dir, state) || is_binary(content) {
            continue;
        }
        let text = String::from_utf8_lossy(content);
        for (n, line) in text.lines().enumerate() {
            out.extend(cite::scan_line(
                path,
                n as u32 + 1,
                line,
                &declared,
                &implementation,
                tests.as_ref(),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    // IMP-TEST.CITEFILES-01: satisfy TC-CODE.SCAN-03 partial: step 4, the files read and those left out, given in memory; steps 1 to 3 and 5, and the file that Git ignores, have no automatic test here

    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn the_directories_of_a_coding_agent_are_left_out() {
        let project = "[[type]]\nprefix = \"NEED\"\nrole = \"requirement\"\n\n[source]\nexclude = [\"vendor/\"]\n";
        let project = reqman_core::format::parse_project(project).unwrap();
        let state = State::new(project, BTreeMap::new(), BTreeMap::new(), Vec::new());
        let files: [(&str, &[u8]); 11] = [
            ("src/main.rs", b"// The cell of NEED-POWER.CELL-01.\n"),
            ("build/run.yml", b"# NEED-POWER.CELL-01\n"),
            ("README", b"See NEED-POWER.CELL-01.\n"),
            (".github/workflows/ci.yml", b"# The check of NEED-POWER.CELL-01.\n"),
            ("CLAUDE.md", b"Mind NEED-POWER.CELL-01.\n"),
            (".claude/skills/writing/SKILL.md", b"An example: NEED-HAZOP.ALARM-01.\n"),
            ("tools/.claude/settings.json", b"{\"note\": \"NEED-HAZOP.ALARM-01\"}\n"),
            ("tools/.claude", b"NEED-HAZOP.ALARM-01\n"),
            ("vendor/lib.rs", b"// NEED-HAZOP.ALARM-01\n"),
            ("spec/artifacts/NEED/POWER.CELL.md", b"NEED-POWER.CELL-01\n"),
            ("logo.png", b"\x89PNG\0NEED-HAZOP.ALARM-01"),
        ];
        let found: BTreeSet<String> = scan(files, "spec", &state).into_iter().map(|c| c.file).collect();
        let read = ["src/main.rs", "build/run.yml", "README", ".github/workflows/ci.yml", "CLAUDE.md"];
        assert_eq!(found, read.iter().map(|f| f.to_string()).collect());

        for name in ["src/claude.rs", ".claudex/notes.md", "docs/.claude.md", "claude/a.md"] {
            assert!(!excluded(name, "spec", &state), "{name}");
        }
    }
}

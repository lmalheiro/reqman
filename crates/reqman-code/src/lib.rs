//! The citation scan: every text file of the governed system's repository,
//! outside the specification's directory and the paths the project
//! excludes, read line by line for citations (ADR-CODE.CITATIONS-02,
//! FDS-CODE.SCAN-02).

// IMP-CODE.SCAN-01: satisfy FDS-CODE.SCAN-02 steps 1 to 4: the files listed, those left out, and each line matched; steps 5 and 6 are the checks and the links of reqman-core
// IMP-CODE.CITEFILES-01: satisfy ADR-CODE.CITATIONS-02 the text scan of every file whatever its language, the specification's own directory and the excluded paths left out

use reqman_core::cite::{self, Citation, TestNames};
use reqman_core::{glob_match, State};

/// Whether the scan leaves out a path, relative to the repository's root.
pub fn excluded(path: &str, spec_dir: &str, state: &State) -> bool {
    let spec = spec_dir.trim_end_matches('/');
    if !spec.is_empty() && spec != "." && (path == spec || path.starts_with(&format!("{spec}/"))) {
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
    let tests = project
        .source
        .test_name
        .as_deref()
        .map(|form| TestNames::new(form, state.artifacts.values().map(|a| &a.id)));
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

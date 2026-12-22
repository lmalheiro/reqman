//! reqman's core library: the model of a specification, its rules, and every
//! computation over it (ADR-MODEL.CORE-02, SDS-MODEL.CORE-02).
//!
//! The library reads no files, opens no connections, starts no threads and
//! reads no clock: the caller supplies the text of the files, the time and
//! the identifiers of new records. It builds for `wasm32-unknown-unknown` as
//! well as for each platform, so that every tier runs the same rules.

// IMP-CORE.LIB-01: satisfy SDS-MODEL.CORE-02 partial: ident, format, state, rules and check, edits, diff, impact, marks, records, cite, render and math; the crate reqman-import reads the LaTeX and rewrites it; params and reqif are left for later
// IMP-CORE.CRATES-01: satisfy SDS-ARCH.CRATES-02 partial: reqman-core, reqman-import, reqman-git, reqman-code, reqman-publish, reqman-ops, reqman-mcp and reqman-cli; the service, the store, the generated API client and the clients are left for later

pub mod check;
pub mod cite;
pub mod diff;
pub mod edits;
pub mod format;
pub mod ident;
pub mod impact;
pub mod marks;
pub mod math;
pub mod model;
pub mod records;
pub mod render;
pub mod rules;
pub mod state;

/// The release of reqman that this library belongs to.
pub const RELEASE: &str = env!("CARGO_PKG_VERSION");

pub use ident::{Ident, Key};
pub use model::{Artifact, Project, RelKind, Role, Section, Status};
pub use state::State;

/// Whether `text` matches a pattern in which `**` stands for any text, `*`
/// for any text without a slash, and a final `/` for every path inside a
/// directory.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    if let Some(dir) = pattern.strip_suffix('/') {
        return glob_match(&format!("{dir}/**"), text) || glob_match(dir, text);
    }
    fn go(p: &[u8], t: &[u8]) -> bool {
        match p {
            [] => t.is_empty(),
            [b'*', b'*', rest @ ..] => {
                let rest = rest.strip_prefix(b"/").unwrap_or(rest);
                (0..=t.len()).any(|i| go(rest, &t[i..]))
            }
            [b'*', rest @ ..] => {
                let mut i = 0;
                loop {
                    if go(rest, &t[i..]) {
                        return true;
                    }
                    if i == t.len() || t[i] == b'/' {
                        return false;
                    }
                    i += 1;
                }
            }
            [c, rest @ ..] => !t.is_empty() && t[0] == *c && go(rest, &t[1..]),
        }
    }
    go(pattern.as_bytes(), text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::glob_match;

    #[test]
    fn globs() {
        assert!(glob_match("docs/", "docs/a/b.tex"));
        assert!(glob_match("crates/*/tests/data/", "crates/core/tests/data/x.txt"));
        assert!(!glob_match("crates/*/tests/data/", "crates/a/b/tests/data/x.txt"));
        assert!(glob_match("**/fixtures/**", "a/b/fixtures/c/d.rs"));
        assert!(glob_match("*@users.noreply.github.com", "bot@users.noreply.github.com"));
        assert!(glob_match("README.md", "README.md"));
        assert!(!glob_match("README.md", "docs/README.md"));
    }
}

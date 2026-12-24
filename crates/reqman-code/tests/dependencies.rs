//! What reqman is built from and installed with: no coding agent, no model,
//! and nothing of their makers (REQ-AGENT.ANYAGENT-01). Whichever agent the
//! user runs reaches reqman through its commands and its server for agents.

// IMP-TEST.ANYAGENT-01: satisfy TC-AGENT.ANYAGENT-01 partial: step 2, over the crates of Cargo.lock and the downloads and dependencies of the packages; step 1 waits for a tool that records findings

use std::path::{Path, PathBuf};

/// Coding agents, models and their makers, as they would stand in the name
/// of a crate, a package or an address.
const AGENTS: &[&str] = &[
    "anthropic", "claude", "openai", "codex", "copilot", "gemini", "deepseek", "moonshot", "kimi", "qwen", "alibaba",
    "mistral", "llama", "ollama", "cohere", "grok",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The words of a text that name an agent, a model or a maker.
fn agents(text: &str) -> Vec<String> {
    let text = text.to_lowercase();
    AGENTS.iter().filter(|a| text.contains(*a)).map(|a| a.to_string()).collect()
}

#[test]
fn no_crate_is_an_agent_or_a_model() {
    let lock = read("Cargo.lock");
    let crates: Vec<&str> = lock.lines().filter_map(|l| l.strip_prefix("name = \"")?.strip_suffix('"')).collect();
    assert!(crates.len() > 100, "Cargo.lock names {} crates", crates.len());
    for name in crates {
        assert_eq!(agents(name), Vec::<String>::new(), "the crate {name}");
    }
}

#[test]
fn no_package_brings_an_agent_or_a_model() {
    // What the Debian package depends on.
    let debian = read("packaging/debian/build.sh");
    let depends: Vec<&str> =
        debian.lines().filter(|l| l.trim_start().starts_with("programs=") || l.contains("libraries=\"lib")).collect();
    assert_eq!(depends.len(), 2, "the lists of dependencies in packaging/debian/build.sh");
    assert_eq!(agents(&depends.concat()), Vec::<String>::new());
    // What the installer of Windows downloads.
    let windows = read("packaging/windows/fetch.ps1");
    let urls: Vec<&str> = windows.lines().filter_map(|l| l.split_once("'https://")).map(|(_, url)| url).collect();
    assert!(urls.len() >= 6, "the downloads of packaging/windows/fetch.ps1");
    for url in urls {
        assert_eq!(agents(url), Vec::<String>::new(), "https://{url}");
    }
}

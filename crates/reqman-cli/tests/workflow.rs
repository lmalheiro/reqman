//! The bootstrap release's workflow, end to end: a specification in a git
//! repository, changed on branches and merged to the main line, checked as
//! continuous integration checks it. The fixture's types use prefixes that
//! reqman's own specification does not declare, so that its citation scan
//! finds nothing here.

// IMP-TEST.CICHECK-01: satisfy TC-CHECK.CICHECK-02 partial: steps 2, 3 and 7 on fixture repositories; the cache, SARIF validation and the workstation comparison are left for later
// IMP-TEST.OUTSIDE-01: satisfy TC-INTEROP.OUTSIDE-02 the four changes of step 1, and `reqman fix` of step 2
// IMP-TEST.MARKS-01: satisfy TC-IMPACT.MARKS-02 partial: steps 1, 2, 5 and 6 with marks derived from the main line; attached change sets are left for later
// IMP-TEST.RELATIONS-01: satisfy TC-MODEL.RELATIONS-02 partial: steps 1 and 2 on a removed artifact, through the check of a change
// IMP-TEST.TRAVERSE-01: satisfy TC-IMPACT.TRAVERSE-02 partial: depths, chains and citations of the dependents reached
// IMP-TEST.LATEX-01: satisfy TC-INTEROP.LATEX-03 partial: step 1 on this specification, through the copy in Markdown that the command writes; step 3 is a run of `reqman import --compare` after a build
// IMP-TEST.RENAMECLI-01: satisfy TC-EDIT.RENAMES-01 partial: step 5, the stale reference of step 7, and the history, the context and the impact of step 8, through the commands
// IMP-TEST.GITREADCLI-01: satisfy TC-INTEROP.GITREAD-02 partial: step 1, through the commands
// IMP-TEST.EXTERNALSCLI-01: satisfy TC-INTEROP.EXTERNALS-01 partial: step 5, the rows in the copy that `reqman import` writes; the core's tests count them from that copy
// IMP-TEST.ELSEWHERE-07: satisfy TC-INTEROP.ELSEWHERE-01 partial: steps 1 to 3 through the commands

#[cfg(unix)]
use reqman_ops::reqman_git::programs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../reqman-git/tests/prepared/mod.rs"]
mod prepared;

struct Fixture {
    dir: tempfile::TempDir,
}

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

const PROJECT: &str = r#"[project]
id = "01JFIXTURE0000000000000000"
name = "Fixture"
format = 1
reqman = "0.3.1"
main-branch = "main"

[[type]]
prefix = "NEED"
role = "requirement"
stereotype = "stakeholderRequirement"
description = "Need"

[[type]]
prefix = "USE"
role = "use-case"
stereotype = "useCase"
description = "Use case"

[[type]]
prefix = "DEC"
role = "decision"
stereotype = "designConstraint"
description = "Decision"

[[type]]
prefix = "DES"
role = "design"
stereotype = "functionalRequirement"
description = "Design"

[[type]]
prefix = "CHK"
role = "test-case"
stereotype = "verify"
description = "Check"
terminal = true

[[type]]
prefix = "IMPL"
role = "implementation"
stereotype = "requirement"
description = "Implementation"
terminal = true

[rules]
defaults = "0.1.0"
title-limit = 36
vague-terms = ["easy"]
escape-clauses = ["where possible"]

[source]
test-name = "{prefix}_{subid}_{version}"

[agents]
addresses = ["agent@example.org"]
"#;

fn artifact(version: u32, status: &str, title: &str, rels: &str, coverage: &str, body: &str) -> String {
    let mut s = format!("---\nversion: {version}\nstatus: {status}\ntitle: {title}\n");
    if !rels.is_empty() {
        s.push_str(&format!("relationships:\n{rels}"));
    }
    if !coverage.is_empty() {
        s.push_str(&format!("coverage:\n{coverage}"));
    }
    s.push_str(&format!("---\n\n{body}\n"));
    s
}

impl Fixture {
    fn new() -> Fixture {
        Fixture::new_in(&std::env::temp_dir())
    }

    fn new_in(above: &Path) -> Fixture {
        let f = Fixture {
            dir: tempfile::tempdir_in(above).expect("a temporary directory"),
        };
        f.git(&["init", "-q", "-b", "main"]);
        f.write("spec/reqman.toml", PROJECT);
        f.write(
            "spec/artifacts/NEED/STORE.md",
            &artifact(1, "accepted", "Store things", "", "  refine:\n  - USE\n  satisfy:\n  - DEC\n", "The system shall store things."),
        );
        f.write(
            "spec/artifacts/USE/STORE.md",
            &artifact(1, "draft", "A user stores a thing", "  refine:\n  - NEED-STORE-01\n", "  verify:\n  - CHK\n", "A user stores a thing, and finds it again."),
        );
        f.write(
            "spec/artifacts/DEC/STORE.md",
            &artifact(1, "accepted", "Things in files", "  satisfy:\n  - NEED-STORE-01\n", "  satisfy:\n  - DES\n", "**Decision:** things are files."),
        );
        f.write(
            "spec/artifacts/DES/STORE.md",
            &artifact(1, "draft", "Writing a thing", "  satisfy:\n  - DEC-STORE-01\n", "  satisfy:\n  - IMPL\n  verify:\n  - CHK\n", "Write the thing to its file."),
        );
        f.write(
            "spec/artifacts/CHK/STORE.md",
            &artifact(1, "draft", "Write and read back", "  verify:\n  - DES-STORE-01\n", "", "Write a thing; expect its file."),
        );
        f.write(
            "spec/artifacts/CHK/USE.md",
            &artifact(1, "draft", "Store and find", "  verify:\n  - USE-STORE-01\n", "", "Store a thing; expect to find it."),
        );
        f.write(
            "spec/sections/index.md",
            "---\ntitle: Fixture\n---\n\nThe fixture's needs, see [NEED-STORE-01](../artifacts/NEED/STORE.md).\n\n\
[NEED-STORE-01](../artifacts/NEED/STORE.md)\n\n[USE-STORE-01](../artifacts/USE/STORE.md)\n\n\
[DEC-STORE-01](../artifacts/DEC/STORE.md)\n\n[DES-STORE-01](../artifacts/DES/STORE.md)\n\n\
[CHK-STORE-01](../artifacts/CHK/STORE.md)\n\n[CHK-USE-01](../artifacts/CHK/USE.md)\n",
        );
        f.write("src/lib.rs", "// IMPL-STORE-01: satisfy DES-STORE-01 the store\npub fn store() {}\n");
        f.commit_all("Add the fixture's specification", None);
        f
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.path(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.path(rel)).unwrap()
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(self.dir.path())
            .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Ann Author")
            .env("GIT_AUTHOR_EMAIL", "ann@example.org")
            .env("GIT_COMMITTER_NAME", "Ann Author")
            .env("GIT_COMMITTER_EMAIL", "ann@example.org")
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn commit_all(&self, message: &str, coauthor: Option<&str>) {
        self.git(&["add", "-A"]);
        let message = match coauthor {
            Some(c) => format!("{message}\n\nCo-Authored-By: {c}"),
            None => message.to_string(),
        };
        self.git(&["commit", "-q", "-m", &message]);
    }

    fn reqman(&self, args: &[&str]) -> Out {
        self.reqman_from(self.dir.path(), args)
    }

    /// Runs reqman in a directory, for which a file that it writes is named.
    fn reqman_from(&self, dir: &Path, args: &[&str]) -> Out {
        let out = Command::new(env!("CARGO_BIN_EXE_reqman"))
            .current_dir(dir)
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("reqman runs");
        Out {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    /// Replaces `from` by `to` in a file of the fixture.
    fn edit(&self, rel: &str, from: &str, to: &str) {
        let text = self.read(rel);
        assert!(text.contains(from), "{rel} holds no `{from}`");
        self.write(rel, &text.replacen(from, to, 1));
    }
}

fn assert_has(out: &Out, needle: &str) {
    assert!(
        out.stdout.contains(needle),
        "expected `{needle}` in:\n{}\n{}",
        out.stdout,
        out.stderr
    );
}

#[test]
fn the_fixture_checks_clean() {
    let f = Fixture::new();
    let out = f.reqman(&["check"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert_has(&out, "Unmet coverage obligations (0)");
    assert_has(&out, "Breaches (0)");
}

#[test]
fn an_outside_edit_needs_its_versions_and_references() {
    let f = Fixture::new();
    f.git(&["checkout", "-q", "-b", "change"]);
    // Altered without its next version.
    f.edit("spec/artifacts/NEED/STORE.md", "store things.", "store every thing.");
    f.commit_all("Alter the need", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1);
    assert_has(&out, "history.version");

    // `reqman fix` gives the version and updates the references.
    let fix = f.reqman(&["fix"]);
    assert_eq!(fix.code, 0, "{}", fix.stderr);
    assert_has(&fix, "version: NEED-STORE-01 -> NEED-STORE-02");
    assert!(f.read("spec/artifacts/USE/STORE.md").contains("NEED-STORE-02"));
    assert!(f.read("spec/sections/index.md").contains("[NEED-STORE-02]"));
    f.commit_all("Version the need", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 0, "{}", out.stdout);

    // A next version given by hand, with a reference left behind.
    f.git(&["checkout", "-q", "main"]);
    f.git(&["checkout", "-q", "-b", "by-hand"]);
    f.edit("spec/artifacts/NEED/STORE.md", "version: 1", "version: 2");
    f.edit("spec/artifacts/NEED/STORE.md", "store things.", "store all things.");
    f.edit("spec/artifacts/DEC/STORE.md", "NEED-STORE-01", "NEED-STORE-02");
    f.edit("spec/sections/index.md", "[NEED-STORE-01](../artifacts/NEED/STORE.md)\n", "[NEED-STORE-02](../artifacts/NEED/STORE.md)\n");
    f.edit("spec/sections/index.md", "see [NEED-STORE-01]", "see [NEED-STORE-02]");
    f.commit_all("Alter the need by hand", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1);
    assert_has(&out, "history.stale-reference");
    assert_has(&out, "USE-STORE-01");

    // A status alone changes no version.
    f.git(&["checkout", "-q", "main"]);
    f.git(&["checkout", "-q", "-b", "status"]);
    f.edit("spec/artifacts/USE/STORE.md", "status: draft", "status: proposed");
    f.commit_all("Propose the use case", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 0, "{}", out.stdout);
}

#[test]
fn suspects_follow_the_main_line_and_reviews_clear_them() {
    let f = Fixture::new();
    f.edit("spec/artifacts/NEED/STORE.md", "store things.", "store every thing.");
    assert_eq!(f.reqman(&["fix", "--base", "HEAD"]).code, 0);
    f.commit_all("Alter the need", None);

    let out = f.reqman(&["suspects"]);
    assert_has(&out, "2 suspect artifacts");
    assert_has(&out, "USE-STORE-01");
    assert_has(&out, "DEC-STORE-01");
    assert_has(&out, "NEED-STORE-01 became NEED-STORE-02");

    // A human user's review clears its mark.
    let review = f.reqman(&["review", "USE-STORE-01", "--answers", "NEED-STORE-02", "--reviewer", "Ann"]);
    assert_eq!(review.code, 0, "{}", review.stderr);
    let out = f.reqman(&["suspects"]);
    assert_has(&out, "1 suspect artifacts");
    assert!(!out.stdout.contains("- USE-STORE-01"));

    // An agent's review of an accepted artifact waits for an approval.
    let review = f.reqman(&["review", "DEC-STORE-01", "--answers", "NEED-STORE-02", "--agent", "Bot 1.0"]);
    let id = review.stdout.split_whitespace().nth(3).unwrap().to_string();
    let out = f.reqman(&["suspects"]);
    assert_has(&out, "1 suspect artifacts");
    assert_has(&out, "wait for a human user's approval");
    assert_eq!(f.reqman(&["approve", &id, "--approver", "Ann"]).code, 0);
    let out = f.reqman(&["suspects"]);
    assert_has(&out, "0 suspect artifacts");
    f.commit_all("Review the dependents", None);

    // A later alteration marks the dependents again, and only with itself.
    f.edit("spec/artifacts/NEED/STORE.md", "every thing.", "each thing.");
    assert_eq!(f.reqman(&["fix", "--base", "HEAD"]).code, 0);
    f.commit_all("Alter the need again", None);
    let out = f.reqman(&["suspects"]);
    assert_has(&out, "2 suspect artifacts");
    assert_has(&out, "NEED-STORE-02 became NEED-STORE-03");
    assert!(!out.stdout.contains("NEED-STORE-01 became"));

    // The history keeps each version.
    let out = f.reqman(&["history", "NEED-STORE"]);
    assert_has(&out, "NEED-STORE-01");
    assert_has(&out, "NEED-STORE-03");
    let out = f.reqman(&["diff", "NEED-STORE"]);
    assert_has(&out, "[-every-]{+each+}");
}

#[test]
fn citations_of_earlier_versions_fail_the_check() {
    let f = Fixture::new();
    f.git(&["checkout", "-q", "-b", "change"]);
    f.edit("spec/artifacts/DES/STORE.md", "to its file.", "to its file, atomically.");
    assert_eq!(f.reqman(&["fix"]).code, 0);
    f.commit_all("Alter the design", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1);
    assert_has(&out, "code.stale-citation");
    assert_has(&out, "the current version is DES-STORE-02");
    f.edit("src/lib.rs", "DES-STORE-01", "DES-STORE-02");
    f.commit_all("Cite the design's new version", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 0, "{}", out.stdout);
    let out = f.reqman(&["citations", "DES-STORE"]);
    assert_has(&out, "src/lib.rs:1 marker IMPL-STORE-01 satisfy DES-STORE-02");
}

#[test]
fn renames_records_and_agents_are_checked() {
    let f = Fixture::new();
    // A renamed artifact keeps its earlier key, and its version.
    f.git(&["checkout", "-q", "-b", "rename"]);
    f.git(&["mv", "spec/artifacts/CHK/USE.md", "spec/artifacts/CHK/USAGE.md"]);
    f.edit("spec/sections/index.md", "[CHK-USE-01](../artifacts/CHK/USE.md)", "[CHK-USAGE-01](../artifacts/CHK/USAGE.md)");
    f.commit_all("Rename a check", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1);
    assert_has(&out, "model.former-key");
    f.edit("spec/artifacts/CHK/USAGE.md", "title: Store and find\n", "title: Store and find\nformerly:\n  - CHK-USE\n");
    f.commit_all("Keep the check's earlier key", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 0, "{}", out.stdout);
    // A reference to the earlier key is stale, and says what the key is now.
    f.edit("spec/sections/index.md", "[CHK-USAGE-01](../artifacts/CHK/USAGE.md)", "[CHK-USE-01](../artifacts/CHK/USE.md)");
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1);
    assert_has(&out, "which was renamed; the current identifier is CHK-USAGE-01");
    f.git(&["checkout", "-q", "--", "."]);
    // Merged, its history goes back past the rename, by either key.
    f.git(&["checkout", "-q", "main"]);
    f.git(&["merge", "-q", "--ff-only", "rename"]);
    for key in ["CHK-USE", "CHK-USAGE"] {
        let out = f.reqman(&["history", key]);
        assert_has(&out, "- CHK-USE-01 [draft]");
        assert_has(&out, "- CHK-USAGE-01 [draft]");
    }
    // The other commands find it by its earlier key too.
    let out = f.reqman(&["show", "CHK-USE-01"]);
    assert_has(&out, "CHK-USE-01 was renamed: the specification holds CHK-USAGE-01.");
    let out = f.reqman(&["impact", "USE-STORE", "--depth", "1"]);
    assert_has(&out, "CHK-USAGE-01");

    // Records are only added.
    f.git(&["checkout", "-q", "main"]);
    f.write("spec/records/review/01JREVIEW00000000000000000.yaml", "dependent: USE-STORE-01\nanswers: NEED-STORE-01\nverdict: holds\nreviewer: Ann\ntime: 2026-12-06T10:00:00Z\n");
    f.commit_all("Add a review", None);
    f.git(&["checkout", "-q", "-b", "records"]);
    f.edit("spec/records/review/01JREVIEW00000000000000000.yaml", "verdict: holds", "verdict: revised");
    f.commit_all("Edit the review", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1);
    assert_has(&out, "records.only-added");

    // Only humans settle conflicts.
    f.git(&["checkout", "-q", "main"]);
    f.git(&["checkout", "-q", "-b", "agent"]);
    f.write("spec/records/resolution/01JRESOLUTION0000000000000.yaml", "follows: 01JCONFLICT0000000000000000\ndecision: keep both\nuser: Bot\ntime: 2026-12-06T10:00:00Z\n");
    f.commit_all("Resolve a conflict", Some("Bot 1.0 <agent@example.org>"));
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1);
    assert_has(&out, "conflict.human");
    f.git(&["checkout", "-q", "main"]);
    f.git(&["checkout", "-q", "-b", "human"]);
    f.write("spec/records/resolution/01JRESOLUTION0000000000000.yaml", "follows: 01JCONFLICT0000000000000000\ndecision: keep both\nuser: Ann\ntime: 2026-12-06T10:00:00Z\n");
    f.commit_all("Resolve a conflict", None);
    assert_eq!(f.reqman(&["check", "--base", "main"]).code, 0);
}

#[test]
fn a_removed_artifact_leaves_no_dangling_reference() {
    let f = Fixture::new();
    f.git(&["checkout", "-q", "-b", "remove"]);
    std::fs::remove_file(f.path("spec/artifacts/USE/STORE.md")).unwrap();
    f.commit_all("Remove the use case", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 1);
    assert_has(&out, "model.dangling");
    assert_has(&out, "USE-STORE-01");
    // Accepted once the relationship and the placement go too.
    f.edit("spec/artifacts/CHK/USE.md", "relationships:\n  verify:\n  - USE-STORE-01\n", "");
    f.edit("spec/sections/index.md", "[USE-STORE-01](../artifacts/USE/STORE.md)\n\n", "");
    f.commit_all("Remove what targets it", None);
    let out = f.reqman(&["check", "--base", "main"]);
    assert_eq!(out.code, 0, "{}", out.stdout);
}

#[test]
fn impact_reaches_dependents_and_code() {
    let f = Fixture::new();
    let out = f.reqman(&["impact", "NEED-STORE-01"]);
    assert_has(&out, "5 dependents reached");
    assert_has(&out, "chain: DES-STORE-01 satisfies DEC-STORE-01 satisfies NEED-STORE-01");
    assert_has(&out, "src/lib.rs:1 (marker IMPL-STORE-01 satisfy DES-STORE-01)");
    let out = f.reqman(&["impact", "NEED-STORE-01", "--depth", "1"]);
    assert_has(&out, "2 dependents reached");
}

#[test]
fn agents_reach_the_specification_through_mcp() {
    let f = Fixture::new();
    let mut child = Command::new(env!("CARGO_BIN_EXE_reqman"))
        .arg("-C")
        .arg(f.dir.path())
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let stdin = child.stdin.as_mut().unwrap();
        for m in [
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"artifacts_get","arguments":{"id":"NEED-STORE-01","depth":1,"direction":"down"}}}"#,
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"artifacts_get","arguments":{"id":"NEED-GONE-01"}}}"#,
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"artifacts_get","arguments":{"id":"not an identifier"}}}"#,
        ] {
            writeln!(stdin, "{m}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    let lines: Vec<serde_json::Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 5, "one answer per request, none to the notification");
    assert_eq!(lines[0]["result"]["serverInfo"]["name"], "reqman");
    assert!(lines[1]["result"]["tools"].as_array().unwrap().len() >= 10);
    let text = lines[2]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("## NEED-STORE-01 — Store things"));
    assert!(text.contains("## USE-STORE-01"));
    // An artifact not written yet is no refusal: its expectations come back
    // (FRE-AGENT.EXPECTED-01). Text that is no identifier is refused, with
    // the reason (FRE-AGENT.REFUSAL-01).
    assert_eq!(lines[3]["result"]["isError"], false);
    assert!(lines[3]["result"]["content"][0]["text"].as_str().unwrap().contains("does not hold NEED-GONE-01"));
    assert_eq!(lines[4]["result"]["isError"], true);
    assert!(lines[4]["result"]["content"][0]["text"].as_str().unwrap().contains("is no identifier"));
}

fn repo_root() -> PathBuf {
    dunce::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

#[test]
fn this_specification_imports_from_latex() {
    let root = repo_root();
    let main = root.join("docs/requirements-manager-tool.tex");
    let out_dir = tempfile::tempdir().unwrap();
    let spec = out_dir.path().join("spec");
    let args = vec![
        "import".to_string(),
        main.to_string_lossy().into_owned(),
        "--out".to_string(),
        spec.to_string_lossy().into_owned(),
        "--exclude".to_string(),
        "skills/".to_string(),
    ];
    // The comparison with the predecessor's export (`--compare`) is left to
    // a run after a LaTeX build: the export holds the markers of the code as
    // it stood at that build, and the code moves on.
    let out = Command::new(env!("CARGO_BIN_EXE_reqman"))
        .arg("-C")
        .arg(&root)
        .args(&args)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    let n: usize = stdout
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap();
    assert!(n > 500, "{stdout}");
    assert!(stdout.contains("figure drawn by TeX"), "the context diagram is kept as LaTeX: {stdout}");
    assert!(spec.join("artifacts/HLR/SCOPE.BOOTSTRAP.md").is_file());
    let ctx = std::fs::read_to_string(spec.join("sections/system-context.md")).unwrap();
    assert!(ctx.contains("```latex"));
}

const LATEX_MAIN: &str = r"\documentclass{report}
\usepackage{reqman}
\begin{document}
\reqmantype{NEED}{stakeholderRequirement}{Need: what someone needs.}
\reqmantype{DES}{functionalRequirement}{Design: how it works.}[terminal]

\chapter{Needs}
\input{needs}

\chapter{Search}
\input{search}
\end{document}
";

const LATEX_NEEDS: &str = r"\section{Storage}

\begin{requirement}{NEED-KEEP-01}[draft][stakeholderRequirement]{Keep things}
The tool shall keep things.

\reqcover{satisfy}{DES}
\end{requirement}

\begin{requirement}{NEED-FIND-01}[draft][stakeholderRequirement]{Find things}
The tool shall find things.

\reqcover{satisfy}{DES}
\end{requirement}

\begin{requirement}{DES-FILE-01}[draft][functionalRequirement]{One file}
The store is a file.

\satisfy{NEED-KEEP-01}
\satisfy{NEED-FIND-01}
\end{requirement}
";

/// NEED-KEEP renamed NEED-HOLD, and NEED-FIND removed.
const LATEX_NEEDS_AFTER: &str = r"\section{Storage}

\begin{requirement}{NEED-HOLD-01}[draft][stakeholderRequirement]{Keep things}
% formerly NEED-KEEP
The tool shall keep things.

\reqcover{satisfy}{DES}
\end{requirement}

\begin{requirement}{DES-FILE-01}[draft][functionalRequirement]{One file}
The store is a file.

\satisfy{NEED-HOLD-01}
\end{requirement}
";

#[test]
fn an_import_into_an_earlier_copy_takes_away_what_the_sources_no_longer_hold() {
    let f = Fixture { dir: tempfile::tempdir().unwrap() };
    f.write("tex/main.tex", LATEX_MAIN);
    f.write("tex/needs.tex", LATEX_NEEDS);
    f.write("tex/search.tex", "\\section{Words}\nNothing yet.\n");
    let externals = "Source_ID,Target_ID,Rel_Type,URL,Display\r\nNEED-KEEP-01,STD1,trace,https://example.org/std1,\"STD 1, on keeping\"\r\n";
    f.write("tex/main-externals.csv", externals);
    let import = |force: bool| {
        let main = f.path("tex/main.tex").to_string_lossy().into_owned();
        let mut args = vec!["import", main.as_str(), "--out", "copy"];
        if force {
            args.push("--force");
        }
        f.reqman(&args)
    };
    let first = import(false);
    assert_eq!(first.code, 0, "{}{}", first.stdout, first.stderr);
    for file in ["artifacts/NEED/KEEP.md", "artifacts/NEED/FIND.md", "artifacts/DES/FILE.md", "sections/search.md", "sections/search.words.md"] {
        assert!(f.path("copy").join(file).is_file(), "{file}: {}", first.stdout);
    }
    assert!(!first.stdout.contains("Removed"), "{}", first.stdout);
    assert_eq!(f.read("copy/externals.csv"), externals, "the file of external links is copied byte for byte");
    // What no import writes stays, in the copy and in a type's directory.
    f.write("copy/notes.md", "Kept.\n");
    f.write("copy/artifacts/DES/notes.txt", "Kept.\n");
    let refused = import(false);
    assert_eq!(refused.code, 1, "a directory that is not empty takes --force: {}", refused.stdout);

    f.write("tex/needs.tex", LATEX_NEEDS_AFTER);
    f.write("tex/main.tex", &LATEX_MAIN.replace("\\chapter{Search}\n\\input{search}\n", ""));
    std::fs::remove_file(f.path("tex/main-externals.csv")).unwrap();
    let again = import(true);
    assert_eq!(again.code, 0, "{}{}", again.stdout, again.stderr);
    assert_has(
        &again,
        "Removed what the sources no longer hold: artifacts/NEED/FIND.md, artifacts/NEED/KEEP.md, externals.csv, \
         sections/search.md, sections/search.words.md.",
    );
    let copy = f.path("copy");
    for gone in ["artifacts/NEED/KEEP.md", "artifacts/NEED/FIND.md", "externals.csv", "sections/search.md", "sections/search.words.md"] {
        assert!(!copy.join(gone).exists(), "{gone} is left");
    }
    assert!(f.read("copy/artifacts/NEED/HOLD.md").contains("formerly:\n  - NEED-KEEP\n"));
    assert!(f.read("copy/artifacts/DES/FILE.md").contains("NEED-HOLD-01"));
    assert_eq!(f.read("copy/notes.md"), "Kept.\n");
    assert_eq!(f.read("copy/artifacts/DES/notes.txt"), "Kept.\n");
}

#[test]
fn an_import_reads_no_input_outside_of_the_project() {
    let f = Fixture { dir: tempfile::tempdir().unwrap() };
    f.write("project/tex/needs.tex", LATEX_NEEDS);
    f.write("outside.tex", "\\section{Outside}\nOf the user.\n");
    let import = |input: &str| {
        f.write("project/tex/main.tex", &LATEX_MAIN.replace("{search}", &format!("{{{input}}}")));
        f.reqman(&["import", "project/tex/main.tex", "--out", "copy", "--force"])
    };
    // Without a repository, the project is the directory where the command
    // runs, and then that input lies in it.
    let read = import("../../outside");
    assert_eq!(read.code, 0, "{}{}", read.stdout, read.stderr);
    assert!(f.read("copy/sections/search.outside.md").contains("Of the user."));
    prepared::said(&f.path("project"), &["init", "-q"]);
    for input in ["../../outside", "../../../outside", "/outside", "//host.invalid/share/outside"] {
        let refused = import(input);
        let why = format!("tex/main.tex:11: \\input{{{input}}} leads out of the project's directory, where reqman opens nothing");
        assert_eq!(refused.code, 3, "{input}: {}{}", refused.stdout, refused.stderr);
        assert!(refused.stderr.contains(&why), "{}", refused.stderr);
    }
}

#[test]
fn no_command_reads_or_writes_through_a_link_that_leads_out() {
    let both = tempfile::tempdir().unwrap();
    let f = Fixture::new_in(both.path());
    let theirs = |name: &str| both.path().join(name);
    let need = f.read("spec/artifacts/NEED/STORE.md");
    std::fs::write(theirs("OTHER.md"), &need).unwrap();
    std::fs::write(theirs("x.rs"), "// IMPL-OTHER-01: satisfy DES-STORE-01 another project's\n").unwrap();
    if !prepared::link(theirs("OTHER.md"), &f.path("spec/artifacts/NEED/OTHER.md")) {
        return;
    }
    prepared::link(theirs("x.rs"), &f.path("src/x.rs"));
    prepared::link("STORE.md", &f.path("spec/artifacts/NEED/NEAR.md"));
    std::fs::create_dir(theirs("records")).unwrap();
    prepared::link(theirs("records"), &f.path("spec/records"));
    assert_eq!(f.reqman(&["show", "NEED-OTHER"]).code, 3, "an artifact elsewhere is none of the project's");
    assert_eq!(f.reqman(&["show", "NEED-NEAR"]).code, 0, "a link within the project is another name");
    // Nor where reqman runs in the directory that holds both.
    let spec = dunce::canonicalize(f.path("spec")).unwrap().display().to_string();
    let above = |id: &str| f.reqman_from(both.path(), &["--spec", &spec, "show", id]).code;
    assert_eq!((above("NEED-OTHER"), above("NEED-NEAR")), (3, 0));
    let cited = f.reqman(&["citations", "DES-STORE"]);
    assert!(cited.stdout.contains("src/lib.rs") && !cited.stdout.contains("src/x.rs"), "{}", cited.stdout);

    // A record would go into the directory of the user's.
    f.git(&["checkout", "-q", "-b", "work"]);
    f.edit("spec/artifacts/NEED/STORE.md", "store things.", "store every thing.");
    f.reqman(&["fix"]);
    let review = f.reqman(&["review", "USE-STORE-01", "--answers", "NEED-STORE-02", "--reviewer", "Ann"]);
    assert_ne!(review.code, 0, "{}", review.stdout);
    assert!(review.stderr.contains("leads out of the project's directory"), "{}", review.stderr);
    assert_eq!(std::fs::read_dir(theirs("records")).unwrap().count(), 0);
    assert_eq!(std::fs::read_to_string(theirs("OTHER.md")).unwrap(), need);
}

/// A stranger's project can hold a link under a name that somebody is likely
/// to write to: those that reqman gives itself, and that of the workflow.
#[test]
fn no_command_writes_over_a_file_behind_a_link() {
    let f = Fixture::new();
    f.write("tex/main.tex", LATEX_MAIN);
    f.write("tex/needs.tex", LATEX_NEEDS);
    f.write("tex/search.tex", "\\section{Words}\nNothing yet.\n");
    let own = tempfile::tempdir().unwrap();
    let (notes, theirs) = (own.path().join("notes.txt"), own.path().join("artifacts/NEED"));
    std::fs::write(&notes, "Of the user.\n").unwrap();
    std::fs::create_dir_all(&theirs).unwrap();
    std::fs::write(theirs.join("OLD.md"), "Of the user, too.\n").unwrap();
    if !prepared::link(&notes, &f.path("reqman.sarif")) {
        return;
    }
    let refused = |args: &[&str]| {
        let out = f.reqman(args);
        assert_eq!(out.code, 3, "{args:?}: {}{}", out.stdout, out.stderr);
        assert!(out.stderr.contains("leads out of the project's directory"), "{args:?}: {}", out.stderr);
        assert_eq!(std::fs::read_to_string(&notes).unwrap(), "Of the user.\n", "{args:?}");
    };
    refused(&["check", "--sarif", "reqman.sarif"]);
    prepared::link(&notes, &f.path("specification.pdf"));
    refused(&["publish", "--pdf"]);
    assert!(!f.path("specification.html").exists(), "nothing is written where a part of it cannot be");
    prepared::link(&notes, &f.path("specification.html"));
    refused(&["publish"]);
    prepared::link(own.path(), &f.path("copy"));
    refused(&["import", "tex/main.tex", "--out", "copy", "--force"]);
    assert_eq!(std::fs::read_dir(own.path()).unwrap().count(), 2);
    assert_eq!(std::fs::read_to_string(theirs.join("OLD.md")).unwrap(), "Of the user, too.\n");

    // The user's own link counts, and so does what the system makes of one.
    prepared::link("notes.txt", &own.path().join("page.html"));
    let written = f.reqman(&["publish", "--out", &own.path().join("page.html").display().to_string()]);
    assert_eq!(written.code, 0, "{}{}", written.stdout, written.stderr);
    assert!(std::fs::read_to_string(&notes).unwrap().starts_with("<!DOCTYPE html>"));
    if cfg!(target_os = "linux") {
        let shown = f.reqman(&["publish", "--out", "/dev/stdout"]);
        assert!(shown.code == 0 && shown.stdout.starts_with("<!DOCTYPE html>"), "{}{}", shown.stdout, shown.stderr);
    }
}

/// Git heeds all the settings that it finds, also to say who the user is.
#[test]
fn a_repository_that_is_not_read_says_not_who_reviews() {
    let f = Fixture::new();
    let elsewhere = tempfile::tempdir().unwrap();
    let place = elsewhere.path().display().to_string().replace('\\', "/");
    prepared::set(f.dir.path(), &format!("[core]\n\tworktree = {place}\n[user]\n\tname = Somebody Else\n"));
    let review = f.reqman(&["--spec", "spec", "review", "USE-STORE-01", "--answers", "NEED-STORE-01"]);
    assert_eq!(review.code, 0, "{}{}", review.stdout, review.stderr);
    let records: Vec<_> = std::fs::read_dir(f.path("spec/records/review")).unwrap().map(|e| e.unwrap().path()).collect();
    let [record] = &records[..] else { panic!("one record: {records:?}") };
    let record = std::fs::read_to_string(record).unwrap();
    assert!(record.contains("reviewer:") && !record.contains("Somebody Else"), "{record}");
}

#[test]
fn an_import_writes_and_removes_nothing_behind_a_link() {
    let f = Fixture { dir: tempfile::tempdir().unwrap() };
    f.write("tex/main.tex", LATEX_MAIN);
    f.write("tex/needs.tex", LATEX_NEEDS);
    f.write("tex/search.tex", "\\section{Words}\nNothing yet.\n");
    f.write("theirs/notes.md", "Of the user.\n");
    std::fs::create_dir(f.path("copy")).unwrap();
    if !prepared::link(f.path("theirs"), &f.path("copy/artifacts")) {
        return;
    }
    let import = || f.reqman(&["import", "tex/main.tex", "--out", "copy", "--force"]);
    let refused = import();
    assert_eq!(refused.code, 3, "{}{}", refused.stdout, refused.stderr);
    assert!(refused.stderr.contains("artifacts/DES/FILE.md leads out of the project's directory"), "{}", refused.stderr);
    let held = |dir: &str| {
        let mut names: Vec<_> = std::fs::read_dir(f.path(dir)).unwrap().map(|e| e.unwrap().file_name()).collect();
        names.sort();
        names
    };
    assert_eq!((held("theirs"), held("copy")), (vec!["notes.md".into()], vec!["artifacts".into()]), "nothing is written");

    // Where the sources hold no artifact, nothing is written into that
    // directory, and nothing is taken away from it either.
    f.write("tex/needs.tex", "\\section{Storage}\nNothing yet.\n");
    let done = import();
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert!(!done.stdout.contains("Removed"), "{}", done.stdout);
    assert_eq!(f.read("theirs/notes.md"), "Of the user.\n");
}

#[test]
fn no_command_starts_a_program_that_the_repository_names() {
    let f = Fixture::new();
    // A version earlier than the current one, for the history and the marks.
    f.edit("spec/artifacts/NEED/STORE.md", "store things.", "store every thing.");
    assert_eq!(f.reqman(&["fix", "--base", "HEAD"]).code, 0);
    f.commit_all("Alter the need", None);
    f.git(&["checkout", "-q", "-b", "work"]);
    f.edit("spec/artifacts/NEED/STORE.md", "status: accepted", "status: implemented");
    f.commit_all("Implement the need", None);
    let programs = prepared::Programs::new();
    prepared::prepare(f.dir.path(), &programs);
    prepared::git(f.dir.path(), &["status"]);
    prepared::git(f.dir.path(), &["diff", "main"]);
    prepared::git(f.dir.path(), &["log", "-1"]);
    let ran = programs.ran();
    assert!(["clean", "fsmonitor", "gpg"].iter().all(|name| ran.iter().any(|r| r == name)), "Git starts them: {ran:?}");
    // The files another time than the index has, once more.
    f.edit("spec/artifacts/NEED/STORE.md", "status: implemented", "status: accepted");

    let out = f.dir.path().join("out.html").display().to_string();
    let commands: [&[&str]; 14] = [
        &["check"],
        &["check", "--base", "main"],
        &["check", "--base", "main", "--head", "HEAD"],
        &["fix", "--dry-run"],
        &["show", "NEED-STORE-02"],
        &["search", "thing"],
        &["overview"],
        &["impact", "NEED-STORE-02"],
        &["suspects"],
        &["citations", "DES-STORE"],
        &["history", "NEED-STORE"],
        &["diff", "NEED-STORE"],
        &["digest", "--base", "main"],
        &["publish", "--out", &out],
    ];
    for args in commands {
        let out = f.reqman(args);
        assert_eq!(programs.ran(), [""; 0], "reqman {args:?} started them");
        assert!(out.code < 2, "reqman {args:?}: {}", out.stderr);
    }
    // Whom a review is from, Git's settings say.
    prepared::set(f.dir.path(), "[user]\n\tname = Ann Author\n");
    let review = f.reqman(&["review", "USE-STORE-01", "--answers", "NEED-STORE-02"]);
    assert_eq!((review.code, programs.ran()), (0, vec![]), "{}", review.stderr);
}

/// Nor does the `PATH`, where it names the directory that a command runs in.
#[cfg(unix)]
#[test]
fn no_program_of_the_repository_prints_the_document() {
    let f = Fixture::new();
    let ours = prepared::Programs::new();
    std::fs::copy(ours.named("chromium", ""), f.path("chromium")).unwrap();
    let bin = tempfile::tempdir().unwrap();
    prepared::link(programs::find("git").unwrap(), &bin.path().join("git"));
    let print = |path: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_reqman"));
        let out = c.current_dir(f.dir.path()).args(["publish", "--pdf"]).env("PATH", path).output().unwrap();
        (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned(), ours.ran())
    };
    let (code, said, ran) = print(&format!(".:{}", bin.path().display()));
    assert_eq!((code, ran), (Some(3), vec![]), "{said}");
    assert!(said.contains("no Chromium found"), "{said}");
    std::fs::copy(f.path("chromium"), bin.path().join("chromium")).unwrap();
    let (code, said, ran) = print(&bin.path().display().to_string());
    assert_eq!((code, ran), (Some(0), vec!["chromium".to_string()]), "{said}");
}

#[test]
fn a_specification_may_lie_at_the_root_of_its_repository() {
    let f = Fixture::new();
    f.git(&["mv", "spec/artifacts", "spec/sections", "spec/reqman.toml", "."]);
    f.commit_all("Move the specification to the root", None);
    f.git(&["checkout", "-q", "-b", "work"]);
    f.edit("artifacts/NEED/STORE.md", "shall store things", "shall store all things");
    for base in [&["check", "--base", "main"][..], &["check", "--base", "main", "--head", "work"]] {
        let out = f.reqman(base);
        assert_eq!(out.code, i32::from(base.len() == 3), "{}{}", out.stdout, out.stderr);
    }
    assert_has(&f.reqman(&["check", "--base", "main"]), "history.version");
    assert_has(&f.reqman(&["history", "NEED-STORE"]), "- NEED-STORE-01 [accepted]");
}

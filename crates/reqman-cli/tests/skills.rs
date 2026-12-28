//! The command that puts reqman's skills for coding agents into a repository,
//! what a check says of their release, and what their texts say of reqman.

// IMP-TEST.SKILLSCLI-01: satisfy TC-AGENT.SKILLINSTALL-01 partial: steps 3, 7 and 10, the refusal outside of a repository in step 8, and the command itself in steps 1, 4 and 5

mod fixture;

use fixture::{assert_has, Fixture};
use reqman_ops::skills::carried;
use std::path::Path;
use std::process::{Command, Stdio};

const RELEASE: &str = env!("CARGO_PKG_VERSION");
const NAMES: [&str; 4] =
    ["reqman-check-requirements", "reqman-edit-requirements", "reqman-read-requirements", "reqman-write-requirements"];

/// An empty repository, with the specification that reqman starts in one.
fn started() -> Fixture {
    let f = Fixture::empty();
    f.git(&["init", "-q", "-b", "main"]);
    let template = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/template");
    let named = |text: &str| text.replace("NAME", "notes").replace("TITLE", "Notes");
    for entry in std::fs::read_dir(template).unwrap() {
        let at = entry.unwrap().path();
        let file = named(at.file_name().unwrap().to_str().unwrap());
        f.write(&format!("docs/{file}"), &named(&std::fs::read_to_string(&at).unwrap()));
    }
    f.commit_all("Start", None);
    f
}

/// The release that the skills name: the last one that changed them, which
/// this one need not be.
fn latest() -> String {
    carried().pop().unwrap().version
}

/// Names another release in the skills of a directory.
fn renote(f: &Fixture, dir: &str, release: &str) {
    for name in NAMES {
        let was = format!("reqman-release: \"{}\"", latest());
        f.edit(&format!("{dir}/{name}/SKILL.md"), &was, &format!("reqman-release: \"{release}\""));
    }
}

#[test]
fn the_command_lists_installs_and_updates() {
    let f = started();
    let before = f.git(&["rev-parse", "HEAD"]);
    let out = f.reqman(&["skills"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    NAMES.iter().for_each(|name| assert_has(&out, &format!("- {name}\n")));
    assert_has(&out, "- .claude/skills, for Claude Code: none\n");
    assert_has(&out, "- .agents/skills, for Codex, GitHub Copilot, Cursor, ");
    assert_has(&out, "`reqman skills install` puts them there.");
    assert_has(&f.reqman(&["skills", "update"]), "No skills of reqman's lie in ");
    assert_eq!(f.git(&["status", "--porcelain"]), "");

    // Files of no agent yet: the skills go to both directories, and no
    // further. Nothing is committed, nor made ready for it.
    let out = f.reqman(&["skills", "install"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    for dir in [".claude/skills", ".agents/skills"] {
        NAMES.iter().for_each(|name| assert_has(&out, &format!("  {dir}/{name}/SKILL.md\n")));
    }
    assert_has(&out, "Review these files and commit them");
    assert_eq!(f.git(&["status", "--porcelain"]), "?? .agents/\n?? .claude/\n");
    assert_eq!(f.git(&["rev-parse", "HEAD"]), before);
    let nothing = format!("Nothing to write: the skills are those of reqman {}.\n", latest());
    for again in [&["skills", "install"][..], &["skills", "install", "--agent", "copilot"], &["skills", "update"]] {
        assert_eq!(f.reqman(again).stdout, nothing, "{again:?}");
    }
    assert_has(&f.reqman(&["skills"]), &format!("for Claude Code: {}, {}, {} and {}", NAMES[0], NAMES[1], NAMES[2], NAMES[3]));

    // A skill of the project's own under the name of one of reqman's.
    f.edit(".claude/skills/reqman-read-requirements/SKILL.md", "  reqman-release:", "  release:");
    let out = f.reqman(&["skills", "install", "--agent", "claude-code"]);
    assert_eq!(out.code, 0);
    assert_has(&out, "Left as it is:\n  .claude/skills/reqman-read-requirements: it names no release of reqman's");
    assert_has(&out, "\nNothing to write.\n");
}

#[test]
fn the_skills_go_where_the_user_says() {
    let f = started();
    let out = f.reqman(&["skills", "install", "--agent", "codex"]);
    assert_eq!(f.git(&["status", "--porcelain"]), "?? .agents/\n", "{}", out.stdout);
    // From where the command runs, as any path that somebody gives it.
    let out = f.reqman_from(&f.path("docs"), &["skills", "install", "--dir", ".own/skills", "--dir", "../.agents/skills"]);
    assert_has(&out, "  docs/.own/skills/reqman-check-requirements/SKILL.md\n");
    assert!(!out.stdout.contains(".agents/"), "{}", out.stdout);
    assert_has(&f.reqman(&["skills"]), "- docs/.own/skills: reqman-check-requirements, ");

    f.write(".gitignore", ".claude/\n");
    let out = f.reqman(&["skills", "install", "--agent", "claude"]);
    assert_has(&out, "Git ignores .claude/skills: a commit leaves out what lies there.");
    assert_has(&f.reqman(&["skills"]), &format!("for Claude Code: {}, ", NAMES[0]));

    let status = f.git(&["status", "--porcelain"]);
    let refused = [
        (&["--agent", "nobody"][..], 2, "knows no agent nobody, but claude-code, codex, "),
        (&["--dir", "../elsewhere"], 3, "leads out of the project's directory"),
        (&["--dir", "."], 3, "a directory of their own, below the repository's"),
        (&["--dir", "docs/notes.tex"], 3, "is a file"),
    ];
    for (args, code, why) in refused {
        let out = f.reqman(&[&["skills", "install"], args].concat());
        assert_eq!((out.code, out.stdout.as_str()), (code, ""), "{args:?}: {}", out.stderr);
        assert!(out.stderr.contains(why), "{args:?}: {}", out.stderr);
    }
    assert_eq!(f.git(&["status", "--porcelain"]), status);
}

#[test]
fn no_skill_is_installed_outside_of_a_repository() {
    let f = started();
    let alone = Fixture::empty();
    for name in ["notes.tex", "notes-hlr.tex", "notes-intro.tex"] {
        alone.write(&format!("docs/{name}"), &f.read(&format!("docs/{name}")));
    }
    for args in [&["skills", "install"][..], &["skills", "update"], &["skills"], &["skills", "install", "--dir", "x"]] {
        let out = alone.reqman(args);
        assert_eq!((out.code, out.stdout.as_str()), (3, ""), "{args:?}: {}", out.stderr);
        assert!(out.stderr.contains("repository"), "{args:?}: {}", out.stderr);
    }
    let there: Vec<_> = std::fs::read_dir(alone.dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(there, ["docs"]);
}

#[test]
fn a_check_tells_when_the_skills_come_from_another_release() {
    let f = started();
    let plain = f.reqman(&["check"]);
    assert_eq!((plain.code, plain.stderr.as_str()), (0, ""), "{}", plain.stdout);
    f.reqman(&["skills", "install"]);
    let checked = |args: &[&str]| {
        let out = f.reqman(args);
        (out.code, out.stdout, out.stderr)
    };
    assert_eq!(checked(&["check"]), (0, plain.stdout.clone(), String::new()));

    renote(&f, ".claude/skills", "0.1.0");
    renote(&f, ".agents/skills", "99.0.0");
    let earlier = format!(
        "reqman: the skills in .claude/skills come from reqman 0.1.0, and this is reqman {RELEASE}: \
         `reqman skills update` brings them to it\n"
    );
    let later = format!(
        "reqman: the skills in .agents/skills come from reqman 99.0.0, and this is reqman {RELEASE}, an earlier one: \
         it may lack what they ask of it\n"
    );
    assert_eq!(checked(&["check"]), (0, plain.stdout, format!("{earlier}{later}")));
    let (code, stdout, stderr) = checked(&["check", "--base", "HEAD", "--format", "json"]);
    assert_eq!((code, stdout.trim(), stderr), (0, "[]", format!("{earlier}{later}")));
    assert_has(&f.reqman(&["skills"]), "come from reqman 99.0.0");

    // This reqman has the text of neither, so an update leaves both.
    let status = f.git(&["status", "--porcelain", "-uall"]);
    let out = f.reqman(&["skills", "update"]);
    assert_eq!(out.stdout.matches("which is later than this one").count(), 4, "{}", out.stdout);
    assert_eq!(out.stdout.matches("names reqman 0.1.0, whose text of it this reqman does not have").count(), 4);
    assert_eq!((out.code, f.git(&["status", "--porcelain", "-uall"])), (0, status));
}

#[test]
fn the_skills_cite_no_artifact_of_the_project() {
    // A project whose types are those of the examples in the skills.
    let f = Fixture::empty();
    f.git(&["init", "-q", "-b", "main"]);
    let kinds = ["NEED", "FUNC", "STORY", "CHOICE", "PLAN", "PROOF", "CODE"];
    let types: String = kinds.iter().map(|kind| format!("\\reqmantype{{{kind}}}{{requirement}}{{Need: x}}\n")).collect();
    let artifact = "\\begin{requirement}{NEED-STORE-01}[draft][requirement]{Store}\nThe program shall store.\n\n\
                    \\reqterminal[Nothing else.]\n\\end{requirement}\n";
    f.write("docs/s.tex", &format!("\\documentclass{{report}}\n\\usepackage{{reqman}}\n{types}\\begin{{document}}\n\\chapter{{Needs}}\n\\input{{needs}}\n\\end{{document}}\n"));
    f.write("docs/needs.tex", &format!("\\section{{Storage}}\n\n{artifact}"));
    f.write("src/a.rs", "// See NEED-STORE-01, and NEED-GONE-01.\n");
    f.commit_all("Start", None);
    let before = f.reqman(&["check"]);
    assert_has(&before, "NEED-GONE-01");
    assert_eq!(f.reqman(&["skills", "install"]).code, 0);
    let after = f.reqman(&["check"]);
    assert_eq!((after.code, after.stdout), (before.code, before.stdout));
    assert_has(&f.reqman(&["citations"]), "2 citations.");
}

#[test]
fn the_skills_take_the_rules_from_reqman() {
    let f = started();
    f.reqman(&["skills", "install", "--agent", "claude"]);
    let rules = f.reqman(&["rules"]).stdout;
    // The text of the skills has words of its own before the first heading.
    let at = |text: &str| text.find("## Artifact types").expect("the types of artifacts");
    if std::env::var_os("REQMAN_WRITE_RULES").is_some() {
        let release = carried().pop().unwrap().version;
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/skills/{release}/rules.md"));
        let was = std::fs::read_to_string(&file).unwrap();
        return std::fs::write(&file, [&was[..at(&was)], &rules[at(&rules)..]].concat()).unwrap();
    }
    for task in ["write", "edit", "check"] {
        let home = format!(".claude/skills/reqman-{task}-requirements");
        assert!(f.read(&format!("{home}/SKILL.md")).contains("`reqman rules`"), "{home}");
        let held = f.read(&format!("{home}/references/default-rules.md"));
        assert_eq!(held[at(&held)..], rules[at(&rules)..], "{home}: CLAUDE.md says how to write them anew");
    }
}

#[test]
fn a_command_ends_quietly_where_nobody_reads_on() {
    let f = started();
    let mut child = Command::new(env!("CARGO_BIN_EXE_reqman"))
        .arg("-C")
        .arg(f.dir.path())
        .arg("rules")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // As `| head` does once it has its lines.
    drop(child.stdout.take());
    let out = child.wait_with_output().unwrap();
    assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stderr).as_ref()), (Some(3), ""));
}

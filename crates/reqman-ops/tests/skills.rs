//! The skills for coding agents in the repository of a project: how they come
//! there, what an update changes, and what stays as the project has it. Then
//! the texts that reqman carries, against the open format and their releases.

// IMP-TEST.SKILLS-01: satisfy TC-AGENT.SKILLINSTALL-01 partial: steps 1, 4, 5, 6 and 8 but for the command outside of a repository, and step 2 but for the commands that a skill names

use reqman_core::ident::find_idents;
use reqman_core::rules::release_numbers;
use reqman_ops::skills::{agent, carried, Aged, Installed, Kept, Outcome, Release, Skills, AGENTS, SKILL};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::slice::from_ref;

const CLAUDE: &str = ".claude/skills";
const SHARED: &str = ".agents/skills";

/// The repository of a project, by its real path.
struct Project {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Project {
    fn new() -> Project {
        let dir = tempfile::tempdir().unwrap();
        let root = reqman_git::real(dir.path()).unwrap();
        Project { _dir: dir, root }
    }

    fn write(&self, file: &str, text: &str) {
        let at = self.root.join(file);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.root.join(file)).unwrap()
    }

    fn remove(&self, dir: &str) {
        std::fs::remove_dir_all(self.root.join(dir)).unwrap();
    }

    /// Every file of the project, by its path, with its text.
    fn files(&self) -> BTreeMap<String, String> {
        fn go(dir: &Path, root: &Path, out: &mut BTreeMap<String, String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let at = entry.unwrap().path();
                if at.is_dir() {
                    go(&at, root, out);
                } else {
                    let name = at.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/");
                    out.insert(name, std::fs::read_to_string(&at).unwrap());
                }
            }
        }
        let mut out = BTreeMap::new();
        go(&self.root, &self.root, &mut out);
        out
    }

    fn names(&self) -> Vec<String> {
        self.files().into_keys().collect()
    }

    /// The skills of these releases, for this project.
    fn with(&self, releases: &[Release]) -> Skills<'_> {
        Skills::with(&self.root, releases.to_vec())
    }

    fn install(&self, releases: &[Release], dirs: &[&str]) -> Outcome {
        let dirs: Vec<String> = dirs.iter().map(|dir| dir.to_string()).collect();
        let (done, stopped) = self.with(releases).install(&dirs).unwrap().carry_out();
        assert_eq!(stopped, None);
        done
    }

    /// Updates the skills wherever some lie.
    fn update(&self, releases: &[Release]) -> Outcome {
        let skills = self.with(releases);
        let places = skills.places(&skills.installed(&self.names()));
        let dirs: Vec<String> = places.into_iter().filter(|p| !p.holds.is_empty()).map(|p| p.dir).collect();
        let (done, stopped) = skills.update(&dirs).unwrap().carry_out();
        assert_eq!(stopped, None);
        done
    }
}

const LINES: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\n";

/// What `SKILL.md` holds in a release.
fn skill(release: &str, lines: &str) -> String {
    format!("---\nname: look\nmetadata:\n  reqman-release: \"{release}\"\n---\n\n{lines}")
}

/// `LINES` as the later release has them.
fn later() -> String {
    LINES.replace("three", "3").replace("nine", "9")
}

/// Two releases. The later one has other lines, one more skill and one less,
/// and one more file and one less in the skill that both have.
fn releases() -> [Release; 2] {
    let release = |version: &str, files: &[(&str, &str, String)]| {
        let mut skills: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        for (name, file, text) in files {
            skills.entry(name.to_string()).or_default().insert(file.to_string(), text.clone());
        }
        Release { version: version.to_string(), skills }
    };
    [
        release(
            "1.0.0",
            &[
                ("look", SKILL, skill("1.0.0", LINES)),
                ("look", "references/notes.md", LINES.to_string()),
                ("look", "references/old.md", "old\n".to_string()),
                ("gone", SKILL, skill("1.0.0", "gone\n")),
                ("gone", "references/gone.md", "gone\n".to_string()),
            ],
        ),
        release(
            "1.1.0",
            &[
                ("look", SKILL, skill("1.1.0", &later())),
                ("look", "references/notes.md", later()),
                ("look", "references/more.md", "more\n".to_string()),
                ("fresh", SKILL, skill("1.1.0", "fresh\n")),
            ],
        ),
    ]
}

/// The files of a release in a directory of skills.
fn laid_out(release: &Release, dir: &str) -> BTreeMap<String, String> {
    let of = |(name, texts): (&String, &BTreeMap<String, String>)| {
        texts.iter().map(|(file, text)| (format!("{dir}/{name}/{file}"), text.clone())).collect::<Vec<_>>()
    };
    release.skills.iter().flat_map(of).collect()
}

fn installed(dir: &str, name: &str, release: &str) -> Installed {
    Installed { dir: dir.into(), name: name.into(), release: release.into() }
}

#[test]
fn the_skills_go_where_each_agent_looks_for_them() {
    let latest = carried().pop().unwrap();
    let names: Vec<&String> = latest.skills.keys().collect();
    let four = ["reqman-check-requirements", "reqman-edit-requirements", "reqman-read-requirements"];
    assert_eq!(names, [four[0], four[1], four[2], "reqman-write-requirements"]);
    for agent in &AGENTS {
        let project = Project::new();
        project.write("docs/main.tex", "text\n");
        let mut expected = laid_out(&latest, agent.dir);
        let wrote = project.install(&carried(), &[agent.dir]).wrote;
        assert_eq!(wrote.len(), expected.len(), "{}", agent.title);
        assert!(wrote.iter().all(|file| expected.contains_key(file)), "{wrote:?}");
        expected.insert("docs/main.tex".into(), "text\n".into());
        assert_eq!(project.files(), expected, "{}", agent.title);
        // Again, there is nothing to do.
        let dirs = [agent.dir.to_string()];
        assert!(Skills::new(&project.root).install(&dirs).unwrap().is_empty());
        assert_eq!(project.update(&carried()), Outcome::default());
    }
    assert_eq!(agent("claude-code").unwrap().dir, CLAUDE);
    assert_eq!(agent("codex").unwrap().dir, SHARED);
}

#[test]
fn without_a_name_the_skills_go_to_the_agents_of_the_project() {
    let suggested = |files: &[&str]| {
        let project = Project::new();
        files.iter().for_each(|file| project.write(file, "x\n"));
        let skills = Skills::new(&project.root);
        (skills.suggested(), skills.agents().iter().map(|agent| agent.name).collect::<Vec<_>>())
    };
    let [claude, shared] = [CLAUDE, SHARED].map(String::from);
    let both = vec![claude.clone(), shared.clone()];
    assert_eq!(suggested(&["docs/main.tex"]), (both.clone(), vec![]));
    assert_eq!(suggested(&["CLAUDE.md"]), (vec![claude.clone()], vec!["claude-code"]));
    assert_eq!(suggested(&[".codex/config.toml"]), (vec![shared.clone()], vec!["codex"]));
    // These say that some agent reads the shared directory, but not which.
    assert_eq!(suggested(&["AGENTS.md"]), (vec![shared.clone()], vec![]));
    assert_eq!(suggested(&[".agents/skills/x/SKILL.md"]), (vec![shared], vec![]));
    let some = suggested(&[".claude/settings.json", "GEMINI.md", ".qwen/settings.json"]);
    assert_eq!(some, (both, vec!["claude-code", "gemini-cli", "qwen-code"]));
}

#[test]
fn what_is_not_reqmans_stays_as_it_is() {
    let [_, new] = releases();
    let project = Project::new();
    let own = "---\nname: fresh\n---\n\nThe project's own.\n";
    project.write(".claude/skills/fresh/SKILL.md", own);
    let done = project.install(from_ref(&new), &[CLAUDE]);
    assert_eq!(done.wrote.len(), new.skills["look"].len());
    let [(what, why)] = &done.left[..] else { panic!("{:?}", done.left) };
    assert_eq!(what, ".claude/skills/fresh");
    assert!(why.contains("the project's own"), "{why}");
    assert_eq!(project.read(".claude/skills/fresh/SKILL.md"), own);
    assert_eq!(project.update(from_ref(&new)), Outcome::default());

    // A file of somebody's under the name of one of the skill's.
    let project = Project::new();
    project.write(".claude/skills/look/references/more.md", "mine\n");
    let done = project.install(&[new], &[CLAUDE]);
    assert_eq!(done.wrote, [".claude/skills/fresh/SKILL.md"]);
    assert!(done.left[0].1.contains("references/more.md"), "{:?}", done.left);
    assert_eq!(project.read(".claude/skills/look/references/more.md"), "mine\n");
}

#[test]
fn an_update_brings_the_skills_to_the_release_that_runs() {
    let [old, new] = releases();
    let both = [old.clone(), new.clone()];
    let project = Project::new();
    project.install(from_ref(&old), &[CLAUDE, ".tools/skills"]);
    let skills = project.with(&both);
    let here = skills.installed(&project.names());
    let of_old = |dir| [installed(dir, "gone", "1.0.0"), installed(dir, "look", "1.0.0")];
    assert_eq!(here, [of_old(CLAUDE), of_old(".tools/skills")].concat());
    let aged = Aged { release: "1.0.0".into(), later: false, dirs: vec![CLAUDE.into(), ".tools/skills".into()] };
    assert_eq!(skills.aged(&here), [aged]);
    let places = skills.places(&here);
    assert_eq!(places.iter().map(|p| p.dir.as_str()).collect::<Vec<_>>(), [CLAUDE, SHARED, ".tools/skills"]);
    assert_eq!(places.iter().map(|p| p.agents.len()).collect::<Vec<_>>(), [1, AGENTS.len() - 1, 0]);
    let of_release = ("1.0.0".to_string(), vec!["gone".to_string(), "look".to_string()]);
    assert_eq!((&places[0].holds, places[1].holds.len()), (&vec![of_release], 0));
    // An update goes to the directories that it is given, and to no other.
    assert!(skills.update(&[SHARED.to_string()]).unwrap().is_empty());

    let done = project.update(&both);
    let mut expected = laid_out(&new, CLAUDE);
    expected.extend(laid_out(&new, ".tools/skills"));
    assert_eq!(project.files(), expected);
    assert_eq!(done.wrote.len(), expected.len());
    let gone = ["gone/SKILL.md", "gone/references/gone.md", "look/references/old.md"];
    let gone: Vec<String> = gone.iter().flat_map(|f| [CLAUDE, ".tools/skills"].map(|d| format!("{d}/{f}"))).collect();
    assert!(done.removed.len() == gone.len() && gone.iter().all(|f| done.removed.contains(f)), "{:?}", done.removed);
    assert!(!project.root.join(".claude/skills/gone").exists());
    assert!(done.left.is_empty() && done.kept.is_empty(), "{done:?}");
    assert_eq!(skills.aged(&skills.installed(&project.names())), []);

    // One that the project has taken out stays away until somebody asks for it.
    project.remove(".claude/skills/look");
    assert_eq!(project.update(&both), Outcome::default());
    assert!(!project.root.join(".claude/skills/look").exists());
    assert_eq!(project.install(&both, &[CLAUDE]).wrote.len(), new.skills["look"].len());
    assert_eq!(project.files(), expected);

    // So does one that it took out before the update, and a single file.
    let project = Project::new();
    project.install(&[old], &[CLAUDE]);
    project.remove(".claude/skills/gone");
    std::fs::remove_file(project.root.join(".claude/skills/look/references/notes.md")).unwrap();
    let done = project.update(&both);
    assert_eq!(done.removed, [".claude/skills/look/references/old.md"]);
    expected.retain(|file, _| file.starts_with(CLAUDE) && !file.ends_with("notes.md"));
    assert_eq!(project.files(), expected);
}

#[test]
fn what_the_project_has_changed_outlives_an_update() {
    let [old, new] = releases();
    for ends in ["\n", "\r\n"] {
        let as_there = |text: &str| text.replace('\n', ends);
        let project = Project::new();
        project.install(from_ref(&old), &[SHARED]);
        // Line 6 is as before in the later release, and line 3 is not.
        let mine = LINES.replace("six", "six, and more").replace("three", "drei\nund mehr");
        project.write(".agents/skills/look/references/notes.md", &as_there(&mine));
        project.write(".agents/skills/look/SKILL.md", &as_there(&skill("1.0.0", &LINES.replace("one\n", "One.\n"))));
        project.write(".agents/skills/look/mine.md", "mine\n");
        let done = project.update(&[old.clone(), new.clone()]);

        let merged = mine.replace("nine", "9");
        assert_eq!(project.read(".agents/skills/look/references/notes.md"), as_there(&merged));
        let head = skill("1.1.0", &later().replace("one\n", "One.\n"));
        assert_eq!(project.read(".agents/skills/look/SKILL.md"), as_there(&head));
        assert_eq!(project.read(".agents/skills/look/mine.md"), "mine\n");
        let file = ".agents/skills/look/references/notes.md".to_string();
        assert_eq!(done.kept, [Kept { file, line: 3, lines: 2, theirs: "3\n".into() }]);
        // Told once: from here on, the project's lines are its own.
        assert_eq!(project.update(&[old.clone(), new.clone()]), Outcome::default());
    }
}

#[test]
fn what_a_release_no_longer_has_stays_where_the_project_changed_it() {
    let both = releases();
    let project = Project::new();
    project.install(&both[..1], &[CLAUDE]);
    project.write(".claude/skills/gone/references/gone.md", "changed\n");
    project.write(".claude/skills/look/references/old.md", "changed\n");
    let done = project.update(&both);
    assert_eq!(done.removed, [""; 0]);
    let left: Vec<&str> = done.left.iter().map(|(what, _)| what.as_str()).collect();
    assert_eq!(left, [".claude/skills/gone", ".claude/skills/look/references/old.md"]);
    assert_eq!(project.read(".claude/skills/gone/SKILL.md"), skill("1.0.0", "gone\n"));
    assert_eq!(project.read(".claude/skills/look/references/old.md"), "changed\n");
}

#[test]
fn the_skills_of_a_later_release_stay_as_they_are() {
    let [old, new] = releases();
    let project = Project::new();
    project.install(from_ref(&new), &[SHARED]);
    let before = project.files();
    let skills = project.with(from_ref(&old));
    let aged = skills.aged(&skills.installed(&project.names()));
    assert_eq!(aged, [Aged { release: "1.1.0".into(), later: true, dirs: vec![SHARED.into()] }]);
    for done in [project.update(from_ref(&old)), project.install(&[old], &[SHARED])] {
        assert_eq!(done.left.len(), 1, "{:?}", done.left);
        assert!(done.left[0].1.contains("comes from reqman 1.1.0, which is later"), "{:?}", done.left);
        assert_eq!(project.files(), before);
    }

    // A release of which this reqman has no text, such as a changed note.
    let project = Project::new();
    project.write(".claude/skills/look/SKILL.md", &skill("0.9.0", LINES));
    let done = project.update(&[new]);
    assert!(done.left[0].1.contains("names reqman 0.9.0, whose text of it this reqman does not have"), "{done:?}");
    assert_eq!(project.read(".claude/skills/look/SKILL.md"), skill("0.9.0", LINES));
}

#[test]
fn an_installation_that_stopped_goes_on() {
    let both = releases();
    let project = Project::new();
    // A file lies where the second directory is to be.
    project.write(".b", "x\n");
    let dirs = [".a/skills".to_string(), ".b/skills".to_string()];
    let (done, stopped) = project.with(&both).install(&dirs).unwrap().carry_out();
    assert_eq!(done.wrote.len(), laid_out(&both[1], ".a").len());
    assert!(stopped.as_ref().is_some_and(|why| why.starts_with(".b/skills/")), "{stopped:?}");
    std::fs::remove_file(project.root.join(".b")).unwrap();
    let done = project.install(&both, &[".a/skills", ".b/skills"]);
    assert!(done.wrote.iter().all(|file| file.starts_with(".b/")), "{:?}", done.wrote);
    let mut expected = laid_out(&both[1], ".a/skills");
    expected.extend(laid_out(&both[1], ".b/skills"));
    assert_eq!(project.files(), expected);

    // An installation, and then an update, that wrote the first file alone.
    let project = Project::new();
    project.write(".claude/skills/look/references/more.md", "more\n");
    assert_eq!(project.install(&both, &[CLAUDE]).left, []);
    assert_eq!(project.files(), laid_out(&both[1], CLAUDE));
    let project = Project::new();
    project.install(&both[..1], &[CLAUDE]);
    project.write(".claude/skills/look/references/more.md", "more\n");
    project.write(".claude/skills/look/references/notes.md", &later());
    std::fs::remove_file(project.root.join(".claude/skills/look/references/old.md")).unwrap();
    let done = project.update(&both);
    assert!(done.left.is_empty() && done.kept.is_empty(), "{done:?}");
    assert_eq!(project.files(), laid_out(&both[1], CLAUDE));
}

#[test]
fn nothing_is_written_before_all_is_settled() {
    let [_, new] = releases();
    let project = Project::new();
    // A directory lies where a text would be.
    project.write(".agents/skills/look/SKILL.md/x", "x\n");
    let dirs = [CLAUDE.to_string(), SHARED.to_string()];
    assert!(project.with(from_ref(&new)).install(&dirs).is_err());
    assert_eq!(project.names(), [".agents/skills/look/SKILL.md/x"]);
    for (dir, why) in [
        ("", "a directory of their own, below the repository's"),
        (".", "a directory of their own, below the repository's"),
        ("../elsewhere", "leads out of the project's directory"),
        (".git/skills", "what Git keeps"),
        (".agents/skills/look/SKILL.md/x", "is a file"),
    ] {
        let said = project.with(from_ref(&new)).install(&[dir.to_string()]).unwrap_err();
        assert!(said.contains(why), "{dir}: {said}");
    }
}

#[cfg(unix)]
#[test]
fn a_link_is_followed_within_the_project_alone() {
    let [_, new] = releases();
    let (project, elsewhere) = (Project::new(), Project::new());
    std::os::unix::fs::symlink(&elsewhere.root, project.root.join(".agents")).unwrap();
    let said = project.with(from_ref(&new)).install(&[SHARED.to_string()]).unwrap_err();
    assert!(said.contains("leads out of the project's directory"), "{said}");
    elsewhere.write("skills/look/SKILL.md", &skill("1.0.0", LINES));
    assert_eq!(project.with(&releases()).installed(&[]), []);
    assert_eq!(project.update(&releases()), Outcome::default());
    assert_eq!(elsewhere.names(), ["skills/look/SKILL.md"]);

    // Both agents may share one directory: each file is written there once,
    // and named by where it lies.
    let project = Project::new();
    project.write(".agents/x", "x\n");
    std::os::unix::fs::symlink(".agents", project.root.join(".claude")).unwrap();
    let done = project.install(from_ref(&new), &[CLAUDE, SHARED]);
    assert_eq!(done.wrote.len(), laid_out(&new, SHARED).len());
    assert!(done.wrote.iter().all(|file| file.starts_with(".agents/skills/")), "{:?}", done.wrote);
    assert_eq!(project.with(&[new]).installed(&[]).len(), 2);
}

#[test]
fn the_directories_that_git_leaves_out_are_known() {
    let project = Project::new();
    let skills = project.with(&releases());
    let files = |dirs: &[&str]| -> Vec<String> {
        dirs.iter().flat_map(|dir| laid_out(&releases()[1], dir).into_keys()).collect()
    };
    let wrote = files(&[CLAUDE, SHARED]);
    assert!(skills.ignored(&wrote, &wrote).is_empty());
    let ignored = skills.ignored(&wrote, &files(&[SHARED]));
    assert_eq!(ignored.into_iter().collect::<Vec<_>>(), [CLAUDE]);
}

/// Names with their values, in order.
type Fields = Vec<(String, String)>;

/// The fields of a skill: those at the top, and those of its `metadata`. Each
/// is one line in plain letters or in quotation marks, so that every reader of
/// YAML takes it for the same text.
fn fields(text: &str) -> (Fields, Fields) {
    let head = text.strip_prefix("---\n").expect("a skill opens with its fields");
    let (head, _) = head.split_once("\n---\n").expect("the fields end");
    let (mut top, mut metadata) = (Vec::new(), Vec::new());
    for line in head.lines() {
        let (name, value) = line.split_once(':').unwrap_or_else(|| panic!("no field: {line}"));
        let value = value.trim();
        let bare = value.trim_matches('"');
        let quoted = value.len() == bare.len() + 2;
        assert!(quoted || !bare.contains(": ") && !bare.contains(" #") && !bare.contains('"'), "{line}");
        assert!(quoted || !bare.starts_with(['\'', '[', '{', '&', '*', '!', '|', '>', '%', '@', '`', '-', '#']), "{line}");
        match name.strip_prefix("  ") {
            Some(name) => metadata.push((name.to_string(), bare.to_string())),
            None => top.push((name.to_string(), bare.to_string())),
        }
    }
    (top, metadata)
}

#[test]
fn each_skill_keeps_to_the_open_format() {
    for release in carried() {
        for (name, texts) in &release.skills {
            let text = &texts[SKILL];
            let (top, metadata) = fields(text);
            let names: Vec<&str> = top.iter().map(|(name, _)| name.as_str()).collect();
            assert_eq!(names, ["name", "description", "license", "compatibility", "metadata"], "{name}");
            let field = |of: &str| top.iter().find(|(name, _)| name == of).map(|(_, value)| value.as_str()).unwrap();
            assert_eq!(field("name"), name);
            let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
            assert!(name.len() <= 64 && name.chars().all(plain) && !name.contains("--"), "{name}");
            assert!(!name.starts_with('-') && !name.ends_with('-'), "{name}");
            let of_length = |of: &str, most: usize| (1..=most).contains(&field(of).chars().count());
            assert!(of_length("description", 1024) && of_length("compatibility", 500), "{name}");
            assert!(field("metadata").is_empty(), "{name}");
            assert_eq!(metadata, [("reqman-release".to_string(), release.version.clone())], "{name}");
            assert!(text.lines().count() <= 500, "{name}");
            // An agent finds each file through the instructions, and none that is not there.
            let linked: Vec<&str> = text.split("](").skip(1).filter_map(|rest| rest.split(')').next()).collect();
            for link in linked.iter().filter(|link| !link.starts_with('#')) {
                assert!(texts.contains_key(*link), "{name} names {link}");
            }
            for file in texts.keys().filter(|file| *file != SKILL) {
                assert!(file.starts_with("references/") && linked.contains(&file.as_str()), "{name}: {file}");
            }
        }
    }
}

#[test]
fn a_skill_serves_every_agent_and_every_project() {
    // The types that reqman's own specification and a new one declare.
    let declared = ["HLR", "UC", "REQ", "FRE", "ADR", "SDS", "FDS", "TC", "IMP"];
    for release in carried() {
        for (name, file, text) in release.skills.iter().flat_map(|(n, t)| t.iter().map(move |(f, x)| (n, f, x))) {
            let whole = format!("{} {name}/{file}", release.version);
            for agent in &AGENTS {
                assert!(!text.contains(agent.dir) && !text.contains(agent.title), "{whole} names {}", agent.title);
            }
            for word in ["allowed-tools", "$ARGUMENTS", "CLAUDE", "AGENTS.md", "subagent"] {
                assert!(!text.contains(word), "{whole} holds {word}");
            }
            for other in release.skills.keys().filter(|other| *other != name) {
                assert!(!text.contains(other.as_str()), "{whole} names {other}");
            }
            for found in find_idents(text) {
                let prefix = &found.ident.key.prefix;
                assert!(!declared.contains(&prefix.as_str()), "{whole} cites {}", found.ident);
            }
            assert!(text.is_ascii() || text.chars().all(|c| !c.is_control() || c == '\n'), "{whole}");
        }
    }
}

/// The digests of the skills of the releases that are out. Their texts never
/// change again: by them, an update tells what a project has changed. When the
/// version of the workspace goes up, the release before it takes its line
/// here, if it brought skills of its own, with the digest of the texts at its
/// tag.
const OUT: &[(&str, &str)] =
    &[("0.4.0", "3509764e88892ba87c4780e44559f41c07ff24453f89990939ba339122b8edc7")];

#[test]
fn the_texts_of_a_release_stay() {
    let releases = carried();
    let numbers: Vec<_> = releases.iter().map(|release| release_numbers(&release.version)).collect();
    assert!(numbers.windows(2).all(|two| two[0] < two[1]), "the latest release comes last");
    let running = env!("CARGO_PKG_VERSION");
    assert!(numbers.last().unwrap() <= &release_numbers(running));
    for release in &releases {
        let mut digest = Sha256::new();
        for (file, text) in laid_out(release, "") {
            digest.update(format!("{file}\n{}\n{text}", text.len()));
        }
        let digest = format!("{:x}", digest.finalize());
        match OUT.iter().find(|(version, _)| *version == release.version) {
            Some((version, known)) => assert_eq!(digest, *known, "the skills of {version} have changed since it is out"),
            None => assert_eq!(
                release.version, running,
                "{} is out: compare docs/skills/{0} with its tag, and put the digest of its skills into OUT: {digest}",
                release.version
            ),
        }
    }
    assert!(OUT.iter().all(|(version, _)| releases.iter().any(|release| release.version == *version)));
}

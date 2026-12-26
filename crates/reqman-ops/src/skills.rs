//! The skills with which coding agents read, write, edit and check a
//! specification: the texts that reqman carries, and how they come into the
//! repository of a project and are brought up to date there.
//!
//! A skill is a directory of texts in the open format Agent Skills. Each names
//! the release of reqman from which its text is, by which an update tells what
//! the project has changed. Nothing is written before all of it is settled.

// IMP-OPS.SKILLS-01: satisfy SDS-AGENT.SKILLS-01 the four skills of each release, one text for every agent, which the sources of this module name
// IMP-OPS.SKILLINSTALL-01: satisfy FDS-AGENT.SKILLINSTALL-01 partial: steps 2 to 5, the age of step 7, the failures and the invariants; the commands and the editor's server call this

use crate::sources::{directory, joined, replace, text_of, under};
use reqman_core::rules::release_numbers;
use reqman_git::merge::{merge, Merged};
use reqman_git::within;
use reqman_import::source::{ends_as_on_windows, unified};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// The texts of a skill, by their paths in its directory.
pub type Texts = BTreeMap<String, String>;

/// The file that every skill has, with its name and its instructions.
pub const SKILL: &str = "SKILL.md";
const LATEX: &str = "references/latex.md";
const RULES: &str = "references/default-rules.md";

/// The skills of a release, by their names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub skills: BTreeMap<String, Texts>,
}

/// A text of a release, from the sources of reqman.
macro_rules! text {
    ($release:literal, $name:literal) => {
        include_str!(concat!("../../../docs/skills/", $release, "/", $name, ".md"))
    };
}

/// A skill, with the paths and the texts of its files.
type Carried = (&'static str, &'static [(&'static str, &'static str)]);

/// The skills of each release that changed them, the latest last. A release
/// whose skills are those of an earlier one carries them under its version. The
/// texts of one that is out never change: `the_texts_of_a_release_stay` knows
/// their digest.
static CARRIED: &[(&str, &[Carried])] = &[(
    "0.4.0",
    &[
        ("reqman-read-requirements", &[(SKILL, text!("0.4.0", "read")), (LATEX, text!("0.4.0", "latex"))]),
        (
            "reqman-write-requirements",
            &[(SKILL, text!("0.4.0", "write")), (LATEX, text!("0.4.0", "latex")), (RULES, text!("0.4.0", "rules"))],
        ),
        (
            "reqman-edit-requirements",
            &[(SKILL, text!("0.4.0", "edit")), (LATEX, text!("0.4.0", "latex")), (RULES, text!("0.4.0", "rules"))],
        ),
        (
            "reqman-check-requirements",
            &[(SKILL, text!("0.4.0", "check")), (LATEX, text!("0.4.0", "latex")), (RULES, text!("0.4.0", "rules"))],
        ),
    ],
)];

/// The skills that this release of reqman carries, its own last.
pub fn carried() -> Vec<Release> {
    let texts = |files: &[(&str, &str)]| -> Texts {
        // reqman is built for Windows from files that Git ends as there.
        files.iter().map(|(file, text)| (file.to_string(), unified(text.to_string()))).collect()
    };
    let release = |(version, skills): &(&str, &[Carried])| Release {
        version: version.to_string(),
        skills: skills.iter().map(|(name, files)| (name.to_string(), texts(files))).collect(),
    };
    CARRIED.iter().map(release).collect()
}

/// A coding agent that reqman knows.
#[derive(Debug, PartialEq, Eq)]
pub struct Agent {
    /// How a command names it.
    pub name: &'static str,
    pub title: &'static str,
    /// Where it looks for skills, from the root of a repository.
    pub dir: &'static str,
    /// Files and directories in the repository of a project that uses it.
    traces: &'static [&'static str],
}

/// Where Claude Code looks for skills, and where the others do, whose makers
/// have agreed on one directory.
const CLAUDE: &str = ".claude/skills";
const SHARED: &str = ".agents/skills";

/// What tells that some agent uses the shared directory, but not which one.
const SHARED_TRACES: [&str; 2] = ["AGENTS.md", ".agents"];

pub static AGENTS: [Agent; 9] = [
    Agent { name: "claude-code", title: "Claude Code", dir: CLAUDE, traces: &["CLAUDE.md", ".claude"] },
    Agent { name: "codex", title: "Codex", dir: SHARED, traces: &[".codex"] },
    Agent {
        name: "github-copilot",
        title: "GitHub Copilot",
        dir: SHARED,
        traces: &[".github/copilot-instructions.md", ".github/instructions", ".github/skills"],
    },
    Agent { name: "cursor", title: "Cursor", dir: SHARED, traces: &[".cursor", ".cursorrules"] },
    Agent { name: "gemini-cli", title: "Gemini CLI", dir: SHARED, traces: &["GEMINI.md", ".gemini"] },
    Agent { name: "opencode", title: "OpenCode", dir: SHARED, traces: &[".opencode", "opencode.json"] },
    Agent { name: "deep-code", title: "Deep Code", dir: SHARED, traces: &[".deepcode"] },
    Agent { name: "kimi-code", title: "Kimi Code CLI", dir: SHARED, traces: &[".kimi-code"] },
    Agent { name: "qwen-code", title: "Qwen Code", dir: SHARED, traces: &["QWEN.md", ".qwen"] },
];

/// The agent that a user names, also by one word of its name where no other
/// has that word.
pub fn agent(name: &str) -> Result<&'static Agent, String> {
    let name = name.to_ascii_lowercase();
    let holds: Vec<&Agent> = AGENTS.iter().filter(|a| a.name.split('-').any(|word| word == name)).collect();
    AGENTS.iter().find(|a| a.name == name).or((holds.len() == 1).then(|| holds[0])).ok_or_else(|| {
        let known: Vec<&str> = AGENTS.iter().map(|a| a.name).collect();
        format!("reqman knows no agent {name}, but {}. Name the directory of another one with --dir", known.join(", "))
    })
}

/// A skill of reqman's that lies in a repository.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Installed {
    /// The directory of the skills, from the root.
    pub dir: String,
    pub name: String,
    /// The release that it names.
    pub release: String,
}

/// A directory where agents look for skills, or where some of reqman's lie.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub dir: String,
    /// The agents that look there.
    pub agents: Vec<&'static Agent>,
    /// The skills there, under the release that they name, the earliest first.
    pub holds: Vec<(String, Vec<String>)>,
}

/// Skills that come from another release than those that reqman carries last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aged {
    pub release: String,
    /// Whether that release came after this one.
    pub later: bool,
    /// The directories that hold such skills.
    pub dirs: Vec<String>,
}

/// What an installation or an update did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The files written, by their paths from the root.
    pub wrote: Vec<String>,
    /// The files taken away, which the release no longer has.
    pub removed: Vec<String>,
    /// The skills, or single files, that stay as they are, each with the reason.
    pub left: Vec<(String, String)>,
    /// What the project has changed where the release has, too.
    pub kept: Vec<Kept>,
}

/// A passage that stays as the project has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub file: String,
    /// The number of its first line, and how many it has.
    pub line: usize,
    pub lines: usize,
    /// What the release says there.
    pub theirs: String,
}

/// What an installation or an update is to do.
#[derive(Debug, Default)]
pub struct Plan {
    steps: Vec<Step>,
    outcome: Outcome,
}

/// A file to write, or to take away where it is to have no text.
#[derive(Debug)]
struct Step {
    file: String,
    at: PathBuf,
    text: Option<String>,
}

/// The skills that reqman carries, and the repository at `root`.
pub struct Skills<'r> {
    root: &'r Path,
    carried: Vec<Release>,
}

impl<'r> Skills<'r> {
    pub fn new(root: &'r Path) -> Skills<'r> {
        Skills::with(root, carried())
    }

    /// With the skills of these releases, the latest last. There is one at
    /// least.
    pub fn with(root: &'r Path, carried: Vec<Release>) -> Skills<'r> {
        Skills { root, carried }
    }

    /// The release whose skills an installation writes.
    pub fn latest(&self) -> &Release {
        &self.carried[self.carried.len() - 1]
    }

    /// The names that skills of reqman's have, or had.
    fn names(&self) -> BTreeSet<&String> {
        self.carried.iter().flat_map(|release| release.skills.keys()).collect()
    }

    /// The text of a file of the repository, if it is there.
    fn read(&self, file: &str) -> Result<Option<String>, String> {
        let at = within(self.root, file)?;
        match std::fs::symlink_metadata(&at) {
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(None),
            _ => text_of(self.root, file).map(unified).map(Some),
        }
    }

    /// Whether the repository holds a file or a directory of this name.
    fn holds(&self, name: &str) -> bool {
        within(self.root, name).is_ok_and(|at| at.exists())
    }

    /// The directories where an agent of this project looks for skills, as
    /// far as the files of the repository tell.
    pub fn found(&self) -> Vec<&'static str> {
        let by = |dir: &str| self.agents().iter().any(|agent| agent.dir == dir);
        let mut out = Vec::new();
        out.extend(by(CLAUDE).then_some(CLAUDE));
        out.extend((by(SHARED) || SHARED_TRACES.iter().any(|name| self.holds(name))).then_some(SHARED));
        out
    }

    /// The agents of which the repository holds files.
    pub fn agents(&self) -> Vec<&'static Agent> {
        AGENTS.iter().filter(|agent| agent.traces.iter().any(|name| self.holds(name))).collect()
    }

    /// Where the skills go when the user names neither an agent nor a
    /// directory: to the agents that the project uses, or to all.
    pub fn suggested(&self) -> Vec<String> {
        let found = self.found();
        let dirs = if found.is_empty() { vec![CLAUDE, SHARED] } else { found };
        dirs.into_iter().map(String::from).collect()
    }

    /// The path from the root of a directory that a user names, as seen from
    /// `start`.
    pub fn named(&self, start: &Path, place: &Path) -> Result<String, String> {
        let outside = || format!("{} is not in the repository at {}", place.display(), self.root.display());
        under(&start.join(place), self.root).ok_or_else(outside)
    }

    /// These directories, each once, also where one is a link to another.
    /// None may lead out of the repository, or be the repository itself.
    fn each_once(&self, dirs: impl IntoIterator<Item = String>) -> Result<Vec<String>, String> {
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for dir in dirs {
            let at = within(self.root, &dir)?;
            if at == self.root {
                return Err("agents look for skills in a directory of their own, below the repository's".into());
            }
            if at.exists() && !at.is_dir() {
                return Err(format!("{dir} is a file, and no directory for skills"));
            }
            if seen.insert(at) {
                out.push(dir);
            }
        }
        Ok(out)
    }

    /// The skills of reqman's that lie in the repository, whose files `listed`
    /// names. The directories of the agents that reqman knows count also where
    /// Git ignores them.
    pub fn installed(&self, listed: &[String]) -> Vec<Installed> {
        let names = self.names();
        let of_list = listed.iter().filter_map(|file| {
            let (home, _) = file.rsplit_once('/').filter(|(_, last)| *last == SKILL)?;
            let (dir, name) = home.rsplit_once('/')?;
            names.iter().any(|known| *known == name).then(|| dir.to_string())
        });
        let dirs: BTreeSet<String> = [CLAUDE, SHARED].map(String::from).into_iter().chain(of_list).collect();
        let dirs = dirs.into_iter().filter_map(|dir| self.each_once([dir]).ok()).flatten();
        let mut out = Vec::new();
        for dir in self.each_once(dirs).unwrap_or_default() {
            for name in &names {
                let text = self.read(&joined(&joined(&dir, name), SKILL)).ok().flatten();
                if let Some(release) = text.as_deref().and_then(release_of) {
                    out.push(Installed { dir: dir.clone(), name: name.to_string(), release: release.to_string() });
                }
            }
        }
        out
    }

    /// The directories of the agents that reqman knows, and then the others
    /// that hold some of the installed skills.
    pub fn places(&self, installed: &[Installed]) -> Vec<Place> {
        let mut out: Vec<Place> = Vec::new();
        for dir in [CLAUDE, SHARED].into_iter().chain(installed.iter().map(|skill| skill.dir.as_str())) {
            if out.iter().any(|place| place.dir == dir) {
                continue;
            }
            let mut holds: BTreeMap<Vec<u32>, (String, Vec<String>)> = BTreeMap::new();
            for skill in installed.iter().filter(|skill| skill.dir == dir) {
                let of_release = holds.entry(release_numbers(&skill.release)).or_default();
                of_release.0.clone_from(&skill.release);
                of_release.1.push(skill.name.clone());
            }
            let agents = AGENTS.iter().filter(|agent| agent.dir == dir).collect();
            out.push(Place { dir: dir.to_string(), agents, holds: holds.into_values().collect() });
        }
        out
    }

    /// The files that settle what `installed` finds, also those that are not
    /// there yet.
    pub fn files(&self, installed: &[Installed]) -> Vec<String> {
        let homes = self.places(installed).into_iter().map(|place| place.dir);
        homes.flat_map(|dir| self.names().into_iter().map(move |name| joined(&joined(&dir, name), SKILL))).collect()
    }

    /// Those of the installed skills that come from another release than the
    /// ones that reqman carries last (FRE-AGENT.SKILLAGE-01).
    pub fn aged(&self, installed: &[Installed]) -> Vec<Aged> {
        let mine = release_numbers(&self.latest().version);
        let mut out: BTreeMap<Vec<u32>, Aged> = BTreeMap::new();
        for skill in installed {
            let theirs = release_numbers(&skill.release);
            if theirs != mine {
                let later = theirs > mine;
                let aged = Aged { release: skill.release.clone(), later, dirs: Vec::new() };
                let dirs = &mut out.entry(theirs).or_insert(aged).dirs;
                if !dirs.contains(&skill.dir) {
                    dirs.push(skill.dir.clone());
                }
            }
        }
        out.into_values().collect()
    }

    /// Puts the skills into these directories, by their paths from the root,
    /// and updates those that lie there already.
    pub fn install(&self, dirs: &[String]) -> Result<Plan, String> {
        let mut plan = Plan::default();
        for dir in self.each_once(dirs.iter().cloned())? {
            let here = self.installed_in(&dir)?;
            let later = here.values().any(|release| self.is_later(release));
            // The new ones first: once the others name the release, an update
            // takes one that is missing for taken out.
            for name in self.latest().skills.keys().filter(|name| !here.contains_key(*name) && !later) {
                self.add(&mut plan, &joined(&dir, name), name)?;
            }
            for name in here.keys() {
                self.renew(&mut plan, &joined(&dir, name), name)?;
            }
        }
        Ok(plan)
    }

    /// Brings the skills that lie in these directories to the release that
    /// runs.
    pub fn update(&self, dirs: &[String]) -> Result<Plan, String> {
        let mut plan = Plan::default();
        for dir in self.each_once(dirs.iter().cloned())? {
            let here = self.installed_in(&dir)?;
            if here.is_empty() {
                continue;
            }
            // What the releases had that the skills name: such a one that is
            // missing was taken out by the project.
            let bases: Option<Vec<&Release>> = here.values().map(|release| self.carries(release)).collect();
            let had: Option<BTreeSet<&String>> = bases.map(|all| all.iter().flat_map(|r| r.skills.keys()).collect());
            for name in self.latest().skills.keys() {
                if had.as_ref().is_some_and(|had| !had.contains(name)) && !here.contains_key(name) {
                    self.add(&mut plan, &joined(&dir, name), name)?;
                }
            }
            for name in here.keys() {
                self.renew(&mut plan, &joined(&dir, name), name)?;
            }
        }
        Ok(plan)
    }

    /// The skills of reqman's in a directory, each with the release that it
    /// names.
    fn installed_in(&self, dir: &str) -> Result<BTreeMap<String, String>, String> {
        let mut out = BTreeMap::new();
        for name in self.names() {
            let text = self.read(&joined(&joined(dir, name), SKILL))?;
            if let Some(release) = text.as_deref().and_then(release_of) {
                out.insert(name.clone(), release.to_string());
            }
        }
        Ok(out)
    }

    fn is_later(&self, release: &str) -> bool {
        release_numbers(release) > release_numbers(&self.latest().version)
    }

    fn carries(&self, release: &str) -> Option<&Release> {
        self.carried.iter().find(|r| release_numbers(&r.version) == release_numbers(release))
    }

    /// Adds a skill that is not there, unless something else is.
    fn add(&self, plan: &mut Plan, home: &str, name: &str) -> Result<(), String> {
        let mut steps = Vec::new();
        for file in in_order(self.latest().skills[name].keys()) {
            let (path, text) = (joined(home, file), &self.latest().skills[name][file]);
            match self.read(&path)? {
                None => steps.push(self.step(&path, Some(text.clone()))?),
                // Written before something stopped an earlier installation.
                Some(now) if now == *text => {}
                Some(_) => {
                    let why = match file.as_str() {
                        SKILL => "names no release of reqman's, so it is the project's own".to_string(),
                        _ => format!("holds a file {file} that is not reqman's"),
                    };
                    plan.outcome.left.push((home.to_string(), why));
                    return Ok(());
                }
            }
        }
        plan.steps.extend(steps);
        Ok(())
    }

    /// Brings a skill that is there to the release that runs, with what the
    /// project has changed in it.
    fn renew(&self, plan: &mut Plan, home: &str, name: &str) -> Result<(), String> {
        let latest = self.latest();
        let own = self.read(&joined(home, SKILL))?.unwrap_or_default();
        let release = release_of(&own).unwrap_or_default();
        let base = self.carries(release).and_then(|r| r.skills.get(name));
        let Some(base) = base else {
            let why = if self.is_later(release) {
                format!("comes from reqman {release}, which is later than this one")
            } else {
                format!("names reqman {release}, whose text of it this reqman does not have")
            };
            plan.outcome.left.push((home.to_string(), why));
            return Ok(());
        };
        let new = latest.skills.get(name);
        let mut texts: BTreeMap<&String, Option<String>> = BTreeMap::new();
        for file in base.keys().chain(new.into_iter().flat_map(Texts::keys)) {
            texts.insert(file, self.read(&joined(home, file))?);
        }
        let Some(new) = new else {
            // The release no longer has the skill.
            if texts.iter().any(|(file, now)| now.as_ref().is_some_and(|now| *now != base[*file])) {
                let why = format!("is no skill of reqman {} any more, but the project has changed it", latest.version);
                plan.outcome.left.push((home.to_string(), why));
                return Ok(());
            }
            for file in in_order(texts.iter().filter(|(_, now)| now.is_some()).map(|(file, _)| *file)) {
                plan.steps.push(self.step(&joined(home, file), None)?);
            }
            return Ok(());
        };
        for file in in_order(texts.keys().copied()) {
            let path = joined(home, file);
            let step = self.step(&path, None)?;
            match (&texts[file], base.get(file), new.get(file)) {
                (None, None, Some(text)) => plan.steps.push(Step { text: Some(text.clone()), ..step }),
                // The project took it out.
                (None, ..) => {}
                (Some(now), Some(base), Some(new)) => {
                    let Merged { text, clashes } = self.merged(now, base, new)?;
                    plan.outcome.kept.extend(clashes.into_iter().map(|c| Kept {
                        file: step.file.clone(),
                        line: c.line,
                        lines: c.lines,
                        theirs: c.theirs,
                    }));
                    if text != *now {
                        plan.steps.push(Step { text: Some(text), ..step });
                    }
                }
                (Some(now), Some(base), None) if now == base => plan.steps.push(step),
                (Some(now), None, Some(new)) if now == new => {}
                (Some(_), Some(_), _) => {
                    let why = format!("is no part of the skill in reqman {}, but the project has changed it", latest.version);
                    plan.outcome.left.push((step.file, why));
                }
                (Some(_), None, _) => {
                    let why = "is the project's own, where the release has a file of the same name";
                    plan.outcome.left.push((step.file, why.to_string()));
                }
            }
        }
        Ok(())
    }

    /// The text of a file with what the project changed since `base`, and with
    /// what the release changed. The release that it names is always the new
    /// one: a change beside that line would keep the old one there.
    fn merged(&self, now: &str, base: &str, new: &str) -> Result<Merged, String> {
        let version = &self.latest().version;
        let [ours, base] = [now, base].map(|text| naming(text, version));
        if ours == base || base == new {
            let text = if ours == base { new.to_string() } else { ours };
            return Ok(Merged { text, clashes: Vec::new() });
        }
        merge(&ours, &base, new)
    }

    /// A step on a file, which is named by where it lies: a link may lead to
    /// another directory of the repository.
    fn step(&self, path: &str, text: Option<String>) -> Result<Step, String> {
        let at = within(self.root, path)?;
        let file = under(&at, self.root).unwrap_or_else(|| path.to_string());
        Ok(Step { file, at, text })
    }

    /// The directories of these files of the repository that Git leaves out of
    /// a commit, as `listed` says once they are written.
    pub fn ignored(&self, wrote: &[String], listed: &[String]) -> BTreeSet<String> {
        let listed: BTreeSet<&String> = listed.iter().collect();
        let of = |file: &String| {
            let names = self.names();
            let end = names.iter().find_map(|name| file.find(&format!("/{name}/")));
            file[..end.unwrap_or(directory(file).len())].to_string()
        };
        wrote.iter().filter(|file| !listed.contains(file)).map(of).collect()
    }
}

impl Plan {
    /// Whether there is nothing to write and nothing to take away.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Writes the files one by one. Where one cannot be written it stops, and
    /// says why: the same command goes on from there.
    pub fn carry_out(self) -> (Outcome, Option<String>) {
        let mut done = self.outcome;
        for Step { file, at, text } in self.steps {
            let written = match &text {
                Some(text) => write(&at, text),
                None => std::fs::remove_file(&at),
            };
            if let Err(e) = written {
                return (done, Some(format!("{file}: {e}")));
            }
            match text {
                Some(_) => done.wrote.push(file),
                None => {
                    done.removed.push(file);
                    // The directories of the skill that are empty now.
                    let homes = at.ancestors().skip(1).take(2);
                    let _ = homes.map(std::fs::remove_dir).take_while(Result::is_ok).count();
                }
            }
        }
        (done, None)
    }
}

/// Files of a skill, with the one last that names the release: until it is
/// written, the others can be told from what the project has changed.
fn in_order<'a>(files: impl Iterator<Item = &'a String>) -> Vec<&'a String> {
    let mut files: Vec<&String> = files.collect();
    files.sort_by_key(|file| (*file == SKILL, *file));
    files
}

/// Writes a text whole or not at all, with the line ends that the file has.
fn write(at: &Path, text: &str) -> std::io::Result<()> {
    match std::fs::read_to_string(at) {
        Ok(now) if ends_as_on_windows(&now) => replace(at, &text.replace('\n', "\r\n")),
        Ok(_) => replace(at, text),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            at.parent().map_or(Ok(()), std::fs::create_dir_all)?;
            let written = std::fs::File::create_new(at)?.write_all(text.as_bytes());
            written.inspect_err(|_| drop(std::fs::remove_file(at)))
        }
        Err(e) => Err(e),
    }
}

/// The line in the fields of a skill that names the release of its text, in
/// `metadata`, which the format leaves to whoever makes a skill.
const NOTE: &str = "reqman-release:";

/// Where the release stands that a skill names, in the fields before its text.
fn noted(text: &str) -> Option<Range<usize>> {
    let mut at = 0;
    for (n, line) in text.split_inclusive('\n').enumerate() {
        let words = line.trim();
        if (n == 0) != (words == "---") {
            return None;
        }
        if let Some(release) = words.strip_prefix(NOTE) {
            let release = release.trim().trim_matches(['"', '\'']);
            let from = line.find(NOTE)? + NOTE.len();
            let start = at + from + line[from..].find(release)?;
            return (!release_numbers(release).is_empty()).then_some(start..start + release.len());
        }
        at += line.len();
    }
    None
}

/// The release that a skill names.
fn release_of(text: &str) -> Option<&str> {
    noted(text).map(|at| &text[at])
}

/// The text with another release named, where it names one.
fn naming(text: &str, release: &str) -> String {
    noted(text).map_or_else(|| text.to_string(), |at| [&text[..at.start], release, &text[at.end..]].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_release_that_a_skill_names_stands_in_its_fields() {
        let text = "---\nname: x\nmetadata:\n  author: someone\n  reqman-release: \"0.4.0\"\n---\n\nreqman-release: 1.0.0\n";
        assert_eq!(release_of(text), Some("0.4.0"));
        assert_eq!(naming(text, "0.10.0"), text.replace("0.4.0", "0.10.0"));
        assert_eq!(release_of("---\nmetadata:\n    reqman-release: 0.4.0\n---\n"), Some("0.4.0"));
        for none in [
            "",
            "reqman-release: 0.4.0\n",
            "---\nname: x\n---\nreqman-release: 0.4.0\n",
            "---\nmetadata:\n  reqman-release: latest\n---\n",
            "---\nmetadata:\n  reqman-release:\n---\n",
        ] {
            assert_eq!(release_of(none), None, "{none}");
            assert_eq!(naming(none, "0.5.0"), none);
        }
    }

    #[test]
    fn an_agent_goes_by_its_name_or_by_a_word_of_it() {
        assert_eq!(agent("claude-code").unwrap().title, "Claude Code");
        assert_eq!(agent("Claude").unwrap().dir, ".claude/skills");
        assert_eq!(agent("copilot").unwrap().name, "github-copilot");
        assert_eq!(agent("qwen").unwrap().dir, ".agents/skills");
        for unknown in ["code", "", "nobody"] {
            let why = agent(unknown).unwrap_err();
            assert!(why.contains("claude-code, codex, github-copilot") && why.contains("--dir"), "{why}");
        }
    }
}

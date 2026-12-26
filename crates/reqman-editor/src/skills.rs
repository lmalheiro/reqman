//! The skills for coding agents, as the page shows them to the user of this
//! machine, and has them installed and updated.

// IMP-EDITOR.SKILLS-01: satisfy FDS-AGENT.SKILLINSTALL-01 partial: of steps 1, 4, 6 and 7, what the client does; server.rs refuses it to whoever signed in, and session.rs tells the releases for the menu

use reqman_api as api;
use reqman_git::Repo;
use reqman_ops::skills::{Installed, Kept, Place, Skills};
use std::path::Path;

/// Where agents look for skills in the repository, and what lies there.
pub fn there(repo: &Repo) -> Result<Vec<api::SkillPlace>, String> {
    let skills = Skills::new(&repo.root);
    Ok(shown(&skills, &skills.installed(&repo.working_files()?)))
}

/// Puts the skills into a directory, or updates those that lie there.
pub fn put(repo: &Repo, wish: &api::PutSkills) -> Result<api::SkillsPut, String> {
    let skills = Skills::new(&repo.root);
    let dirs = [skills.named(&repo.root, Path::new(wish.dir.trim()))?];
    let plan = if wish.update { skills.update(&dirs)? } else { skills.install(&dirs)? };
    let (done, stopped) = plan.carry_out();
    let listed = repo.working_files()?;
    let kept = |k: Kept| api::KeptLines { file: k.file, line: k.line, lines: k.lines, theirs: k.theirs };
    Ok(api::SkillsPut {
        ignored: !skills.ignored(&done.wrote, &listed).is_empty(),
        now: shown(&skills, &skills.installed(&listed)),
        wrote: done.wrote,
        removed: done.removed,
        left: done.left,
        kept: done.kept.into_iter().map(kept).collect(),
        stopped,
    })
}

fn shown(skills: &Skills, installed: &[Installed]) -> Vec<api::SkillPlace> {
    let used = skills.agents();
    let place = |p: Place| {
        let agents = p.agents.iter().map(|a| api::SkillAgent { title: a.title.to_string(), used: used.contains(a) });
        api::SkillPlace { agents: agents.collect(), state: state(skills, installed, &p.dir), dir: p.dir }
    };
    skills.places(installed).into_iter().map(place).collect()
}

fn state(skills: &Skills, installed: &[Installed], dir: &str) -> api::SkillState {
    let here: Vec<Installed> = installed.iter().filter(|skill| skill.dir == dir).cloned().collect();
    let aged = skills.aged(&here);
    let lacks = |name: &&String| !here.iter().any(|skill| skill.name == **name);
    let lacking: Vec<String> = skills.latest().skills.keys().filter(lacks).cloned().collect();
    // An update leaves those of a later release alone, and brings the others up.
    match (aged.iter().find(|a| !a.later), aged.first()) {
        _ if here.is_empty() => api::SkillState::None,
        (Some(earlier), _) => api::SkillState::Behind(earlier.release.clone()),
        (None, Some(later)) => api::SkillState::Ahead(later.release.clone()),
        (None, None) if lacking.is_empty() => api::SkillState::Current,
        (None, None) => api::SkillState::Lacks(lacking),
    }
}

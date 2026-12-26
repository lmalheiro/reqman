//! The Markdown that the commands print and the MCP tools return: one
//! rendering for both surfaces (ADR-AGENT.PROTOCOL-01).

// IMP-OPS.DIGEST-01: trace HLR-COLLAB.DIGEST-01 the account of a change artifact by artifact: differences, breaches brought in, dependents made suspect
// IMP-OPS.GUIDANCE-01: trace FRE-AGENT.RULEDOC-01 each rule with its explanation, an example of a breach and of its fix
// IMP-OPS.SKILLTEXT-01: satisfy FDS-AGENT.SKILLINSTALL-01 partial: step 6, and the words of step 7
// IMP-OPS.RULEBLOCK-01: trace FRE-AGENT.RULEBLOCK-01 each rule marked as blocking or not for the project

use crate::skills::{Aged, Installed, Kept, Outcome, Skills};
use crate::{ChangeCheck, Version};
use reqman_core::check::{render_breach, Diagnostic};
use reqman_core::cite::{CiteKind, Citation};
use reqman_core::diff;
use reqman_core::edits::Renames;
use reqman_core::ident::Key;
use reqman_core::impact::Reached;
use reqman_core::marks::{self, Mark, Waiting};
use reqman_core::model::{Artifact, ArtifactType, Project, RelKind, Role, RulesConfig, Status};
use reqman_core::rules;
use reqman_core::{State, RELEASE};
use std::collections::BTreeMap;

/// The artifacts whose identifier, title or body hold every term, letter
/// case aside (HLR-VIEW.SEARCH-01).
pub fn search(state: &State, terms: &[String]) -> String {
    let terms: Vec<String> = terms.iter().map(|t| t.to_lowercase()).collect();
    let mut out = String::new();
    let mut n = 0;
    for a in state.artifacts_in_order() {
        let hay = format!("{} {} {}", a.id, a.title, a.body).to_lowercase();
        if terms.iter().all(|t| hay.contains(t)) {
            out.push_str(&format!("- {} — {} [{}]\n", a.id, a.title, a.status));
            n += 1;
        }
    }
    format!("{n} artifacts match.\n\n{out}")
}

/// The specification in figures: artifacts by type and status, and by
/// domain (HLR-VIEW.DOMAIN-01).
pub fn overview(state: &State) -> String {
    let p = &state.project;
    let mut out = format!("# {}\n\n", p.project.name);
    out.push_str("| Type | Role | ");
    for s in Status::ALL {
        out.push_str(&format!("{s} | "));
    }
    out.push_str("total |\n|---|---|");
    out.push_str(&"---|".repeat(Status::ALL.len() + 1));
    out.push('\n');
    let mut prefixes: Vec<String> = p.types.iter().map(|t| t.prefix.clone()).collect();
    for a in state.artifacts.values() {
        if !prefixes.contains(&a.id.key.prefix) {
            prefixes.push(a.id.key.prefix.clone());
        }
    }
    for prefix in &prefixes {
        let role = p.role_of(prefix).map(|r| r.name()).unwrap_or("undeclared");
        out.push_str(&format!("| {prefix} | {role} | "));
        let mut total = 0;
        for s in Status::ALL {
            let n = state
                .artifacts
                .values()
                .filter(|a| &a.id.key.prefix == prefix && a.status == s)
                .count();
            total += n;
            out.push_str(&format!("{n} | "));
        }
        out.push_str(&format!("{total} |\n"));
    }
    let mut domains: BTreeMap<&str, BTreeMap<&str, usize>> = BTreeMap::new();
    for a in state.artifacts.values() {
        *domains
            .entry(a.id.domain())
            .or_default()
            .entry(a.id.key.prefix.as_str())
            .or_default() += 1;
    }
    out.push_str("\n## Domains\n\n");
    for (d, counts) in domains {
        let total: usize = counts.values().sum();
        let parts: Vec<String> = counts.iter().map(|(p, n)| format!("{n} {p}")).collect();
        out.push_str(&format!("- **{d}**: {total} ({})\n", parts.join(", ")));
    }
    out
}

/// The artifacts that a change alters and the dependents that it reaches, each
/// of these with a shortest chain, and the citations of them all in the code
/// (HLR-IMPACT.ANALYSIS-01, HLR-IMPACT.SOURCE-01).
pub fn impact(reached: &[Reached]) -> String {
    let altered: Vec<&str> = reached.iter().filter(|r| r.depth == 0).map(|r| r.id.as_str()).collect();
    if altered.is_empty() {
        return "No artifact is altered.\n".to_string();
    }
    let dependents = counted(reached.len() - altered.len(), "dependent", "dependents");
    let mut out = format!("Impact of altering {}: {dependents} reached.\n", altered.join(", "));
    let mut depth = None;
    for r in reached {
        if depth != Some(r.depth) {
            depth = Some(r.depth);
            let part = if r.depth == 0 { "Altered".to_string() } else { format!("Depth {}", r.depth) };
            out.push_str(&format!("\n## {part}\n\n"));
        }
        out.push_str(&format!("- {} — {}\n", r.id, r.title));
        if r.depth > 0 {
            out.push_str(&format!("  chain: {}\n", r.chain.join(" ")));
        }
        for c in &r.citations {
            out.push_str(&format!("  cited: {}:{} ({})\n", c.file, c.line, cite_kind(c)));
        }
    }
    out
}

fn cite_kind(c: &Citation) -> String {
    match (&c.kind, &c.marker) {
        (CiteKind::Marker, Some(m)) => format!("marker {} {} {}", m.id, m.rel, c.cited),
        (CiteKind::TestName, _) => format!("test name, {}", c.cited),
        _ => format!("mention of {}", c.cited),
    }
}

/// The suspect artifacts, each with the alterations not yet reviewed, and
/// the agents' reviews that wait for a human user.
pub fn suspects(state: &State, open: &[Mark], waiting: &[Waiting]) -> String {
    let mut by_dep: BTreeMap<&Key, Vec<&Mark>> = BTreeMap::new();
    for m in open {
        by_dep.entry(&m.dependent).or_default().push(m);
    }
    let mut out = format!("{} suspect artifacts.\n\n", by_dep.len());
    for (k, ms) in by_dep {
        let id = state.get(k).map(|a| a.id.to_string()).unwrap_or_else(|| k.to_string());
        out.push_str(&format!("- {id}\n"));
        for m in ms {
            out.push_str(&format!(
                "  - {} in {} ({}, {}); review it with `reqman review {id} --answers {}`\n",
                m.alteration_label(),
                &m.change_set.id[..m.change_set.id.len().min(10)],
                m.change_set.author,
                m.change_set.time,
                m.alteration.answered_by()
            ));
        }
    }
    if !waiting.is_empty() {
        out.push_str(&format!("\n{} reviews by agents wait for a human user's approval:\n\n", waiting.len()));
        for w in waiting {
            out.push_str(&format!(
                "- {}: {} answers {} with `{}`, by {}; approve it with `reqman approve {}`\n",
                w.review, w.dependent, w.answers, w.verdict, w.agent, w.review
            ));
        }
    }
    out
}

/// Names of roles as a list in words, such as "a decision or a design".
fn any_of(roles: &[Role]) -> String {
    if Role::ALL.iter().all(|r| roles.contains(r)) {
        return "any artifact".to_string();
    }
    let names: Vec<String> = roles.iter().map(|r| format!("{} {}", r.article(), r.name())).collect();
    match names.as_slice() {
        [] => "no artifact".to_string(),
        [one] => one.clone(),
        [others @ .., last] => format!("{} or {last}", others.join(", ")),
    }
}

/// The roles that a kind of relationship joins in a project, in words: the
/// sources that may point at the same targets are named together.
fn joins(rules: &RulesConfig, kind: RelKind) -> String {
    let mut lines: Vec<(Vec<Role>, &[Role])> = Vec::new();
    for source in Role::ALL {
        let targets = rules.targets(kind, source);
        match lines.iter_mut().find(|(_, t)| *t == targets) {
            Some((sources, _)) => sources.push(source),
            None => lines.push((vec![source], targets)),
        }
    }
    lines.retain(|(_, targets)| !targets.is_empty());
    if lines.is_empty() {
        return "joins no artifacts".to_string();
    }
    let words = |(sources, targets): &(Vec<Role>, &[Role])| format!("from {} to {}", any_of(sources), any_of(targets));
    lines.iter().map(words).collect::<Vec<_>>().join("; ")
}

/// A type with what the project says of it: a project file may give no more
/// than its role.
fn type_line(t: &ArtifactType) -> String {
    let stereotype = if t.stereotype.is_empty() { String::new() } else { format!(", «{}»", t.stereotype) };
    let terminal = if t.terminal { ", terminal" } else { "" };
    let description = if t.description.is_empty() { String::new() } else { format!(": {}", t.description) };
    format!("- **{}** ({}{stereotype}{terminal}){description}\n", t.prefix, t.role.name())
}

/// The project's authoring rules (HLR-AGENT.GUIDANCE-01): its artifact
/// types, what each kind of relationship joins, and each rule with its state,
/// its explanation and its examples.
pub fn rules_text(project: &Project) -> String {
    let mut out = String::from("# Authoring rules\n\n");
    let types: String = project.types.iter().map(type_line).collect();
    if !types.is_empty() {
        out.push_str(&format!("## Artifact types\n\n{types}\n"));
    }
    out.push_str("## Relationships\n\n");
    for kind in RelKind::ALL {
        out.push_str(&format!("- **{kind}**: {}\n", joins(&project.rules, kind)));
    }
    out.push_str("\n## Rules\n\n");
    for r in rules::RULES {
        let (on, blocking) = rules::effective(project, r.id);
        let state = match (on, blocking) {
            (false, _) if rules::newer(project, r) => &format!(
                "off: it came with reqman {}, and the project takes the default rules of {}",
                r.added, project.rules.defaults
            ),
            (false, _) => "off",
            (true, true) => "on, blocking",
            (true, false) => "on, not blocking",
        };
        out.push_str(&format!(
            "### {} — {} ({state})\n\n{}\n\n- Breach: {}\n- Fix: {}\n\n",
            r.id, r.summary, r.explanation, r.breach, r.fix
        ));
    }
    out.push_str(&format!(
        "Settings: titles of at most {} characters; vague terms: {}; escape clauses: {}.\n",
        project.rules.title_limit,
        project.rules.vague_terms.join(", "),
        project.rules.escape_clauses.join(", ")
    ));
    out
}

/// What reqman has of skills for coding agents, and what of them lies in the
/// repository.
pub fn skills(skills: &Skills, installed: &[Installed]) -> String {
    let latest = skills.latest();
    let mut out = format!("reqman {RELEASE} has these skills for coding agents:\n\n");
    for name in latest.skills.keys() {
        out.push_str(&format!("- {name}\n"));
    }
    out.push_str("\nIn this repository:\n\n");
    for place in skills.places(installed) {
        let titles: Vec<&str> = place.agents.iter().map(|agent| agent.title).collect();
        let agents = if titles.is_empty() { String::new() } else { format!(", for {}", listed(&titles)) };
        let of_release = |(release, names): &(String, Vec<String>)| {
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            format!("{} of reqman {release}", listed(&names))
        };
        let here: Vec<String> = place.holds.iter().map(of_release).collect();
        let here = if here.is_empty() { "none".to_string() } else { here.join("; ") };
        out.push_str(&format!("- {}{agents}: {here}\n", place.dir));
    }
    let aged = skills_age(&skills.aged(installed));
    let next = if installed.is_empty() {
        "`reqman skills install` puts them there.\n".to_string()
    } else {
        aged.iter().map(|line| format!("{line}.\n")).collect()
    };
    if !next.is_empty() {
        out.push_str(&format!("\n{next}"));
    }
    out
}

/// What to tell of skills that come from another release (FRE-AGENT.SKILLAGE-01).
pub fn skills_age(aged: &[Aged]) -> Vec<String> {
    let line = |a: &Aged| {
        let dirs: Vec<&str> = a.dirs.iter().map(String::as_str).collect();
        let what = format!("the skills in {} come from reqman {}", listed(&dirs), a.release);
        if a.later {
            format!("{what}, and this is reqman {RELEASE}, an earlier one: it may lack what they ask of it")
        } else {
            format!("{what}, and this is reqman {RELEASE}: `reqman skills update` brings them to it")
        }
    };
    aged.iter().map(line).collect()
}

/// What an installation or an update of the skills did.
pub fn skills_outcome(done: &Outcome) -> String {
    let mut out = String::new();
    let mut part = |head: &str, lines: Vec<String>| {
        if !lines.is_empty() {
            let blank = if out.is_empty() { "" } else { "\n" };
            out.push_str(&format!("{blank}{head}\n{}", lines.concat()));
        }
    };
    let named = |files: &[String]| files.iter().map(|file| format!("  {file}\n")).collect();
    part("Wrote:", named(&done.wrote));
    part(&format!("Took away what reqman {RELEASE} no longer has:"), named(&done.removed));
    part("Left as it is:", done.left.iter().map(|(what, why)| format!("  {what}: it {why}\n")).collect());
    let kept = |k: &Kept| {
        let place = match k.lines {
            0 => format!("before line {}, where the project took lines out", k.line),
            1 => format!("line {}", k.line),
            n => format!("lines {} to {}", k.line, k.line + n - 1),
        };
        let theirs: String = k.theirs.lines().map(|line| format!("    {line}\n")).collect();
        let says = if theirs.is_empty() { "has nothing there.\n".to_string() } else { format!("says there:\n{theirs}") };
        format!("  {}, {place}. The release {says}", k.file)
    };
    part("Kept what the project changed, where the release differs:", done.kept.iter().map(kept).collect());
    out
}

/// Names in a sentence: `a, b and c`.
fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

/// A number with what it counts.
pub fn counted(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

pub fn citations_text(cites: &[Citation], filter: Option<&Key>) -> String {
    let list: Vec<&Citation> = cites
        .iter()
        .filter(|c| filter.is_none_or(|k| c.cited.key == *k))
        .collect();
    let mut out = format!("{}.\n\n", counted(list.len(), "citation", "citations"));
    for c in list {
        out.push_str(&format!("- {}:{} {}\n", c.file, c.line, cite_kind(c)));
    }
    out
}

pub fn history_text(versions: &[Version]) -> String {
    let mut out = String::new();
    for v in versions {
        out.push_str(&format!(
            "- {} [{}] — {}\n  {} by {} <{}>, {}\n",
            v.id,
            v.status,
            v.title,
            &v.commit.id[..v.commit.id.len().min(10)],
            v.commit.author,
            v.commit.email,
            v.commit.time
        ));
    }
    if out.is_empty() {
        out.push_str("No version on the main line yet.\n");
    }
    out
}

/// A change, artifact by artifact: each artifact it adds, alters or
/// removes, with its differences, the breaches it brings into it, and the
/// dependents it would make suspect (HLR-COLLAB.DIGEST-01).
pub fn digest(base: &State, head: &State, brought_in: &[Diagnostic]) -> String {
    let mut out = String::from("# The change, artifact by artifact\n\n");
    // Each artifact once, with what it was and what it is, by its last key.
    let renames = Renames::between(base, head);
    let mut both: BTreeMap<&Key, (Option<&Artifact>, Option<&Artifact>)> = BTreeMap::new();
    for b in base.artifacts.values() {
        both.entry(renames.of(b.key())).or_default().0 = Some(b);
    }
    for h in head.artifacts.values() {
        both.entry(h.key()).or_default().1 = Some(h);
    }
    let alterations = marks::alterations(base, head);
    let text = |a: Option<&Artifact>| a.map(|a| format!("{}\n\n{}", a.title, a.body)).unwrap_or_default();
    let mut n = 0;
    for (k, (b, h)) in both {
        let verb = match (b, h) {
            (None, _) => "added".to_string(),
            (_, None) => "removed".to_string(),
            (Some(b), Some(h)) if b.key() != h.key() => format!("renamed from {}", b.id),
            (Some(b), Some(h)) if b != h => "altered".to_string(),
            _ => continue,
        };
        let (old, new) = (text(b), text(h));
        n += 1;
        let id = h.or(b).map(|a| a.id.to_string()).unwrap_or_default();
        out.push_str(&format!("## {id} — {verb}\n\n"));
        if let (Some(b), Some(h)) = (b, h) {
            if b.status != h.status {
                out.push_str(&format!("Status: {} → {}\n\n", b.status, h.status));
            }
            if b.relationships != h.relationships || b.obligations != h.obligations {
                out.push_str("Relationships or obligations changed.\n\n");
            }
        }
        if old != new {
            out.push_str("```diff\n");
            out.push_str(&diff::word_diff(&old, &new));
            out.push_str("\n```\n\n");
        }
        let here: Vec<&Diagnostic> = brought_in
            .iter()
            .filter(|d| d.place.anchor() == k.to_string())
            .collect();
        if !here.is_empty() {
            out.push_str("Breaches brought in:\n\n");
            for d in here {
                out.push_str(&render_breach(d));
            }
            out.push('\n');
        }
        if let Some(alt) = alterations.iter().find(|a| b.is_some_and(|b| b.id == a.before)) {
            let deps: Vec<String> = base
                .dependents(&alt.before.key)
                .into_iter()
                .filter_map(|(d, _)| base.get(&d).map(|a| a.id.to_string()))
                .collect();
            if !deps.is_empty() {
                out.push_str(&format!("Makes suspect: {}\n\n", deps.join(", ")));
            }
        }
    }
    if n == 0 {
        out.push_str("The change alters no artifact.\n");
    }
    out
}

/// The check of a change, as continuous integration prints it.
pub fn change_text(cc: &ChangeCheck) -> String {
    let mut out = String::new();
    let base = cc.base.as_ref().map(|b| b.state.clone()).unwrap_or_else(|| "nothing".to_string());
    out.push_str(&format!(
        "Check of the change from {base} to {}: {} brought in, {} blocking.\n\n",
        cc.head.state,
        counted(cc.brought_in.len(), "breach", "breaches"),
        cc.brought_in.iter().filter(|d| d.blocking).count()
    ));
    for d in &cc.brought_in {
        out.push_str(&render_breach(d));
    }
    out.push_str(if cc.fails() {
        "\nThe change fails its check.\n"
    } else {
        "\nThe change passes its check.\n"
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rules_say_what_each_kind_joins() {
        let mut rules = RulesConfig::default();
        assert_eq!(
            joins(&rules, RelKind::Refine),
            "from a requirement, a use case, a test case or an implementation to a requirement; \
             from a decision to a requirement or a decision; \
             from a design to a requirement, a decision or a design"
        );
        assert_eq!(joins(&rules, RelKind::Verify), "from a test case to any artifact");
        assert_eq!(joins(&rules, RelKind::Trace), "from any artifact to any artifact");
        rules.roles.insert(RelKind::Verify, [(Role::TestCase, vec![])].into());
        assert_eq!(joins(&rules, RelKind::Verify), "joins no artifacts");
    }

    #[test]
    fn the_rules_say_of_a_type_what_the_project_file_does() {
        let project = |text: &str| reqman_core::format::parse_project(text).unwrap();
        let bare = project("[[type]]\nprefix = \"DSE\"\nrole = \"decision\"\n");
        assert!(rules_text(&bare).contains("## Artifact types\n\n- **DSE** (decision)\n\n## Relationships"));
        let whole = "[[type]]\nprefix = \"TC\"\nrole = \"test-case\"\nstereotype = \"verify\"\n\
                     description = \"Test Case: shows that it holds.\"\nterminal = true\n";
        assert!(rules_text(&project(whole)).contains("- **TC** (test case, «verify», terminal): Test Case: shows"));
        assert!(!rules_text(&project("")).contains("Artifact types"));
    }
}

//! The checks of a specification, their diagnostics and their report
//! (FDS-CHECK.PIPELINE-02, SDS-CHECK.DIAGNOSTIC-01, ADR-CHECK.REPORT-01).
//!
//! Each check is a pure function of a state, the citation index of the
//! governed system's code and the open suspect marks. The comparison of two
//! revisions, which continuous integration runs (ADR-CHECK.CI-02), adds the
//! rules that need both and counts the breaches that a change brings in.

// IMP-CORE.CHECK-01: satisfy FDS-CHECK.PIPELINE-02 partial: steps 2 to 6 on a state read from a working copy or a revision; the service's jobs are left for later
// IMP-CORE.DIAGNOSTIC-01: satisfy SDS-CHECK.DIAGNOSTIC-01 diagnostics with rule, blocking, place, words, related places and fingerprint; the report in JSON and SARIF 2.1.0
// IMP-CORE.FORMERCHECK-01: satisfy FDS-EDIT.RENAME-02 partial: step 6, the breaches of renames and former keys
// IMP-CORE.EXTERNALCHECK-01: satisfy FDS-INTEROP.EXTERNALS-01 partial: steps 2 and 3, the rows checked and counted toward the obligations

use crate::cite::{CiteKind, Citation};
use crate::format;
use crate::ident::{Ident, Key};
use crate::marks::Mark;
use crate::model::{Artifact, ObTarget, Obligation, Project, RelKind, Role, RulesConfig};
use crate::records::CONFLICT_DECISIONS;
use crate::rules::{self, ReportSection};
use crate::state::State;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Where a diagnostic lies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Place {
    /// An artifact, at its version, with its file in the specification, and
    /// the line where it starts, if it shares the file with others.
    Artifact {
        id: String,
        file: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        line: Option<u32>,
    },
    /// A narrative section, in the same way.
    Section {
        name: String,
        file: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        line: Option<u32>,
    },
    /// Another file of the specification, relative to its directory, with
    /// the line, if it has lines.
    SpecFile { file: String, line: Option<u32> },
    /// A file of the governed system's repository, relative to its root.
    File { file: String, line: Option<u32> },
    /// The project as a whole.
    Project,
}

impl Place {
    pub fn artifact(a: &Artifact) -> Place {
        Place::Artifact {
            id: a.id.to_string(),
            file: format::artifact_path(a.key()),
            line: None,
        }
    }

    /// What a fingerprint names: the artifact's key, without its version, or
    /// the file's path, without the line (FRE-CHECK.BASELINE-01).
    pub fn anchor(&self) -> String {
        match self {
            Place::Artifact { id, .. } => match Ident::parse(id) {
                Ok(i) => i.key.to_string(),
                Err(_) => id.clone(),
            },
            Place::Section { name, .. } => format!("section {name}"),
            Place::SpecFile { file, .. } | Place::File { file, .. } => file.clone(),
            Place::Project => "project".to_string(),
        }
    }

    pub fn display(&self) -> String {
        let at = |file: &str, line: &Option<u32>| match line {
            Some(l) => format!("{file}:{l}"),
            None => file.to_string(),
        };
        match self {
            Place::Artifact { id, file, line } => format!("{id} ({})", at(file, line)),
            Place::Section { name, file, line } => format!("section {name} ({})", at(file, line)),
            Place::SpecFile { file, line } | Place::File { file, line } => at(file, line),
            Place::Project => "the project".to_string(),
        }
    }
}

/// A diagnostic: a breach of a rule, or an entry of a report's section.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub rule: String,
    pub blocking: bool,
    pub place: Place,
    /// The words concerned (FRE-CHECK.WORDS-01).
    pub words: String,
    pub message: String,
    /// Related places, in their order, such as the steps of a cycle.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub related: Vec<String>,
    pub fingerprint: String,
}

impl Diagnostic {
    /// A diagnostic of a rule, or none if the project turns the rule off.
    pub fn new(
        project: &Project,
        rule: &str,
        place: Place,
        words: impl Into<String>,
        message: impl Into<String>,
    ) -> Option<Diagnostic> {
        let (on, blocking) = rules::effective(project, rule);
        if !on {
            return None;
        }
        let words = words.into();
        let fingerprint = fingerprint(rule, &place.anchor(), &words);
        Some(Diagnostic {
            rule: rule.to_string(),
            blocking,
            place,
            words,
            message: message.into(),
            related: Vec::new(),
            fingerprint,
        })
    }

    pub fn section(&self) -> ReportSection {
        rules::info(&self.rule)
            .map(|r| r.section)
            .unwrap_or(ReportSection::Breaches)
    }
}

/// A digest of the rule, the place without its line, and the words.
pub fn fingerprint(rule: &str, anchor: &str, words: &str) -> String {
    let mut h = Sha256::new();
    h.update(rule.as_bytes());
    h.update([0]);
    h.update(anchor.as_bytes());
    h.update([0]);
    h.update(words.as_bytes());
    h.finalize()[..16].iter().map(|b| format!("{b:02x}")).collect()
}

/// An artifact that an obligation names and the specification does not hold
/// yet, with the obligations that name it (FRE-CHECK.PLAN-01).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Planned {
    pub id: String,
    pub expected_by: Vec<Expectation>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Expectation {
    pub source: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub artifacts: usize,
    pub relationships: usize,
    pub obligations: usize,
    pub unmet: usize,
    pub planned: usize,
    pub unaccounted: usize,
    pub orphans: usize,
    pub open: usize,
    pub breaches: usize,
    pub blocking: usize,
}

/// The report of a specification's checks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Report {
    /// The state checked: a revision, or the working copy.
    pub state: String,
    pub counts: Counts,
    /// Whether the suspect artifacts are among the open items.
    pub suspects: bool,
    pub diagnostics: Vec<Diagnostic>,
    pub plan: Vec<Planned>,
}

/// What the checks read.
pub struct Input<'a> {
    pub state: &'a State,
    pub label: String,
    /// The breaches of the format found reading the state.
    pub format: &'a [Diagnostic],
    pub citations: &'a [Citation],
    /// The open suspect marks, where the caller derived them.
    pub marks: Option<&'a [Mark]>,
}

/// What a relationship says that joins two roles as the project's rules do not
/// let its kind (FRE-CHECK.ROLES-01): which one it is, and what can join them
/// instead.
fn roles_refused(rules: &RulesConfig, kind: RelKind, source: Role, target: &Ident, role: Role) -> String {
    // A copy, or a conflict, says nothing of how the two relate.
    let instead: Vec<&str> = RelKind::ALL
        .into_iter()
        .filter(|k| !matches!(k, RelKind::Copies | RelKind::ConflictsWith) && rules.allows(*k, source, role))
        .map(RelKind::verb)
        .collect();
    let can = match instead.as_slice() {
        [] => format!("cannot {} one", kind.verb()),
        [one] => format!("can {one} one, not {} it", kind.verb()),
        [others @ .., last] => format!("can {} or {last} one, not {} it", others.join(", "), kind.verb()),
    };
    let mut says = format!(
        "{} {target}, {} {}: {} {} {can}",
        kind.outgoing_label(),
        role.article(),
        role.name(),
        source.article(),
        source.name(),
    );
    if rules.allows(kind, role, source) {
        says.push_str(&format!("; the {} can {} the {}", role.name(), kind.verb(), source.name()));
    }
    says
}

/// Whether an obligation of `a` is met (FRE-MODEL.MET-01): a relationship of
/// its kind targets the artifact, at its version, from a source that is not
/// deprecated and is of the type, or is the artifact, that the obligation
/// names. Implementation markers in the code count as such sources.
pub fn obligation_met(
    state: &State,
    markers: &HashMap<Key, Vec<&Citation>>,
    a: &Artifact,
    ob: &Obligation,
) -> bool {
    let Some(kind) = RelKind::parse(&ob.kind) else {
        return false;
    };
    let matches = |source: &Ident| match &ob.target {
        ObTarget::Type(prefix) => &source.key.prefix == prefix,
        ObTarget::Artifact(id) => source == id,
    };
    for inc in state.incoming(a.key()) {
        if inc.kind != kind || inc.target != a.id {
            continue;
        }
        match state.get_ident(&inc.source) {
            Some(s) if !s.is_deprecated() && matches(&inc.source) => return true,
            _ => {}
        }
    }
    if kind == RelKind::ConflictsWith {
        for r in &a.relationships {
            if r.kind == kind && matches(&r.target) {
                return true;
            }
        }
    }
    if let Some(cites) = markers.get(a.key()) {
        for c in cites {
            if let Some(m) = &c.marker {
                if m.rel == kind && c.cited == a.id && matches(&m.id) {
                    return true;
                }
            }
        }
    }
    // A row of the file of external links counts as a relationship of its
    // kind from its source would (FDS-INTEROP.EXTERNALS-01).
    for row in state.externals.iter().flat_map(|e| &e.rows) {
        if RelKind::parse(row.kind.trim()) != Some(kind) || state.external_end(&row.target).as_ref() != Some(&a.id) {
            continue;
        }
        let source = row.source.trim();
        let named = match &ob.target {
            ObTarget::Type(prefix) => source.split('-').next() == Some(prefix.as_str()),
            ObTarget::Artifact(id) => source == id.to_string(),
        };
        let alive = state.external_end(source).is_none_or(|s| state.get_ident(&s).is_some_and(|s| !s.is_deprecated()));
        if named && alive {
            return true;
        }
    }
    false
}

fn excerpt(text: &str, max: usize) -> String {
    let flat: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        flat
    } else {
        let cut: String = flat.chars().take(max).collect();
        format!("{cut}…")
    }
}

/// Whether `text` holds `term` as whole words, letter case aside.
fn holds_term(text: &str, term: &str) -> bool {
    let text = text.to_lowercase();
    let term = term.to_lowercase();
    let mut from = 0;
    while let Some(pos) = text[from..].find(&term) {
        let start = from + pos;
        let end = start + term.len();
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        let apart = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
        let term_ends_in_word = term.chars().last().is_some_and(char::is_alphanumeric);
        if apart(before) && (apart(after) || !term_ends_in_word) {
            return true;
        }
        from = start + term.len().max(1);
    }
    false
}

fn count_word(text: &str, word: &str) -> usize {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.eq_ignore_ascii_case(word))
        .count()
}

/// Each place where a text holds a word, with the words beside it.
fn around_word(text: &str, word: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let at = words.iter().enumerate().filter(|(_, w)| count_word(w, word) > 0);
    at.map(|(i, _)| words[i.saturating_sub(1)..words.len().min(i + 2)].join(" "))
        .map(|w| format!("“{}”", w.trim_matches([',', ';', ':', '.'])))
        .collect()
}

/// What keeps a statement from following an EARS pattern, by its keywords and
/// their order (FRE-CHECK.MECHANICAL-01).
pub fn misses_ears(statement: &str) -> Option<String> {
    let s = statement.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some((before, _)) = s.split_once(" shall ") else {
        return Some("no `shall` stands between a subject and what it does".to_string());
    };
    let opening = ["IF", "WHEN", "WHILE", "WHERE"].into_iter().find(|k| s.starts_with(&format!("{k} ")))?;
    let (has, lacks) = match opening {
        "IF" => (before.contains("THEN "), "no THEN follows"),
        _ => (before.contains(','), "no comma ends that clause"),
    };
    (!has).then(|| format!("the statement opens with {opening}, and {lacks} before `shall`"))
}

/// The cycles of deriveReqt and refine relationships, each once, as the keys
/// along it in their order, starting from its smallest key.
pub fn derivation_cycles(state: &State) -> Vec<Vec<Key>> {
    let mut edges: BTreeMap<&Key, Vec<&Key>> = BTreeMap::new();
    for a in state.artifacts.values() {
        for r in &a.relationships {
            if matches!(r.kind, RelKind::DeriveReqt | RelKind::Refine)
                && state.get(&r.target.key).is_some()
            {
                edges.entry(a.key()).or_default().push(&r.target.key);
            }
        }
    }
    // Tarjan's strongly connected components.
    struct Tarjan<'a> {
        edges: &'a BTreeMap<&'a Key, Vec<&'a Key>>,
        index: HashMap<&'a Key, usize>,
        low: HashMap<&'a Key, usize>,
        on_stack: BTreeSet<&'a Key>,
        stack: Vec<&'a Key>,
        next: usize,
        comps: Vec<Vec<&'a Key>>,
    }
    impl<'a> Tarjan<'a> {
        fn visit(&mut self, v: &'a Key) {
            self.index.insert(v, self.next);
            self.low.insert(v, self.next);
            self.next += 1;
            self.stack.push(v);
            self.on_stack.insert(v);
            if let Some(ws) = self.edges.get(v) {
                for &w in ws {
                    if !self.index.contains_key(w) {
                        self.visit(w);
                        let lw = self.low[w];
                        let lv = self.low.get_mut(v).expect("visited");
                        *lv = (*lv).min(lw);
                    } else if self.on_stack.contains(w) {
                        let iw = self.index[w];
                        let lv = self.low.get_mut(v).expect("visited");
                        *lv = (*lv).min(iw);
                    }
                }
            }
            if self.low[v] == self.index[v] {
                let mut comp = Vec::new();
                while let Some(w) = self.stack.pop() {
                    self.on_stack.remove(w);
                    comp.push(w);
                    if w == v {
                        break;
                    }
                }
                self.comps.push(comp);
            }
        }
    }
    let mut t = Tarjan {
        edges: &edges,
        index: HashMap::new(),
        low: HashMap::new(),
        on_stack: BTreeSet::new(),
        stack: Vec::new(),
        next: 0,
        comps: Vec::new(),
    };
    let nodes: Vec<&Key> = edges.keys().copied().collect();
    for v in nodes {
        if !t.index.contains_key(v) {
            t.visit(v);
        }
    }
    let mut cycles = Vec::new();
    for comp in t.comps {
        let members: BTreeSet<&Key> = comp.iter().copied().collect();
        let start = *members.iter().next().expect("non-empty");
        let self_loop = edges.get(start).is_some_and(|ws| ws.contains(&start));
        if members.len() < 2 && !self_loop {
            continue;
        }
        // Walk within the component, smallest successor first, back to start.
        let mut path = vec![start];
        let mut seen = BTreeSet::from([start]);
        let mut current = start;
        loop {
            let succ: Vec<&Key> = edges
                .get(current)
                .map(|ws| ws.iter().copied().filter(|w| members.contains(w)).collect())
                .unwrap_or_default();
            if succ.contains(&start) && (path.len() > 1 || self_loop) {
                break;
            }
            match succ.iter().copied().filter(|w| !seen.contains(w)).min() {
                Some(next) => {
                    seen.insert(next);
                    path.push(next);
                    current = next;
                }
                None => break,
            }
        }
        cycles.push(path.into_iter().cloned().collect());
    }
    cycles.sort();
    cycles
}

/// The checks of a state (FDS-CHECK.PIPELINE-02).
pub fn check(input: &Input) -> Report {
    let st = input.state;
    let p = &st.project;
    let mut ds: Vec<Diagnostic> = input.format.to_vec();
    let mut plan: BTreeMap<Ident, Vec<Expectation>> = BTreeMap::new();

    let mut markers: HashMap<Key, Vec<&Citation>> = HashMap::new();
    for c in input.citations {
        if c.marker.is_some() {
            markers.entry(c.cited.key.clone()).or_default().push(c);
        }
    }

    let reference_checks = |ds: &mut Vec<Diagnostic>, place: &Place, target: &Ident, what: &str| {
        match st.holder(&target.key) {
            Some(t) if *t.key() != target.key => ds.extend(Diagnostic::new(
                p,
                "history.stale-reference",
                place.clone(),
                target.to_string(),
                format!("{what} {target}, which was renamed; the current identifier is {}", t.id),
            )),
            None => ds.extend(Diagnostic::new(
                p,
                "model.dangling",
                place.clone(),
                target.to_string(),
                format!("{what} {target}: the specification holds no artifact {}", target.key),
            )),
            Some(t) if target.version > t.id.version => ds.extend(Diagnostic::new(
                p,
                "model.dangling",
                place.clone(),
                target.to_string(),
                format!("{what} {target}: the current version is {}", t.id),
            )),
            Some(t) if target.version < t.id.version => ds.extend(Diagnostic::new(
                p,
                "history.stale-reference",
                place.clone(),
                target.to_string(),
                format!("{what} {target}, an earlier version; the current one is {}", t.id),
            )),
            _ => {}
        }
    };

    // A former key stays its artifact's (FRE-MODEL.FORMERTAKEN-01).
    let mut kept: BTreeMap<&Key, &Artifact> = BTreeMap::new();
    for a in st.artifacts.values() {
        for f in &a.formerly {
            if let Some(other) = st.get(f) {
                let message = if other.key() == a.key() {
                    format!("{} keeps its own key as a former key", a.id)
                } else {
                    format!("{} takes the key {f}, which {} keeps as a former key", other.id, a.id)
                };
                ds.extend(Diagnostic::new(p, "model.former-taken", Place::artifact(other), f.to_string(), message));
            }
            match kept.get(f) {
                Some(first) if first.key() != a.key() => ds.extend(Diagnostic::new(
                    p,
                    "model.former-taken",
                    Place::artifact(a),
                    f.to_string(),
                    format!("{} and {} both keep the former key {f}", first.id, a.id),
                )),
                Some(_) => {}
                None => {
                    kept.insert(f, a);
                }
            }
        }
    }

    let mut relationship_count = 0;
    let mut obligation_count = 0;
    for a in st.artifacts.values() {
        let place = Place::artifact(a);
        let path = format::artifact_path(a.key());
        let role = st.role_of(a.key());
        relationship_count += a.relationships.len();
        obligation_count += a.obligations.len();

        if !p.declares(&a.id.key.prefix) {
            ds.extend(Diagnostic::new(
                p,
                "model.undeclared-prefix",
                place.clone(),
                a.id.key.prefix.clone(),
                format!("the project declares no type {}", a.id.key.prefix),
            ));
        }

        for r in &a.relationships {
            reference_checks(&mut ds, &place, &r.target, &format!("{} relationship to", r.kind));
            if let (Some(rs), Some(rt)) = (role, st.role_of(&r.target.key)) {
                if !p.rules.allows(r.kind, rs, rt) {
                    ds.extend(Diagnostic::new(
                        p,
                        "structure.roles",
                        place.clone(),
                        format!("{} {} {}", a.id, r.kind, r.target),
                        roles_refused(&p.rules, r.kind, rs, &r.target, rt),
                    ));
                }
            }
            if r.kind == RelKind::Copies {
                if let Some(master) = st.get(&r.target.key) {
                    if master.title != a.title || master.body != a.body {
                        let mut d = Diagnostic::new(
                            p,
                            "structure.copy-differs",
                            place.clone(),
                            master.id.to_string(),
                            format!("the copy differs from its master {}", master.id),
                        );
                        if let Some(d) = d.as_mut() {
                            d.related = crate::diff::changed_passages(
                                &format!("{}\n\n{}", master.title, master.body),
                                &format!("{}\n\n{}", a.title, a.body),
                            );
                        }
                        ds.extend(d);
                    }
                }
            }
        }

        for reference in format::find_references(&a.title, &path)
            .into_iter()
            .chain(format::find_references(&a.body, &path))
        {
            reference_checks(&mut ds, &place, &reference.ident, "a reference to");
        }

        for ob in &a.obligations {
            let kind = RelKind::parse(&ob.kind);
            if kind.is_none() {
                ds.extend(Diagnostic::new(
                    p,
                    "model.meetable",
                    place.clone(),
                    ob.words(),
                    format!("the obligation `{}`: the model has no such kind of relationship", ob.words()),
                ));
            }
            match &ob.target {
                ObTarget::Type(prefix) if !p.declares(prefix) => ds.extend(Diagnostic::new(
                    p,
                    "model.meetable",
                    place.clone(),
                    ob.words(),
                    format!("the obligation `{}`: the project declares no type {prefix}", ob.words()),
                )),
                ObTarget::Artifact(id) => match st.holder(&id.key) {
                    None if !a.is_deprecated() => plan.entry(id.clone()).or_default().push(Expectation {
                        source: a.id.to_string(),
                        kind: ob.kind.clone(),
                        note: ob.note.clone(),
                    }),
                    Some(t) if *t.key() != id.key || id.version < t.id.version => {
                        reference_checks(&mut ds, &place, id, "an obligation naming")
                    }
                    _ => {}
                },
                _ => {}
            }
            if let Some(kind) = kind.filter(|_| !a.is_deprecated() && !obligation_met(st, &markers, a, ob)) {
                let message = match &ob.target {
                    ObTarget::Type(prefix) => format!("no {prefix} {} it", kind.outgoing_label()),
                    ObTarget::Artifact(id) => format!("{id} does not {} it", kind.verb()),
                };
                ds.extend(Diagnostic::new(p, "coverage.unmet", place.clone(), ob.words(), message));
            }
        }

        let terminal_type = p.type_of(&a.id.key.prefix).is_some_and(|t| t.terminal);
        if !a.is_deprecated() && !terminal_type && a.obligations.is_empty() && a.terminal.is_none() {
            let section = st
                .section_of(a.key())
                .map(|s| format!(", in section {}", s.title))
                .unwrap_or_default();
            ds.extend(Diagnostic::new(
                p,
                "coverage.unaccounted",
                place.clone(),
                a.id.key.prefix.clone(),
                format!("declares neither a coverage obligation nor a terminal marker{section}"),
            ));
        }

        if a.relationships.is_empty()
            && st.incoming(a.key()).is_empty()
            && a.obligations.is_empty()
            && a.terminal.is_none()
        {
            ds.extend(Diagnostic::new(
                p,
                "structure.orphan",
                place.clone(),
                a.id.to_string(),
                "is the source and the target of no relationship, and declares no obligation",
            ));
        }

        let length = a.title.chars().count();
        if length > p.rules.title_limit {
            ds.extend(Diagnostic::new(
                p,
                "writing.title-length",
                place.clone(),
                a.title.clone(),
                format!("the title has {length} characters, and the limit is {}", p.rules.title_limit),
            ));
        }
        if role == Some(Role::Requirement) && !a.is_deprecated() {
            let statement = a.statement();
            let shalls = count_word(statement, "shall");
            if shalls != 1 {
                let text = crate::render::markdown_to_text(statement);
                let message = match shalls {
                    0 => format!("the statement holds no `shall`: “{}”", excerpt(&text, 80)),
                    n => format!("the statement holds `shall` {n} times: {}", around_word(&text, "shall").join(", ")),
                };
                ds.extend(Diagnostic::new(p, "writing.shall", place.clone(), excerpt(statement, 80), message));
            }
            for term in &p.rules.vague_terms {
                if holds_term(statement, term) {
                    ds.extend(Diagnostic::new(
                        p,
                        "writing.vague",
                        place.clone(),
                        term.clone(),
                        format!("the statement holds the vague term `{term}`"),
                    ));
                }
            }
            for clause in &p.rules.escape_clauses {
                if holds_term(statement, clause) {
                    ds.extend(Diagnostic::new(
                        p,
                        "writing.escape",
                        place.clone(),
                        clause.clone(),
                        format!("the statement holds the escape clause `{clause}`"),
                    ));
                }
            }
            if let Some(lack) = misses_ears(statement).filter(|_| shalls >= 1) {
                ds.extend(Diagnostic::new(p, "writing.ears", place.clone(), excerpt(statement, 60), lack));
            }
        }
    }

    for s in st.sections.values() {
        let path = format::section_path(&s.name);
        let place = Place::Section {
            name: s.name.clone(),
            file: path.clone(),
            line: None,
        };
        for reference in format::find_references(&s.body, &path) {
            reference_checks(&mut ds, &place, &reference.ident, "a reference to");
        }
    }

    // The file of external links (FDS-INTEROP.EXTERNALS-01).
    if let Some(externals) = &st.externals {
        let at = |line: u32| Place::SpecFile { file: format::EXTERNALS_FILE.to_string(), line: Some(line) };
        for (line, message) in &externals.broken {
            ds.extend(Diagnostic::new(p, "format.schema", at(*line), message.clone(), message.clone()));
        }
        for row in &externals.rows {
            let place = at(row.line);
            let shown = format!("`{}` {} `{}`", row.source.trim(), row.kind.trim(), row.target.trim());
            if RelKind::parse(row.kind.trim()).is_none() {
                ds.extend(Diagnostic::new(
                    p,
                    "format.schema",
                    place.clone(),
                    row.kind.trim().to_string(),
                    format!("the external link {shown}: the model has no such kind of relationship"),
                ));
            }
            let ends: Vec<Ident> = [&row.source, &row.target].into_iter().filter_map(|e| st.external_end(e)).collect();
            if ends.is_empty() {
                // An identifier of a type that the project does not declare
                // tells why, such as a type renamed since.
                let strangers: Vec<String> = [&row.source, &row.target]
                    .into_iter()
                    .filter_map(|e| Ident::parse(e.trim()).ok())
                    .filter(|i| !p.declares(&i.key.prefix))
                    .map(|i| i.key.prefix)
                    .collect();
                let why = match strangers.as_slice() {
                    [] => String::new(),
                    [one] => format!(": the project declares no type {one}"),
                    [one, other] if one == other => format!(": the project declares no type {one}"),
                    [one, other] => format!(": the project declares neither the type {one} nor {other}"),
                    _ => String::new(),
                };
                ds.extend(Diagnostic::new(
                    p,
                    "format.schema",
                    place.clone(),
                    format!("{} {}", row.source.trim(), row.target.trim()),
                    format!("the external link {shown} names no artifact at either end{why}"),
                ));
            }
            for id in &ends {
                reference_checks(&mut ds, &place, id, "an external link names");
            }
        }
    }

    for cycle in derivation_cycles(st) {
        if let Some(a) = st.get(&cycle[0]) {
            let mut d = Diagnostic::new(
                p,
                "structure.cycle",
                Place::artifact(a),
                cycle.iter().map(Key::to_string).collect::<Vec<_>>().join(" -> "),
                "the deriveReqt and refine relationships along these artifacts form a cycle",
            );
            if let Some(d) = d.as_mut() {
                d.related = cycle
                    .iter()
                    .filter_map(|k| st.get(k))
                    .map(|x| x.id.to_string())
                    .collect();
            }
            ds.extend(d);
        }
    }

    // Citations in the governed system's code.
    let implementation: BTreeSet<String> = p.implementation_prefixes().into_iter().collect();
    let mut marker_places: BTreeMap<String, String> = BTreeMap::new();
    for c in input.citations {
        let place = Place::File {
            file: c.file.clone(),
            line: Some(c.line),
        };
        if let Some(m) = &c.marker {
            let here = format!("{}:{}", c.file, c.line);
            if let Some(first) = marker_places.get(&m.id.to_string()) {
                ds.extend(Diagnostic::new(
                    p,
                    "code.duplicate-marker",
                    place.clone(),
                    m.id.to_string(),
                    format!("the marker {} is also written at {first}", m.id),
                ));
            } else {
                marker_places.insert(m.id.to_string(), here);
            }
        }
        if implementation.contains(&c.cited.key.prefix) || !p.declares(&c.cited.key.prefix) {
            continue;
        }
        let kind = match c.kind {
            CiteKind::Marker => "marker",
            CiteKind::TestName => "test name",
            CiteKind::Mention => "mention",
        };
        match st.holder(&c.cited.key) {
            Some(t) if *t.key() != c.cited.key => ds.extend(Diagnostic::new(
                p,
                "code.stale-citation",
                place,
                c.cited.to_string(),
                format!("the {kind} cites {}, which was renamed; the current identifier is {}", c.cited, t.id),
            )),
            None => ds.extend(Diagnostic::new(
                p,
                "code.unknown-citation",
                place,
                c.cited.to_string(),
                format!("the {kind} cites {}, which the specification does not hold", c.cited),
            )),
            Some(t) if t.is_deprecated() => ds.extend(Diagnostic::new(
                p,
                "code.deprecated-citation",
                place,
                c.cited.to_string(),
                format!("the {kind} cites {}, which is deprecated", t.id),
            )),
            Some(t) if c.cited.version < t.id.version => ds.extend(Diagnostic::new(
                p,
                "code.stale-citation",
                place,
                c.cited.to_string(),
                format!("the {kind} cites {}; the current version is {}", c.cited, t.id),
            )),
            Some(t) if c.cited.version > t.id.version => ds.extend(Diagnostic::new(
                p,
                "code.unknown-citation",
                place,
                c.cited.to_string(),
                format!("the {kind} cites {}, a version that does not exist; the current one is {}", c.cited, t.id),
            )),
            _ => {}
        }
    }

    // Open items: suspect artifacts (FRE-CHECK.OPEN-01).
    let mut by_dependent: BTreeMap<&Key, Vec<&Mark>> = BTreeMap::new();
    for m in input.marks.unwrap_or_default() {
        by_dependent.entry(&m.dependent).or_default().push(m);
    }
    for (key, marks) in by_dependent {
        if let Some(a) = st.holder(key) {
            let altered: Vec<String> = marks.iter().map(|m| m.alteration_label()).collect();
            ds.extend(Diagnostic::new(
                p,
                "open.suspect",
                Place::artifact(a),
                altered.join(", "),
                format!("suspect since {}", altered.join(", ")),
            ));
        }
    }

    ds.sort_by(|a, b| {
        (a.section(), &a.rule, a.place.anchor(), &a.words, a.place.display())
            .cmp(&(b.section(), &b.rule, b.place.anchor(), &b.words, b.place.display()))
    });
    let plan: Vec<Planned> = plan
        .into_iter()
        .map(|(id, expected_by)| Planned {
            id: id.to_string(),
            expected_by,
        })
        .collect();
    let count = |s: ReportSection| ds.iter().filter(|d| d.section() == s).count();
    let counts = Counts {
        artifacts: st.artifacts.len(),
        relationships: relationship_count,
        obligations: obligation_count,
        unmet: count(ReportSection::Unmet),
        planned: plan.len(),
        unaccounted: count(ReportSection::Unaccounted),
        orphans: count(ReportSection::Orphans),
        open: count(ReportSection::Open),
        breaches: count(ReportSection::Breaches),
        blocking: ds.iter().filter(|d| d.blocking).count(),
    };
    Report {
        state: input.label.clone(),
        counts,
        suspects: input.marks.is_some(),
        diagnostics: ds,
        plan,
    }
}

/// What a comparison of two revisions knows besides their two states.
#[derive(Clone, Debug, Default)]
pub struct ChangeFacts {
    /// Files of the specification renamed between the two revisions, as
    /// (old path, new path).
    pub renamed: Vec<(String, String)>,
    /// Record files that the change alters or removes.
    pub altered_records: Vec<String>,
    /// Record files that the change adds, with their kinds.
    pub added_records: Vec<(String, String)>,
    /// The agent that the change's commits name as co-author, if any.
    pub agent: Option<String>,
}

/// The rules that compare a change's base and head (ADR-CHECK.CI-02).
pub fn compare(base: &State, head: &State, facts: &ChangeFacts) -> Vec<Diagnostic> {
    let p = &head.project;
    let renames = crate::edits::Renames::between(base, head);
    let unrecorded = crate::edits::unrecorded(base, head);
    let mut ds = Vec::new();
    for h in head.artifacts.values() {
        match crate::edits::earlier(base, head, h) {
            Some(b) => {
                let altered = crate::edits::altered(b, h, &renames);
                if altered && h.id.version != b.id.version + 1 {
                    ds.extend(Diagnostic::new(
                        p,
                        "history.version",
                        Place::artifact(h),
                        h.id.to_string(),
                        format!(
                            "the title or the body changed since {}, so the version should be {}",
                            b.id,
                            h.key().with_version(b.id.version + 1)
                        ),
                    ));
                } else if !altered && h.id.version != b.id.version {
                    ds.extend(Diagnostic::new(
                        p,
                        "history.version",
                        Place::artifact(h),
                        h.id.to_string(),
                        format!("the version changed from {} without an alteration of the title or the body", b.id),
                    ));
                }
            }
            None if h.id.version != 1 && !unrecorded.iter().any(|(_, new)| new.id == h.id) => ds.extend(Diagnostic::new(
                p,
                "history.version",
                Place::artifact(h),
                h.id.to_string(),
                "a new artifact starts at version 01",
            )),
            None => {}
        }
    }
    let mut renamed: BTreeMap<Key, Key> = BTreeMap::new();
    for (old, new) in &facts.renamed {
        if let (format::FileKind::Artifact(old), format::FileKind::Artifact(new)) =
            (format::classify(old), format::classify(new))
        {
            renamed.insert(old, new);
        }
    }
    renamed.extend(unrecorded.into_iter().map(|(b, h)| (b.key().clone(), h.key().clone())));
    for (old, new) in renamed {
        let place = match head.get(&new) {
            Some(a) if a.formerly.contains(&old) => continue,
            Some(a) => Place::artifact(a),
            None => Place::SpecFile { file: format::artifact_path(&new), line: None },
        };
        ds.extend(Diagnostic::new(
            p,
            "model.former-key",
            place,
            old.to_string(),
            format!("the change renames {old} to {new}, which does not keep {old} as a former key"),
        ));
    }
    for path in &facts.altered_records {
        ds.extend(Diagnostic::new(
            p,
            "records.only-added",
            Place::SpecFile { file: path.clone(), line: None },
            path.clone(),
            "the change alters or removes a record",
        ));
    }
    if let Some(agent) = &facts.agent {
        for (kind, path) in &facts.added_records {
            if CONFLICT_DECISIONS.contains(&kind.as_str()) {
                ds.extend(Diagnostic::new(
                    p,
                    "conflict.human",
                    Place::SpecFile { file: path.clone(), line: None },
                    path.clone(),
                    format!("the change, co-authored by the agent {agent}, adds a {kind} of a conflict"),
                ));
            }
        }
    }
    ds
}

/// For each diagnostic of the head, whether the change from the base brings it
/// in, and how many of the base's are gone. One is brought in when the base
/// holds it fewer times than the head (FRE-CHECK.BASELINE-01).
///
/// A change gives an artifact that it alters its next version, and one that it
/// renames another key. Neither makes a new breach of one that the base holds:
/// those whose fingerprint the head lacks are looked for again, under the names
/// that the head has for their artifacts.
pub fn brought_in(base: (&State, &[Diagnostic]), head: (&State, &[Diagnostic])) -> (Vec<bool>, usize) {
    let mut held: HashMap<&str, Vec<&Diagnostic>> = HashMap::new();
    for d in base.1 {
        held.entry(&d.fingerprint).or_default().push(d);
    }
    let lacks = |d: &Diagnostic| held.get_mut(d.fingerprint.as_str()).and_then(Vec::pop).is_none();
    let mut new: Vec<bool> = head.1.iter().map(lacks).collect();

    let renames = crate::edits::Renames::between(base.0, head.0);
    // A word that names an artifact of the base, as the head names that one. An
    // earlier version, such as a stale reference has, is no name that changes.
    let called = |word: &str| {
        let now = match Ident::parse(word) {
            Ok(id) => base.0.get_ident(&id).and_then(|a| head.0.get(renames.of(a.key()))).map(|a| a.id.to_string()),
            Err(_) => Key::parse(word).ok().and_then(|key| renames.get(&key).map(Key::to_string)),
        };
        now.unwrap_or_else(|| word.to_string())
    };
    // The words in any order: a cycle starts at another of its artifacts once
    // one of them has another key.
    let named = |d: &Diagnostic, called: &dyn Fn(&str) -> String| {
        let anchor = d.place.anchor();
        let words: BTreeSet<String> = std::iter::once(anchor.as_str()).chain(d.words.split(' ')).map(called).collect();
        (d.rule.clone(), words)
    };
    let mut left: HashMap<(String, BTreeSet<String>), usize> = HashMap::new();
    for d in held.into_values().flatten() {
        *left.entry(named(d, &called)).or_default() += 1;
    }
    for (d, new) in head.1.iter().zip(&mut new).filter(|(_, new)| **new) {
        if let Some(n) = left.get_mut(&named(d, &str::to_string)).filter(|n| **n > 0) {
            *n -= 1;
            *new = false;
        }
    }
    (new, left.values().sum())
}

impl Report {
    pub fn section(&self, s: ReportSection) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter().filter(move |d| d.section() == s)
    }

    pub fn has_blocking(&self) -> bool {
        self.diagnostics.iter().any(|d| d.blocking)
    }

    /// The report as text, for a terminal.
    pub fn render_text(&self) -> String {
        let mut out = format!(
            "Checks of {}: {} artifacts, {} relationships, {} coverage obligations.\n",
            self.state, self.counts.artifacts, self.counts.relationships, self.counts.obligations
        );
        let heading = |out: &mut String, title: &str, n: usize| {
            out.push_str(&format!("\n{title} ({n}):\n"));
        };
        heading(&mut out, "Unmet coverage obligations", self.counts.unmet);
        for d in self.section(ReportSection::Unmet) {
            out.push_str(&format!("  {}  {}\n", place_id(&d.place), d.words));
        }
        heading(&mut out, "Planned artifacts", self.plan.len());
        for p in &self.plan {
            out.push_str(&format!("  {}\n", p.id));
            for e in &p.expected_by {
                match &e.note {
                    Some(n) => out.push_str(&format!("    {} by {}: {}\n", e.kind, e.source, n)),
                    None => out.push_str(&format!("    {} by {}\n", e.kind, e.source)),
                }
            }
        }
        heading(&mut out, "Unaccounted artifacts", self.counts.unaccounted);
        for d in self.section(ReportSection::Unaccounted) {
            out.push_str(&format!("  {}  {}\n", place_id(&d.place), d.message));
        }
        heading(&mut out, "Orphans", self.counts.orphans);
        for d in self.section(ReportSection::Orphans) {
            out.push_str(&format!("  {}\n", place_id(&d.place)));
        }
        heading(&mut out, "Open items", self.counts.open);
        for d in self.section(ReportSection::Open) {
            out.push_str(&format!("  {}  {}\n", place_id(&d.place), d.message));
        }
        if !self.suspects {
            out.push_str("  (Suspect artifacts are left out, since the project records no reviews: `reqman suspects` lists them.)\n");
        }
        heading(&mut out, "Breaches", self.counts.breaches);
        for d in self.section(ReportSection::Breaches) {
            out.push_str(&render_breach(d));
        }
        out
    }
}

fn place_id(place: &Place) -> String {
    match place {
        Place::Artifact { id, .. } => id.clone(),
        other => other.display(),
    }
}

/// One breach as a line of text, with its related places below it.
pub fn render_breach(d: &Diagnostic) -> String {
    let flag = if d.blocking { "blocking" } else { "warning" };
    let mut out = format!(
        "  [{flag}] {}  {}: {}\n",
        d.rule,
        d.place.display(),
        d.message
    );
    for r in &d.related {
        out.push_str(&format!("      {r}\n"));
    }
    out
}

/// Diagnostics in SARIF 2.1.0 (SDS-CHECK.DIAGNOSTIC-01). `spec_dir` is the
/// specification's directory relative to the repository's root.
pub fn to_sarif(diagnostics: &[Diagnostic], spec_dir: &str, version: &str) -> serde_json::Value {
    use serde_json::json;
    let used: BTreeSet<&str> = diagnostics.iter().map(|d| d.rule.as_str()).collect();
    let rule_entries: Vec<serde_json::Value> = used
        .iter()
        .map(|id| {
            let info = rules::info(id);
            json!({
                "id": id,
                "shortDescription": { "text": info.map(|r| r.summary).unwrap_or(id) },
                "fullDescription": { "text": info.map(|r| r.explanation).unwrap_or("") },
            })
        })
        .collect();
    let join = |file: &str| {
        if spec_dir.is_empty() || spec_dir == "." {
            file.to_string()
        } else {
            format!("{}/{file}", spec_dir.trim_end_matches('/'))
        }
    };
    let results: Vec<serde_json::Value> = diagnostics
        .iter()
        .map(|d| {
            let (uri, line, logical) = match &d.place {
                Place::Artifact { id, file, line } => (join(file), *line, Some(id.clone())),
                Place::Section { file, line, .. } => (join(file), *line, None),
                Place::SpecFile { file, line } => (join(file), *line, None),
                Place::File { file, line } => (file.clone(), *line, None),
                Place::Project => (join(format::PROJECT_FILE), None, None),
            };
            let mut location = json!({
                "physicalLocation": { "artifactLocation": { "uri": uri } }
            });
            if let Some(l) = line {
                location["physicalLocation"]["region"] = json!({ "startLine": l });
            }
            if let Some(id) = logical {
                location["logicalLocations"] = json!([{ "fullyQualifiedName": id }]);
            }
            json!({
                "ruleId": d.rule,
                "level": if d.blocking { "error" } else { "warning" },
                "message": { "text": format!("{} ({})", d.message, d.words) },
                "locations": [location],
                "partialFingerprints": { "reqman/v1": d.fingerprint },
            })
        })
        .collect();
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": {
                "name": "reqman",
                "version": version,
                "informationUri": "https://github.com/lmalheiro/reqman",
                "rules": rule_entries,
            }},
            "results": results,
        }]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ears_patterns() {
        assert_eq!(misses_ears("reqman shall keep the lines."), None);
        assert_eq!(misses_ears("WHEN a user asks,\nreqman shall\nanswer."), None);
        assert_eq!(misses_ears("IF the check fails, THEN reqman shall report it."), None);
        assert_eq!(
            misses_ears("IF the check fails reqman shall report it.").unwrap(),
            "the statement opens with IF, and no THEN follows before `shall`"
        );
        assert_eq!(
            misses_ears("WHEN a user asks reqman shall answer.").unwrap(),
            "the statement opens with WHEN, and no comma ends that clause before `shall`"
        );
    }

    #[test]
    fn a_word_shows_with_those_beside_it() {
        let of = |text| around_word(text, "shall").join(", ");
        assert_eq!(of("IF it fails, THEN reqman shall\nstop, and it shall, at once, say so."), "“reqman shall stop”, “it shall, at”");
        assert_eq!(of("Shall it? It shall."), "“Shall it?”, “It shall”");
        assert_eq!(of("It shallows."), "");
    }

    #[test]
    fn a_relationship_refused_says_what_can_stand() {
        use RelKind::*;
        use Role::*;
        let mut rules = RulesConfig::default();
        let says = |rules: &RulesConfig, kind, source, role| {
            roles_refused(rules, kind, source, &Ident::parse("ABC-X-01").unwrap(), role)
        };
        assert_eq!(
            says(&rules, Verify, Design, Decision),
            "verifies ABC-X-01, a decision: a design can refine, satisfy or trace to one, not verify it"
        );
        assert_eq!(
            says(&rules, Satisfy, Decision, Decision),
            "satisfies ABC-X-01, a decision: a decision can refine or trace to one, not satisfy it"
        );
        assert_eq!(
            says(&rules, DeriveReqt, Implementation, Requirement),
            "derives from ABC-X-01, a requirement: an implementation can refine, satisfy or trace to one, not derive from it"
        );
        // Ones that point the wrong way.
        assert_eq!(
            says(&rules, Satisfy, Requirement, Decision),
            "satisfies ABC-X-01, a decision: a requirement can derive from or trace to one, not satisfy it; \
             the decision can satisfy the requirement"
        );
        assert_eq!(
            says(&rules, Refine, Decision, Design),
            "refines ABC-X-01, a design: a decision can trace to one, not refine it; the design can refine the decision"
        );
        // As the project sets it.
        rules.roles.insert(Trace, [(Decision, vec![Requirement])].into());
        rules.roles.insert(Refine, [(Design, vec![])].into());
        assert_eq!(
            says(&rules, Refine, Decision, Design),
            "refines ABC-X-01, a design: a decision cannot refine one"
        );
    }

    #[test]
    fn terms_are_whole_words() {
        assert!(holds_term("Show it in an easy way.", "easy"));
        assert!(!holds_term("Show it uneasily.", "easy"));
        assert!(holds_term("lists, etc. and more", "etc."));
        assert!(holds_term("Keep it, where possible, short.", "where possible"));
    }

    #[test]
    fn brought_in_counts_repeats() {
        let d = |fp: &str| Diagnostic {
            rule: "r".into(),
            blocking: true,
            place: Place::Project,
            words: String::new(),
            message: String::new(),
            related: vec![],
            fingerprint: fp.into(),
        };
        let st = State::load(&BTreeMap::from([("reqman.toml".to_string(), String::new())])).unwrap().state;
        let of = |base: &[Diagnostic], head: &[Diagnostic]| brought_in((&st, base), (&st, head));
        assert_eq!(of(&[d("a")], &[d("a"), d("a"), d("b")]), (vec![false, true, true], 0));
        assert_eq!(of(&[d("a"), d("a"), d("b")], &[d("a")]), (vec![false], 2));
    }
}

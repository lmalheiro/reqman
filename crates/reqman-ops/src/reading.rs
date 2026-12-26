//! A specification as it was read once, from the working copy or from a
//! revision: its state, and what is wrong with its files. One in LaTeX knows
//! besides where its artifacts and its sections stand in the sources, so that
//! a report names the line where an author finds them, and `reqman fix`
//! rewrites the identifiers there.

// IMP-OPS.READING-01: satisfy FDS-INTEROP.READ-01 partial: the invariant that every breach names its place in the sources, for the commands
// IMP-OPS.FIXLATEX-01: satisfy FDS-IMPACT.GENERATE-01 partial: what `reqman fix` writes into the LaTeX sources, the versions of step 2 and the references of step 4

use crate::sources::{directory, joined, Config, Files};
use reqman_core::check::{Diagnostic, Place};
use reqman_core::edits::{GeneratedEdit, Successors};
use reqman_core::format::{self, End, FileKind};
use reqman_core::ident::{find_idents, Ident, Key};
use reqman_core::records::{self, Record};
use reqman_core::state::{Loaded, State};
use reqman_import::{arrange, latex, source, Imported};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

/// A specification as it was read.
pub struct Reading {
    pub state: State,
    /// What is wrong with the files themselves.
    pub problems: Vec<Diagnostic>,
    /// The sources of a specification in LaTeX.
    pub(crate) sources: Option<Sources>,
}

/// The LaTeX sources that a state was read from.
pub(crate) struct Sources {
    /// The main file, by its path from the root, as all the others are named.
    pub main: String,
    pub config: Config,
    pub files: Files,
    artifacts: BTreeMap<Key, reqman_import::Place>,
    sections: BTreeMap<String, reqman_import::Place>,
}

impl From<Loaded> for Reading {
    fn from(loaded: Loaded) -> Reading {
        Reading { state: loaded.state, problems: loaded.diagnostics, sources: None }
    }
}

/// The records among these files, each with its kind and its identifier. They
/// stand beside the project file, or beside the main file where there was none
/// when they were written.
fn records_among<'a>(
    files: impl IntoIterator<Item = &'a String>,
    config: &Config,
    main: &str,
) -> Vec<(&'a String, String, String)> {
    let dirs: BTreeSet<&str> = [directory(&config.file), directory(main)].into();
    let record = |file: &'a String| {
        dirs.iter().find_map(|dir| {
            let inner = if dir.is_empty() { file } else { file.strip_prefix(dir)?.strip_prefix('/')? };
            match format::classify(inner) {
                FileKind::Record { kind, id } => Some((file, kind, id)),
                _ => None,
            }
        })
    };
    files.into_iter().filter_map(record).collect()
}

impl Reading {
    /// Reads the specification whose main file is `main`, with the records
    /// that stand in `listed`. `read` gives a file its text, whose lines end
    /// with `\n` alone.
    pub(crate) fn of_latex<'a>(
        main: &str,
        config: Config,
        listed: impl IntoIterator<Item = &'a String>,
        read: &dyn Fn(&str) -> Result<String, String>,
        keep_labels: bool,
    ) -> Result<Reading, String> {
        let files = RefCell::new(Files::new());
        let noting = |path: &str| {
            let text = read(path)?;
            files.borrow_mut().insert(path.to_string(), text.clone());
            Ok(text)
        };
        let Imported { mut state, artifact_places, section_places, .. } = config.import(main, &noting, keep_labels)?;
        let mut problems = config.strangers(main, &state);
        for (file, kind, id) in records_among(listed, &config, main) {
            // One that is deleted and not yet committed is still listed.
            let Ok(text) = read(file) else { continue };
            match records::parse_record(&kind, &id, &text) {
                Ok(record) => state.records.push(record),
                Err(why) => {
                    let place = Place::SpecFile { file: file.clone(), line: None };
                    problems.extend(Diagnostic::new(&state.project, "format.schema", place, file, why));
                }
            }
        }
        state.records.sort_by(|a: &Record, b| (&a.kind, &a.id).cmp(&(&b.kind, &b.id)));
        let files = files.into_inner();
        let sources =
            Sources { main: main.to_string(), config, files, artifacts: artifact_places, sections: section_places };
        problems.extend(sources.stops(&state));
        Ok(Reading { state, problems, sources: Some(sources) })
    }

    /// Whether the specification itself was read from a file, whose
    /// identifiers are then no citations in code.
    pub(crate) fn holds(&self, file: &str) -> bool {
        self.sources.as_ref().is_some_and(|s| s.files.contains_key(file))
    }

    /// Names the place of each diagnostic by the files and the lines of the
    /// sources, where they are in LaTeX. The checks name each artifact by the
    /// file that it has in Markdown.
    pub(crate) fn settle(&self, diagnostics: &mut [Diagnostic]) {
        let Some(sources) = &self.sources else { return };
        for d in diagnostics {
            let (file, line, at) = match &mut d.place {
                Place::Artifact { id, file, line } => {
                    (file, line, Ident::parse(id).ok().and_then(|id| sources.artifacts.get(&id.key)))
                }
                Place::Section { name, file, line } => (file, line, sources.sections.get(name)),
                Place::SpecFile { file, .. } => {
                    if file == format::EXTERNALS_FILE {
                        *file = reqman_import::externals_file(&sources.main);
                    }
                    continue;
                }
                _ => continue,
            };
            match at {
                // It knows its line better than this does.
                _ if line.is_some() => {}
                Some(at) => {
                    file.clone_from(&at.file);
                    *line = Some(at.line);
                }
                // Such as the text before the first heading.
                None => file.clone_from(&sources.main),
            }
        }
    }
}

impl Sources {
    /// The passages at which LaTeX would stop.
    fn stops(&self, state: &State) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let mut add = |place: Place, stop: source::Stop| {
            out.extend(Diagnostic::new(&state.project, "format.latex", place, stop.words, stop.message));
        };
        for (file, text) in &self.files {
            // The import has found every one of them already.
            for found in source::find(text).unwrap_or_default() {
                for stop in found.stops(text) {
                    let place =
                        Place::Artifact { id: found.parts.id.clone(), file: file.clone(), line: Some(stop.line) };
                    add(place, stop);
                }
            }
        }
        let own = arrange::sections(&self.main, &self.files);
        for (name, at) in &self.sections {
            for (file, stop) in own.get(at).map(|own| own.stops(&at.file, &self.files)).unwrap_or_default() {
                add(Place::Section { name: name.clone(), file, line: Some(stop.line) }, stop);
            }
        }
        out
    }

    /// The files that take other texts so that every artifact has the version
    /// that a change gives it, and every reference its successor, with each of
    /// these edits. The superseded identifiers give way wherever they stand, as
    /// they do for an edit in the editor. An older one that a sentence mentions
    /// may tell of the past, so of these the references alone follow.
    pub(crate) fn fixed(&self, successors: &Successors) -> (Files, Vec<GeneratedEdit>) {
        let versions = successors.versions();
        let mut edits: Vec<GeneratedEdit> =
            versions.iter().map(|(from, to)| GeneratedEdit::Version { from: from.clone(), to: to.clone() }).collect();
        let mut out = Files::new();
        let externals = reqman_import::externals_file(&self.main);
        for (path, text) in &self.files {
            let made = RefCell::new(Vec::new());
            let edit = |file: String, from: &Ident, to: &Ident| {
                made.borrow_mut().push(GeneratedEdit::Reference { file, from: from.clone(), to: to.clone() });
            };
            let new = if *path == externals {
                // A row that leads to an artifact takes its new key alone, and
                // keeps the version that it names (FDS-INTEROP.EXTERNALS-01).
                let row = |end: End, id: &Ident| {
                    let to = match (end, successors.of(id)?) {
                        (End::Source, to) => to.clone(),
                        (End::Target, to) => to.key.with_version(id.version),
                    };
                    (to != *id).then(|| edit(path.clone(), id, &to))?;
                    Some(to)
                };
                format::follow_externals(text, &row).0
            } else {
                let headers: Vec<usize> =
                    source::find(text).unwrap_or_default().iter().map(|found| found.id().start).collect();
                let mut changes: BTreeMap<usize, (Range<usize>, Ident)> = BTreeMap::new();
                for f in find_idents(text) {
                    if let Some(to) = versions.get(&f.ident) {
                        changes.insert(f.start, (f.start..f.end, to.clone()));
                    }
                }
                for (at, id) in source::references(text) {
                    if let Some(to) = successors.of(&id) {
                        changes.entry(at.start).or_insert_with(|| (at.clone(), to.clone()));
                    }
                }
                let mut new = String::with_capacity(text.len());
                let (mut last, mut line) = (0, 1);
                for (start, (at, to)) in changes {
                    line = latex::line_at(&text[last..], start - last, line);
                    if let (false, Ok(from)) = (headers.contains(&start), Ident::parse(&text[at.clone()])) {
                        edit(format!("{path}:{line}"), &from, &to);
                    }
                    new.push_str(&text[last..start]);
                    new.push_str(&to.to_string());
                    last = at.end;
                }
                new.push_str(&text[last..]);
                new
            };
            edits.extend(made.into_inner());
            if new != *text {
                out.insert(path.clone(), new);
            }
        }
        (out, edits)
    }

    /// Reads the sources again with other texts in the place of some.
    pub(crate) fn with(&self, changed: &Files, keep_labels: bool) -> Result<Reading, String> {
        let read = |path: &str| {
            let text = changed.get(path).or_else(|| self.files.get(path));
            text.cloned().ok_or_else(|| format!("{path} is not there"))
        };
        Reading::of_latex(&self.main, self.config.clone(), [], &read, keep_labels)
    }

    /// Where a record of this kind goes, by its path from the root: beside the
    /// project file, or else beside the main file.
    pub(crate) fn record(&self, kind: &str, id: &str) -> String {
        let beside = if self.config.text.is_some() { &self.config.file } else { &self.main };
        joined(directory(beside), &format::record_path(kind, id))
    }

    /// What of the repository is the specification's: a commit that touches
    /// nothing of it leaves the specification as it was. The directories of the
    /// sources, since the files in them had other names before, or the files
    /// themselves that lie in the root; the project file; and the records.
    pub(crate) fn paths(&self) -> BTreeSet<String> {
        let source = |file: &String| match directory(file) {
            "" => file.clone(),
            dir => dir.to_string(),
        };
        self.files.keys().map(source).chain(self.records()).chain([self.config.file.clone()]).collect()
    }

    /// The directories of the records.
    pub(crate) fn records(&self) -> BTreeSet<String> {
        [&self.config.file, &self.main].map(|beside| joined(directory(beside), "records")).into()
    }

    /// The kind of the record that a file is, by its path from the root.
    pub(crate) fn kind_of_record(&self, file: &String) -> Option<String> {
        records_among([file], &self.config, &self.main).pop().map(|(_, kind, _)| kind)
    }
}

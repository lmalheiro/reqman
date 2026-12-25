//! This specification's own LaTeX sources, read and rewritten in place.

// IMP-TEST.EVERYPLACE-01: satisfy TC-EDIT.PLACE-01 partial: steps 1 and 5, on each section and on artifacts of this specification
// IMP-TEST.SOURCES-01: satisfy TC-EDIT.INPLACE-03 partial: step 1, step 2 for a body and a relationship, and the reading of step 3, on each artifact of this specification
// IMP-TEST.EVERYPASSAGE-01: satisfy TC-EDIT.NARRATIVE-01 partial: step 4 on each passage of this specification, and step 5 on each title, as texts
// IMP-TEST.RECORD-01: satisfy TC-EDIT.RENAMES-01 partial: step 9

use reqman_core::Key;
use reqman_core::model::Placement;
use reqman_core::render::markdown_to_text;
use reqman_import::arrange;
use reqman_import::convert::{CAPTION, drawable};
use reqman_import::label::Home;
use reqman_import::narrative::{Passage, retitle, rewrite};
use reqman_import::source::{self, Found, Layout, Parts, Statement};
use reqman_import::{Block, Imported, Options, import, latex};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const MAIN: &str = "requirements-manager-tool.tex";

fn docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

/// The files as the editor holds them, whatever line ends Git gave them.
fn sources() -> Vec<(String, String)> {
    let read = |p: &Path| source::unified(std::fs::read_to_string(p).unwrap());
    let mut out: Vec<(String, String)> = std::fs::read_dir(docs())
        .expect("docs/")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "tex"))
        .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), read(&p)))
        .collect();
    out.sort();
    out
}

#[test]
fn every_environment_is_read_whole_and_written_back_alike() {
    let mut artifacts = 0;
    let sources: Vec<(String, String, Vec<Found>)> = sources()
        .into_iter()
        .map(|(file, text)| {
            let found = source::find(&text).unwrap_or_else(|e| panic!("{file}: {e}"));
            (file, text, found)
        })
        .collect();
    let layout = Layout::of(sources.iter().flat_map(|(_, text, found)| found.iter().map(|f| (text.as_str(), f))));
    assert_eq!(layout, Layout::default());
    for (file, text, found) in sources {
        assert_eq!(found.len(), text.matches("\n\\begin{requirement}").count(), "{file}");
        for f in &found {
            artifacts += 1;
            let id = &f.parts.id;
            assert!(!f.scattered, "{file}: {id} holds statements before the end of its body");
            assert!(reqman_core::Ident::parse(id).is_ok(), "{file}: {id}");
            assert!(
                !f.parts.status.is_empty() && !f.parts.stereotype.is_empty() && !f.parts.body.is_empty(),
                "{file}: {id}"
            );
            assert_eq!(source::rewrite(&text, f, &f.parts, &layout), text, "{file}: {id}");
            // Written from its parts alone, it is laid out as the authors lay it out.
            assert_eq!(f.parts.latex(&layout), text[f.span.clone()], "{file}: {id}");
            assert_eq!(source::lint(&f.parts.body), vec![], "{file}: {id}");
            // One edit changes one place, and undoing it gives the bytes back.
            let alone = &text[f.span.clone()];
            let found = source::find(alone).unwrap();
            let mut parts = f.parts.clone();
            parts.body = format!("{}\n\nOne more paragraph.", parts.body);
            let last = parts.statements.iter().rposition(|s| matches!(s, Statement::Relationship { .. }));
            let trace = Statement::Relationship { kind: "trace".into(), target: "ABC-X-01".into() };
            parts.statements.insert(last.map_or(0, |i| i + 1), trace);
            let edited = source::rewrite(alone, &found[0], &parts, &layout);
            assert_eq!(edited.len(), alone.len() + "\n\nOne more paragraph.\n\\trace{ABC-X-01}".len(), "{file}: {id}");
            let again = source::find(&edited).unwrap();
            assert_eq!(again[0].parts, parts);
            assert_eq!(source::rewrite(&edited, &again[0], &f.parts, &layout), alone, "{file}: {id}");
            // A former key goes into the line right under the header, and out again.
            let mut renamed = f.parts.clone();
            renamed.formerly.push("ABC-X.FORMER".into());
            let edited = source::rewrite(alone, &found[0], &renamed, &layout);
            let line = if f.parts.formerly.is_empty() { "\n% formerly ABC-X.FORMER" } else { ", ABC-X.FORMER" };
            assert_eq!(edited.len(), alone.len() + line.len(), "{file}: {id}");
            let again = source::find(&edited).unwrap();
            assert_eq!(again[0].parts, renamed, "{file}: {id}");
            assert_eq!(source::rewrite(&edited, &again[0], &f.parts, &layout), alone, "{file}: {id}");
        }
    }
    assert!(artifacts > 500, "{artifacts}");
}

fn read(files: &BTreeMap<String, String>) -> Imported {
    let read = |path: &str| files.get(path).cloned().ok_or_else(|| format!("{path}: no such file"));
    import(MAIN, &read, &Options::default()).unwrap()
}

/// The artifacts in the order of the document.
fn order(files: &BTreeMap<String, String>) -> Vec<Key> {
    let state = read(files).state;
    state.artifacts_in_order().into_iter().map(|a| a.id.key.clone()).collect()
}

#[test]
fn every_section_takes_an_artifact_at_its_end() {
    let mut files: BTreeMap<String, String> = sources().into_iter().collect();
    let sections = read(&files).section_places;
    let own = arrange::sections(MAIN, &files);
    assert!(sections.len() > 100, "{}", sections.len());
    // The last of a file first, so that the other positions still hold.
    let mut added: Vec<(&(String, usize), Key, &String)> = sections
        .iter()
        .enumerate()
        .map(|(i, (name, heading))| {
            let end = &own.get(heading).unwrap_or_else(|| panic!("{name} has no end")).end;
            (end, Key::parse(&format!("REQ-NEW.S{i}")).unwrap(), name)
        })
        .collect();
    added.sort();
    for ((file, at), key, _) in added.iter().rev() {
        let parts = Parts {
            id: format!("{key}-01"),
            status: "draft".into(),
            stereotype: "requirement".into(),
            title: "New".into(),
            body: "Words.".into(),
            statements: Vec::new(),
            formerly: Vec::new(),
        };
        let text = files.get_mut(file).unwrap();
        *text = source::insert(text, *at, &parts, &Layout::default());
    }
    let state = read(&files).state;
    for (_, key, name) in added {
        let mut artifacts = state.children(name).iter().filter_map(|p| match p {
            Placement::Artifact(k) => Some(k),
            _ => None,
        });
        assert_eq!(artifacts.next_back(), Some(&key), "{name}");
    }
}

#[test]
fn every_passage_is_edited_in_its_own_lines_alone() {
    let files: BTreeMap<String, String> = sources().into_iter().collect();
    let before = read(&files);
    let own = arrange::sections(MAIN, &files);
    let mut passages = 0;
    for (name, heading) in &before.section_places {
        let own = &own[heading];
        let title = retitle(&files[&heading.file], &own.title, &files[&heading.file][own.title.clone()]);
        assert_eq!(title, files[&heading.file], "{name}");
        // Each piece of the text that a reader sees lies in one passage.
        for block in &before.blocks[name] {
            let Block::Prose { at, .. } = block else { continue };
            let holds = |p: &&Passage| {
                let line = |at: usize| latex::line_at(&files[&p.file], at, 1);
                p.file == at.file && (line(p.span.start)..=line(p.span.end)).contains(&at.line)
            };
            assert_eq!(own.passages.iter().filter(holds).count(), 1, "{name}: {at:?}");
        }
        for p in &own.passages {
            passages += 1;
            assert!(p.whole, "{name}: {}", &files[&p.file][p.span.clone()]);
            let text = &files[&p.file];
            let words = &text[p.span.clone()];
            assert_eq!(rewrite(text, &p.span, words), *text, "{name}");
            let edited = rewrite(text, &p.span, &format!("{words}\n\nOne more paragraph."));
            assert_eq!(edited.len(), text.len() + "\n\nOne more paragraph.".len(), "{name}");
            assert!(edited.starts_with(&text[..p.span.end]) && edited.ends_with(&text[p.span.end..]), "{name}");
        }
    }
    assert!(passages > 90, "{passages}");
}

#[test]
fn an_artifact_moves_and_leaves_the_rest_as_it_was() {
    let files: BTreeMap<String, String> = sources().into_iter().collect();
    let keys = order(&files);
    let lines = |files: &BTreeMap<String, String>| {
        let all = files.values().flat_map(|text| text.lines()).filter(|line| !line.is_empty());
        let mut lines: Vec<String> = all.map(str::to_string).collect();
        lines.sort();
        lines
    };
    let whole = lines(&files);
    let all: Vec<(&String, Vec<Found>)> = files.iter().map(|(f, text)| (f, source::find(text).unwrap())).collect();
    let place = |key: &Key| {
        let id = |f: &&Found| f.parts.id.rsplit_once('-').is_some_and(|(k, _)| k == key.to_string());
        all.iter().find_map(|(file, found)| Some((*file, found.iter().find(id)?))).unwrap()
    };
    let ids = |text: &str| source::find(text).unwrap().into_iter().map(|f| f.parts.id).collect::<Vec<_>>();
    // Each to the other end of the document, and next to where it stood.
    for (i, key) in keys.iter().enumerate().step_by(29) {
        let (file, found) = place(key);
        for j in [keys.len() - 1 - i, (i + 2) % keys.len()] {
            // Beside itself, or after the one right before it, an artifact
            // stands where it would go already, and nothing moves: that falls
            // to the middle of a document of an even or odd length.
            if j == i || j + 1 == i {
                continue;
            }
            let beside = &keys[j];
            let (to, next) = place(beside);
            let mut moved = files.clone();
            if file == to {
                let text = arrange::shift(&files[file], found, arrange::after(&files[to], next));
                moved.insert(file.clone(), text.unwrap());
            } else {
                let at = arrange::before(&files[to], next);
                let (without, with) = arrange::transfer(&files[file], found, &files[to], at);
                moved.extend([(file.clone(), without), (to.clone(), with)]);
            }
            assert_eq!(lines(&moved), whole, "{key} beside {beside}");
            // It is where it went in that file, and nowhere else.
            let others = |file: &String| ids(&files[file]).into_iter().filter(|id| *id != found.parts.id);
            let mut there: Vec<String> = others(to).collect();
            let at = there.iter().position(|id| *id == next.parts.id).unwrap() + usize::from(file == to);
            there.insert(at, found.parts.id.clone());
            assert_eq!(ids(&moved[to]), there, "{key} beside {beside}");
            assert!(file == to || ids(&moved[file]).into_iter().eq(others(file)), "{key} beside {beside}");
            // The document reads in that order as well.
            if i == 0 {
                let mut expected: Vec<&Key> = keys.iter().filter(|k| *k != key).collect();
                let at = expected.iter().position(|k| *k == beside).unwrap() + usize::from(file == to);
                expected.insert(at, key);
                assert!(order(&moved).iter().eq(expected), "{key} beside {beside}");
            }
        }
    }
}

#[test]
fn a_label_is_at_the_caption_and_the_drawing_that_its_text_shows() {
    let read = |p: &str| std::fs::read_to_string(docs().join(p)).map_err(|e| format!("{p}: {e}"));
    let options = Options { keep_labels: true, ..Default::default() };
    let imported = import("requirements-manager-tool.tex", &read, &options).unwrap();
    assert_eq!(imported.missing.len(), 0, "{:?}", imported.missing);
    let st = &imported.state;
    let artifacts = st.artifacts.values().map(|a| (Home::Artifact(a.key().clone()), &a.body));
    let sections = st.sections.values().map(|s| (Home::Section(s.name.clone()), &s.body));
    let (mut captioned, mut drawn) = (0, 0);
    for (home, md) in artifacts.chain(sections) {
        let opens = format!("]({CAPTION}): ");
        let captions: Vec<String> = md.lines().filter(|l| l.contains(&opens)).map(markdown_to_text).collect();
        let kept = md.split("```latex\n").skip(1).map(|rest| rest.split("\n```").next().unwrap());
        let drawings: Vec<&str> = kept.filter(|source| drawable(source)).collect();
        for (label, n) in imported.labels.at_captions(&home) {
            let at = imported.labels.get(label).unwrap().float.unwrap();
            assert_eq!(captions[n], format!("{}: {}", at.kind, at.caption.replace('`', "")), "{label}");
            captioned += 1;
            if let Some((n, source)) = at.drawing {
                assert_eq!(drawings[n], source, "{label}");
                drawn += 1;
            }
        }
    }
    assert!(captioned > 5 && drawn > 0, "{captioned} {drawn}");
}

#[test]
fn a_checkout_on_windows_reads_alike() {
    let plain = |p: &str| std::fs::read_to_string(docs().join(p)).map_err(|e| format!("{p}: {e}"));
    let read = |of: &dyn Fn(String) -> String| {
        let i = import(MAIN, &|p: &str| plain(p).map(of), &Options::default()).unwrap();
        // Everything but the places in the files, which count lines, is in these.
        format!("{:?} {:?} {:?} {:?}", i.state, i.blocks, i.artifact_places, i.section_places)
    };
    let unified = |t: String| t.replace("\r\n", "\n");
    assert!(read(&unified) == read(&|t| unified(t).replace('\n', "\r\n")), "another reading of the same words");
}

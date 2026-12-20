//! This specification's own LaTeX sources, read and rewritten in place.

// IMP-TEST.SOURCES-01: satisfy TC-EDIT.INPLACE-02 partial: step 1, and step 2 for a body and a relationship, on each artifact of this specification

use reqman_core::render::markdown_to_text;
use reqman_import::convert::{CAPTION, drawable};
use reqman_import::label::Home;
use reqman_import::source::{self, Found, Layout, Statement};
use reqman_import::{Options, import};
use std::path::{Path, PathBuf};

fn docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

fn sources() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = std::fs::read_dir(docs())
        .expect("docs/")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "tex"))
        .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).unwrap()))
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
        }
    }
    assert!(artifacts > 500, "{artifacts}");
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

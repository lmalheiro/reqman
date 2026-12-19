//! This specification's own LaTeX sources, read and rewritten in place.

use reqman_import::source::{self, Statement};
use std::path::{Path, PathBuf};

fn sources() -> Vec<(String, String)> {
    let docs: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let mut out: Vec<(String, String)> = std::fs::read_dir(docs)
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
    for (file, text) in sources() {
        let found = source::find(&text).unwrap_or_else(|e| panic!("{file}: {e}"));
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
            assert_eq!(source::rewrite(&text, f, &f.parts), text, "{file}: {id}");
            // Written from its parts alone, it is laid out as the authors lay it out.
            assert_eq!(f.parts.latex(), text[f.span.clone()], "{file}: {id}");
            assert_eq!(source::lint(&f.parts.body), vec![], "{file}: {id}");
            // One edit changes one place, and undoing it gives the bytes back.
            let alone = &text[f.span.clone()];
            let found = source::find(alone).unwrap();
            let mut parts = f.parts.clone();
            parts.body = format!("{}\n\nOne more paragraph.", parts.body);
            parts.statements.push(Statement::Relationship { kind: "trace".into(), target: "ABC-X-01".into() });
            let edited = source::rewrite(alone, &found[0], &parts);
            assert_eq!(edited.len(), alone.len() + "\n\nOne more paragraph.\n\\trace{ABC-X-01}".len(), "{file}: {id}");
            let again = source::find(&edited).unwrap();
            assert_eq!(again[0].parts, parts);
            assert_eq!(source::rewrite(&edited, &again[0], &f.parts), alone, "{file}: {id}");
        }
    }
    assert!(artifacts > 500, "{artifacts}");
}

//! What the editor's program says where it finds no specification.

use std::path::Path;
use std::process::Command;

/// What the program says, on its way out, when it opens `path`.
fn ends_saying(path: &Path) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_reqman-editor"))
        .arg(path)
        .args(["--no-browser", "--port", "0"])
        .output()
        .unwrap();
    assert!(!out.status.success(), "it ends");
    String::from_utf8(out.stderr).unwrap()
}

// IMP-TEST.NEWCMD-01: satisfy TC-EDIT.NEWSPEC-02 partial: step 7
#[test]
fn a_directory_without_a_specification_is_told_how_to_start_one() {
    let place = tempfile::tempdir().unwrap();
    let said = ends_saying(place.path());
    let command = format!("reqman-editor new {}", place.path().display());
    assert!(said.contains(&command), "{said}");

    // A file that is no specification is no place to start one.
    let file = place.path().join("notes.tex");
    std::fs::write(&file, "\\documentclass{article}\n\\begin{document}\nNotes.\n\\end{document}\n").unwrap();
    let said = ends_saying(&file);
    assert!(!said.contains("reqman-editor new"), "{said}");
}

//! What the editor's program says where it finds no specification, and how it
//! starts one.

mod common;

use reqman_api as api;
use reqman_editor::confine;
use reqman_editor::consent::Consent;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};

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

/// The editor's program at work, which ends with the test.
struct Editor(Child);

impl Drop for Editor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// IMP-TEST.STARTEDTRUSTED-01: satisfy TC-VIEW.CONSENT-01 partial: step 4, and of step 9 that there is no list where the system holds LaTeX
#[test]
fn whoever_starts_a_specification_answers_for_it() {
    let place = tempfile::tempdir().unwrap();
    let [data, temporary] = ["data", "temporary"].map(|name| place.path().join(name));
    std::fs::create_dir(&temporary).unwrap();
    let mut editor = Editor(
        Command::new(env!("CARGO_BIN_EXE_reqman-editor"))
            .arg("new")
            .arg(place.path().join("notes"))
            .args(["--no-browser", "--port", "0"])
            // The list of whoever runs this test stays as it is, and what
            // LaTeX works with goes with the test.
            .envs(["XDG_DATA_HOME", "LOCALAPPDATA", "HOME"].map(|name| (name, &data)))
            .envs(["TMPDIR", "TEMP", "TMP"].map(|name| (name, &temporary)))
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut lines = BufReader::new(editor.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    let address = lines.find_map(|l| Some(l.strip_prefix("The editor is at http://")?.to_string())).expect("it runs");
    let (host, key) = address.split_once("/?key=").unwrap();

    // It draws, or lacks what draws, and asks nobody.
    let source = "\\begin{picture}(9,9)\\put(1,1){x}\\end{picture}".to_string();
    let body = serde_json::to_string(&api::Draw { source, ..Default::default() }).unwrap();
    let mut stream = TcpStream::connect(host).unwrap();
    write!(
        stream,
        "POST /api/drawing HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n{}: {key}\r\nContent-Length: {}\r\n\r\n{body}",
        api::HEADER,
        body.len()
    )
    .unwrap();
    let drawing: api::Drawing = common::read(&common::answer(stream).1);
    match drawing {
        api::Drawing::Picture(_) => {}
        api::Drawing::Unable(why) if why.ends_with("is not on this machine.") => eprintln!("Not checked: {why}"),
        other => panic!("{other:?}"),
    }

    let kept = if cfg!(target_os = "macos") { "Library/Application Support/reqman" } else { "reqman" };
    let list = data.join(kept).join("trusted.toml");
    let given = Consent::at(list.clone(), &place.path().join("notes/docs/notes.tex")).given();
    assert_eq!((given, list.exists()), if confine::holds().is_ok() { (false, false) } else { (true, true) });
}

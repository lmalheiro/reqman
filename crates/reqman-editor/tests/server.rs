//! The local server, as a browser talks to it.

mod common;

use common::{Fixture, MAIN, NEEDS};
use reqman_api as api;
use reqman_editor::server::Server;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::thread::JoinHandle;

/// A server over a specification of its own, which ends with the test.
struct Running {
    server: Arc<Server>,
    thread: Option<JoinHandle<()>>,
    host: String,
    key: String,
}

impl Running {
    fn new(f: &Fixture) -> Running {
        let server = Server::new(f.open(), 0).unwrap();
        let address = server.address();
        let (host, key) = address.strip_prefix("http://").unwrap().split_once("/?key=").unwrap();
        let running = server.clone();
        Running {
            thread: Some(std::thread::spawn(move || running.run())),
            host: host.to_string(),
            key: key.to_string(),
            server,
        }
    }

    /// The status and the rest of an answer.
    fn ask(&self, what: &str, key: Option<&str>, body: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(&self.host).unwrap();
        let key = key.map(|k| format!("{}: {k}\r\n", api::HEADER)).unwrap_or_default();
        write!(
            stream,
            "{what} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n{key}Content-Length: {}\r\n\r\n{body}",
            self.host,
            body.len()
        )
        .unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).unwrap();
        let answer = String::from_utf8_lossy(&answer).into_owned();
        let status = answer.split(' ').nth(1).and_then(|s| s.parse().ok()).unwrap();
        (status, answer)
    }

    fn get(&self, path: &str) -> (u16, String) {
        self.ask(&format!("GET {path}"), Some(&self.key), "")
    }

    fn post<T: serde::Serialize>(&self, path: &str, value: &T) -> (u16, String) {
        self.ask(&format!("POST {path}"), Some(&self.key), &serde_json::to_string(value).unwrap())
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.server.stop();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn read<T: serde::de::DeserializeOwned>(answer: &str) -> T {
    serde_json::from_str(answer.split_once("\r\n\r\n").unwrap().1).unwrap()
}

#[test]
fn the_page_loads_nothing_from_elsewhere() {
    let f = Fixture::new();
    let s = Running::new(&f);
    assert!(s.host.starts_with("127.0.0.1:"), "{}", s.host);
    for (path, kind) in [
        ("/", "text/html"),
        ("/style.css", "text/css"),
        ("/start.js", "text/javascript"),
        ("/reqman_ui_bg.wasm", "application/wasm"),
    ] {
        let (status, answer) = s.ask(&format!("GET {path}"), None, "");
        assert_eq!(status, 200, "{path}");
        assert!(answer.contains(&format!("Content-Type: {kind}")), "{path}");
        assert!(answer.contains("Content-Security-Policy: default-src 'none'"), "{path}");
    }
    for path in ["/../Cargo.toml", "/src/lib.rs", "/nothing"] {
        assert_eq!(s.ask(&format!("GET {path}"), None, "").0, 404, "{path}");
    }
    assert_eq!(s.ask("POST /", None, "").0, 405);
}

#[test]
fn only_who_holds_the_key_is_answered() {
    let f = Fixture::new();
    let s = Running::new(&f);
    for key in [None, Some(""), Some("0123456789abcdef0123456789abcdef")] {
        for what in ["GET /api/spec", "GET /api/artifact/NEED-STORE.KEEP", "POST /api/undo"] {
            let (status, answer) = s.ask(what, key, "");
            assert_eq!(status, 403, "{what}");
            assert!(!answer.contains("NEED"), "{answer}");
        }
    }
    let (status, answer) = s.get("/api/spec");
    assert_eq!(status, 200);
    assert_eq!(read::<api::Spec>(&answer).artifacts.len(), 4);
    // Another start, another key.
    assert_ne!(Running::new(&f).key, s.key);
}

#[test]
fn an_edit_goes_through_and_a_late_one_is_refused() {
    let f = Fixture::new();
    let s = Running::new(&f);
    let document: api::Document = read(&s.get("/api/artifact/NEED-FIND.WORD").1);
    let mut draft = document.draft.clone();
    draft.body = "The tool shall find every thing.".into();
    let (status, answer) = s.post("/api/check", &draft);
    assert_eq!((status, read::<api::Checked>(&answer).id.as_str()), (200, "NEED-FIND.WORD-02"));
    assert_eq!(f.read("doc/needs.tex"), NEEDS);

    let save = api::Save { draft, stamp: document.stamp };
    let (status, answer) = s.post("/api/save", &save);
    assert_eq!((status, read::<api::Saved>(&answer).key.as_deref()), (200, Some("NEED-FIND.WORD")));
    let saved = f.read("doc/needs.tex");
    assert!(saved.contains("The tool shall find every thing."));
    // The same edit again starts from what the file no longer says.
    let (status, answer) = s.post("/api/save", &save);
    assert_eq!(status, 409);
    assert!(read::<api::Refusal>(&answer).current.is_some());
    assert_eq!(f.read("doc/needs.tex"), saved);

    assert_eq!(s.ask("POST /api/undo", Some(&s.key), "").0, 200);
    assert_eq!(f.read("doc/needs.tex"), NEEDS);
}

#[test]
fn what_is_no_request_changes_nothing() {
    let f = Fixture::new();
    let s = Running::new(&f);
    assert_eq!(s.ask("POST /api/save", Some(&s.key), "{\"draft\": 3}").0, 400);
    assert_eq!(s.ask("POST /api/save", Some(&s.key), "").0, 400);
    assert_eq!(s.ask("GET /api/save", Some(&s.key), "").0, 404);
    assert_eq!(s.get("/api/artifact/NEED-STORE.NOTHING").0, 409);
    assert_eq!(s.get("/api/artifact/..%2F..%2Fsecret").0, 409);
    assert_eq!(s.get("/api/section/nothing").0, 409);
    assert_eq!(f.read("doc/needs.tex"), NEEDS);
}

#[test]
fn a_drawing_that_cannot_be_had_says_why() {
    let f = Fixture::new();
    let without = MAIN.replace("\\usepackage{reqman}", "\\usepackage{reqman}\\usepackage{nothing-of-this-name}");
    f.write("doc/main.tex", &without);
    let s = Running::new(&f);
    let source = "\\begin{picture}(9,9)\\end{picture}".to_string();
    let (status, answer) = s.post("/api/drawing", &api::Draw { source, key: Some("NEED-STORE.KEEP".into()) });
    assert_eq!(status, 200);
    let api::Drawing::Unable(reason) = read(&answer) else { panic!("{answer}") };
    let known = ["LaTeX stops in the document's preamble, before the drawing: ", "Drawings need LaTeX: "];
    assert!(known.iter().any(|k| reason.starts_with(k)), "{reason}");
    assert_eq!(s.ask("POST /api/drawing", Some(&s.key), "{}").0, 400);
    assert_eq!(s.ask("POST /api/drawing", None, "{}").0, 403);
}

//! The local server, as a browser talks to it.

mod common;

use common::{Fixture, MAIN, NEEDS, Running, answer, at_work_in, bytes, copy, read};
use reqman_api as api;
use reqman_editor::consent::Consent;
use reqman_editor::drawing::Drawings;
use reqman_editor::server::Server;
use reqman_editor::session::Session;
use reqman_ops::skills::carried;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;

/// The editor of one user, over a specification of its own.
struct Own {
    running: Running,
    host: String,
    key: String,
}

impl Own {
    /// What its user lets LaTeX draw is in a list of the fixture's.
    fn new(f: &Fixture) -> Own {
        Own::with(f.open(), &f.path().join(".git/data/trusted.toml"), Drawings::new)
    }

    fn with(session: Session, list: &Path, drawings: fn() -> Drawings) -> Own {
        let consent = Consent::at(list.to_path_buf(), &session.main_path());
        let server = Server::with(session, 0, consent, drawings).unwrap();
        let address = server.address();
        let (host, key) = address.strip_prefix("http://").unwrap().split_once("/?key=").unwrap();
        Own { host: host.to_string(), key: key.to_string(), running: Running::start(server) }
    }

    fn ask(&self, what: &str, key: Option<&str>, body: &str) -> (u16, String) {
        let key = key.map(|k| (api::HEADER, k));
        let headers: Vec<_> = [("Host", self.host.as_str())].into_iter().chain(key).collect();
        self.running.ask(what, &headers, body)
    }

    fn get(&self, path: &str) -> (u16, String) {
        self.ask(&format!("GET {path}"), Some(&self.key), "")
    }

    fn post<T: serde::Serialize>(&self, path: &str, value: &T) -> (u16, String) {
        self.ask(&format!("POST {path}"), Some(&self.key), &serde_json::to_string(value).unwrap())
    }
}

#[test]
fn the_page_loads_nothing_from_elsewhere() {
    let f = Fixture::new();
    let s = Own::new(&f);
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
        assert!(answer.contains("frame-ancestors 'none'"), "{path}");
    }
    for path in ["/../Cargo.toml", "/src/lib.rs", "/nothing"] {
        assert_eq!(s.ask(&format!("GET {path}"), None, "").0, 404, "{path}");
    }
    assert_eq!(s.ask("POST /", None, "").0, 405);
}

#[test]
fn only_who_holds_the_key_is_answered() {
    let f = Fixture::new();
    let s = Own::new(&f);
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
    assert_ne!(Own::new(&f).key, s.key);
}

#[test]
fn an_edit_goes_through_and_a_late_one_is_refused() {
    let f = Fixture::new();
    let s = Own::new(&f);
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
    let s = Own::new(&f);
    assert_eq!(s.ask("POST /api/save", Some(&s.key), "{\"draft\": 3}").0, 400);
    assert_eq!(s.ask("POST /api/save", Some(&s.key), "").0, 400);
    assert_eq!(s.ask("GET /api/save", Some(&s.key), "").0, 404);
    assert_eq!(s.get("/api/artifact/NEED-STORE.NOTHING").0, 409);
    assert_eq!(s.get("/api/artifact/..%2F..%2Fsecret").0, 409);
    assert_eq!(s.get("/api/section/nothing").0, 409);
    assert_eq!(f.read("doc/needs.tex"), NEEDS);
}

// IMP-TEST.SKILLSASKED-01: satisfy TC-AGENT.SKILLINSTALL-01 partial: step 9 as the page asks the server; shared.rs has the shared editor, and the page itself has no automatic test yet
#[test]
fn skills_come_into_the_repository_at_the_word_of_its_user() {
    let f = Fixture::new();
    f.write("CLAUDE.md", "Be brief.\n");
    let s = Own::new(&f);
    let releases = || read::<api::Spec>(&s.get("/api/spec").1).skills;
    let places: Vec<api::SkillPlace> = read(&s.get("/api/skills").1);
    let [claude, shared] = places.as_slice() else { panic!("{places:?}") };
    assert_eq!((claude.dir.as_str(), shared.dir.as_str()), (".claude/skills", ".agents/skills"));
    let used = |p: &api::SkillPlace| p.agents.iter().map(|a| a.used).collect::<Vec<_>>();
    assert_eq!((used(claude), used(shared)), (vec![true], vec![false; 8]));
    assert!([claude, shared].iter().all(|p| p.state == api::SkillState::None));
    assert_eq!(releases(), Some(vec![]));

    // The files are those that the command writes, and nothing else changes.
    let put = |dir: &str, update: bool| {
        let (status, answer) = s.post("/api/skills", &api::PutSkills { dir: dir.into(), update });
        assert_eq!(status, 200, "{answer}");
        read::<api::SkillsPut>(&answer)
    };
    let done = put(".claude/skills", false);
    let release = carried().pop().unwrap();
    let texts =
        release.skills.iter().flat_map(|(name, texts)| texts.iter().map(move |(file, text)| (name, file, text)));
    let mut written = Vec::new();
    for (name, file, text) in texts {
        let path = format!(".claude/skills/{name}/{file}");
        assert_eq!(f.read(&path), *text);
        written.push(path);
    }
    let mut wrote = done.wrote.clone();
    wrote.sort();
    written.sort();
    assert_eq!(wrote, written);
    assert!(done.left.is_empty() && done.kept.is_empty() && done.stopped.is_none() && !done.ignored, "{done:?}");
    assert_eq!((&done.now[0].state, &done.now[1].state), (&api::SkillState::Current, &api::SkillState::None));
    assert!(!f.path().join(".agents").exists());
    assert_eq!(put(".claude/skills", false), api::SkillsPut { now: done.now, ..Default::default() });

    // A skill that the project took out stays away, until its user asks.
    let first = release.skills.keys().next().unwrap();
    std::fs::remove_dir_all(f.path().join(".claude/skills").join(first)).unwrap();
    let state = |done: &api::SkillsPut| done.now[0].state.clone();
    let updated = put(".claude/skills", true);
    assert_eq!((updated.wrote.len(), state(&updated)), (0, api::SkillState::Lacks(vec![first.clone()])));
    assert_eq!(state(&put(".claude/skills", false)), api::SkillState::Current);

    // The page learns of a skill from another release as of any change.
    let skill = format!(".claude/skills/{first}/SKILL.md");
    let note = |release: &str| format!("reqman-release: \"{release}\"");
    let ours = f.read(&skill);
    f.write(&skill, &ours.replace(&note(&release.version), &note("99.0.0")));
    let now = |s: &Own| read::<api::Now>(&s.get("/api/revision").1).revision;
    assert_eq!((now(&s), releases()), (2, Some(vec!["99.0.0".to_string()])));
    let left = put(".claude/skills", true);
    assert_eq!((left.wrote.len(), state(&left)), (0, api::SkillState::Ahead("99.0.0".into())));
    assert!(left.left[0].1.starts_with("comes from reqman 99.0.0"), "{:?}", left.left);
    f.write(&skill, &ours);
    assert_eq!((now(&s), releases()), (3, Some(vec![])));

    // Where they may not go, and where there is no repository for them.
    for (dir, why) in [
        ("../skills", "leads out of the project's directory"),
        ("/", "is not in the repository"),
        ("", "in a directory of their own"),
    ] {
        let (status, answer) = s.post("/api/skills", &api::PutSkills { dir: dir.into(), update: false });
        assert!(status == 409 && read::<api::Refusal>(&answer).message.contains(why), "{answer}");
    }
    let outside = Fixture::bare();
    let s = Own::with(outside.open(), &outside.path().join("trusted.toml"), Drawings::new);
    assert_eq!(read::<api::Spec>(&s.get("/api/spec").1).skills, None);
    for (status, answer) in [s.get("/api/skills"), s.post("/api/skills", &api::PutSkills::default())] {
        assert!(status == 409 && read::<api::Refusal>(&answer).message.contains("this one lies in none"), "{answer}");
    }
}

#[test]
fn a_drawing_that_cannot_be_had_says_why() {
    let f = Fixture::new();
    let without = MAIN.replace("\\usepackage{reqman}", "\\usepackage{reqman}\\usepackage{nothing-of-this-name}");
    f.write("doc/main.tex", &without);
    let s = Own::new(&f);
    assert_eq!(s.post("/api/allow", &()).0, 200);
    let source = "\\begin{picture}(9,9)\\end{picture}".to_string();
    let (status, answer) =
        s.post("/api/drawing", &api::Draw { source, key: Some("NEED-STORE.KEEP".into()), help: false });
    assert_eq!(status, 200);
    let api::Drawing::Unable(reason) = read(&answer) else { panic!("{answer}") };
    let known = ["LaTeX stops in the document's preamble, before the drawing: ", "Drawings need LaTeX: "];
    assert!(known.iter().any(|k| reason.starts_with(k)), "{reason}");
    assert_eq!(s.ask("POST /api/drawing", Some(&s.key), "{}").0, 400);
    assert_eq!(s.ask("POST /api/drawing", None, "{}").0, 403);
}

// IMP-TEST.ALLOW-01: satisfy TC-VIEW.CONSENT-01 partial: steps 1 to 3, 5 and 6 as the page asks the server; the page itself has no automatic test yet
#[test]
fn latex_draws_what_nothing_holds_it_to_once_its_user_agrees() {
    let f = Fixture::new();
    // Its own package, of which no other has to be on this machine.
    f.write("doc/reqman.sty", "\\ProvidesPackage{reqman}\n");
    let list = f.path().join(".git/data/trusted.toml");
    let open = |list: &Path| Own::with(f.open(), list, Drawings::unheld);
    let draw = |s: &Own, word: &str| -> api::Drawing {
        let source = format!("\\begin{{picture}}(90,20)\\put(0,5){{\\mbox{{{word}}}}}\\end{{picture}}");
        read(&s.post("/api/drawing", &api::Draw { source, ..Default::default() }).1)
    };
    let asks = |drawing: api::Drawing| assert!(matches!(drawing, api::Drawing::Asks(_)), "{drawing:?}");
    let allow = |s: &Own| {
        let (status, answer) = s.post("/api/allow", &());
        assert_eq!(status, 200, "{answer}");
        read::<api::Allowed>(&answer).lost
    };
    let s = open(&list);
    if let api::Drawing::Unable(why) = draw(&s, "Alpha") {
        assert!(why.ends_with("is not on this machine."), "{why}");
        return eprintln!("Not checked: {why}");
    }
    asks(draw(&s, "Alpha"));
    // All the rest goes on without an answer.
    let d: api::Document = read(&s.get("/api/artifact/NEED-FIND.WORD").1);
    let draft = api::Draft { body: "The tool shall find every thing.".into(), ..d.draft };
    assert_eq!(s.post("/api/check", &draft).0, 200);
    assert_eq!(s.post("/api/save", &api::Save { draft, stamp: d.stamp }).0, 200);
    // The answer is the user's, whom the key tells from a page elsewhere.
    assert_eq!(s.ask("POST /api/allow", None, "null").0, 403);
    asks(draw(&s, "Alpha"));
    assert!(!list.exists());

    let drawn = |s: &Own, word: &str| match draw(s, word) {
        api::Drawing::Picture(_) => {}
        api::Drawing::Unable(why) if why.ends_with("is not on this machine.") => eprintln!("Not checked: {why}"),
        other => panic!("{other:?}"),
    };
    assert_eq!(allow(&s), None);
    drawn(&s, "Alpha");
    // It counts for the next start, and not for a copy elsewhere.
    let next = open(&list);
    drawn(&next, "Alpha");
    let elsewhere = tempfile::tempdir().unwrap();
    copy(f.path(), elsewhere.path());
    let copied = Session::open(elsewhere.path(), None).unwrap();
    asks(draw(&Own::with(copied, &list, Drawings::unheld), "Alpha"));

    // The user takes it back while the editor runs.
    std::fs::write(&list, "").unwrap();
    asks(draw(&next, "Beta"));
    // A list that cannot take it is said so, and it counts until the end.
    std::fs::write(&list, "specifications = [").unwrap();
    let why = allow(&next).unwrap();
    assert!(why.contains("trusted.toml"), "{why}");
    drawn(&next, "Beta");
    asks(draw(&open(&list), "Beta"));
}

#[test]
fn the_pdf_is_sent_as_latex_left_it() {
    let f = Fixture::new();
    let s = Own::new(&f);
    let refused = || {
        let (status, answer) = s.get("/api/pdf");
        assert_eq!(status, 409, "{answer}");
        read::<api::Refusal>(&answer).message
    };
    assert_eq!(refused(), "There is no PDF of this specification. Build it first.");
    f.write("doc/main.pdf", "%PDF-1.7\n1 0 obj");
    assert_eq!(refused(), "LaTeX has not finished main.pdf. Try again when it has.");

    let mut pdf = b"%PDF-1.7\n%".to_vec();
    pdf.extend((0..=255u8).cycle().take(300_000));
    pdf.extend(b"\nstartxref\n9\n%%EOF\n");
    std::fs::write(f.path().join("doc/main.pdf"), &pdf).unwrap();
    let headers = [("Host", s.host.as_str()), (api::HEADER, s.key.as_str())];
    let sent = bytes(s.running.send("GET /api/pdf", &headers, ""));
    let body = sent.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
    let head = String::from_utf8_lossy(&sent[..body]);
    assert!(head.starts_with("HTTP/1.1 200 ") && head.contains("Content-Type: application/pdf\r\n"), "{head}");
    assert!(sent[body..] == pdf, "{} bytes of {}", sent.len() - body, pdf.len());

    // An address alone does not lead to it, and the request names no file.
    assert_eq!(s.ask("GET /api/pdf", None, "").0, 403);
    for path in ["/doc/main.pdf", "/main.pdf", "/api/main.pdf"] {
        assert_eq!(s.get(path).0, 404, "{path}");
    }
}

// IMP-TEST.BUILDASKED-01: satisfy TC-VIEW.BUILDPDF-01 partial: step 10, and of step 8 the end of the service; shared.rs has the shared editor
#[test]
fn the_pdf_is_built_where_nothing_holds_latex_once_its_user_agrees() {
    let f = Fixture::light();
    let s = Own::with(f.open(), &f.path().join(".git/data/trusted.toml"), Drawings::unheld);
    let request = || {
        let (status, answer) = s.post("/api/build", &());
        assert_eq!(status, 200, "{answer}");
        read::<api::Requested>(&answer)
    };
    let now = || read::<api::Now>(&s.get("/api/revision").1);
    let ends = || loop {
        match now().build.unwrap() {
            build if build.runs() => std::thread::sleep(Duration::from_millis(5)),
            build => break build.stage,
        }
    };
    let asked = request();
    if let api::Requested::Build(_) = asked {
        let api::Stage::Failed(p) = ends() else { panic!("it asks nobody") };
        assert!(p.message.ends_with("which is not on this machine."), "{p:?}");
        return eprintln!("Not checked: {}", p.message);
    }
    assert_eq!((now().build, now().pdf), (None, None));
    let revision = now().revision;
    assert_eq!(s.post("/api/allow", &()).0, 200);
    let api::Requested::Build(build) = request() else { panic!("it asks again") };
    assert_eq!((build.number, build.runs()), (1, true));
    match ends() {
        api::Stage::Failed(p) if p.message.ends_with("which is not on this machine.") => {
            return eprintln!("Not checked: {}", p.message);
        }
        stage => assert_eq!(stage, api::Stage::Done(vec![])),
    }
    // It is there to download, and no page has to read the rest again for it.
    let pdf = now().pdf.unwrap();
    assert_eq!((pdf.name.as_str(), pdf.state, now().revision), ("main.pdf", api::PdfState::Current, revision));
    assert_eq!(s.get("/api/pdf").0, 200);
    // Nothing is under way to stop, and the last build stays the last.
    let stopped: Option<api::Build> = read(&s.post("/api/build/stop", &()).1);
    assert_eq!(stopped.map(|b| (b.number, b.stage)), Some((1, api::Stage::Done(vec![]))));

    // The next one never ends by itself, but with the service.
    let before = std::fs::read(f.path().join("doc/main.pdf")).unwrap();
    f.write("doc/main.tex", &MAIN.replace("\\end{document}", "\\def\\more{A page.\\newpage\\more}\\more"));
    let api::Requested::Build(build) = request() else { panic!("it asks again") };
    assert_eq!(build.number, 2);
    while !matches!(now().build.unwrap().stage, api::Stage::Pass { page: 10.., .. }) {
        std::thread::sleep(Duration::from_millis(5));
    }
    let api::Requested::Build(same) = request() else { panic!("it asks again") };
    assert_eq!(same.number, 2);
    let doc = f.path().join("doc");
    assert_eq!(at_work_in(&doc), cfg!(target_os = "linux"));
    drop(s);
    assert!(!at_work_in(&doc));
    assert_eq!(std::fs::read(doc.join("main.pdf")).unwrap(), before);
}

#[test]
fn it_answers_this_machine_by_its_own_names_alone() {
    let f = Fixture::new();
    let s = Own::new(&f);
    let ask = |host: &str| s.running.ask("GET /api/spec", &[("Host", host), (api::HEADER, &s.key)], "");
    let port = s.host.rsplit_once(':').unwrap().1;
    for host in [&s.host, &format!("localhost:{port}"), &format!("[::1]:{port}"), "127.0.0.1"] {
        assert_eq!(ask(host).0, 200, "{host}");
    }
    // As through a tunnel, or where a page has the name of its host changed.
    for host in ["reqman.example.org", "127.0.0.1.example.org", ""] {
        let (status, answer) = ask(host);
        assert!(status == 403 && answer.contains("This editor is not shared."), "{host}: {answer}");
    }
    assert_eq!(s.running.ask("GET /", &[("Host", "reqman.example.org")], "").0, 403);
}

#[test]
fn nobody_holds_it_up_or_brings_it_down() {
    let f = Fixture::new();
    let s = Own::new(&f);
    // Requests that never end, with the key and without it.
    let halves: Vec<TcpStream> = (0..60)
        .map(|i| {
            let mut stream = s.running.connect();
            let key = if i % 3 == 0 { format!("{}: {}\r\n", api::HEADER, s.key) } else { String::new() };
            let half = format!("POST /api/check HTTP/1.1\r\nHost: {}\r\n{key}Content-Length: 5000\r\n\r\n{{", s.host);
            stream.write_all(if i % 2 == 0 { half.as_bytes() } else { b"GET / HT" }).unwrap();
            stream
        })
        .collect();
    let begun = std::time::Instant::now();
    assert_eq!(s.get("/api/revision").0, 200);
    assert!(begun.elapsed() < std::time::Duration::from_secs(3), "{:?}", begun.elapsed());
    drop(halves);
    // One that claims to be larger than any memory.
    for key in [String::new(), format!("{}: {}\r\n", api::HEADER, s.key)] {
        let mut stream = s.running.connect();
        let head =
            format!("POST /api/save HTTP/1.1\r\nHost: {}\r\n{key}Content-Length: 1000000000000\r\n\r\n{{}}", s.host);
        stream.write_all(head.as_bytes()).unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        let (status, _) = answer(stream);
        assert!([0, 400, 403, 413].contains(&status), "{status}");
    }
    // One that is larger than any draft. It may hang up before all is there.
    let large = "x".repeat(9 * 1024 * 1024);
    let mut stream = s.running.connect();
    let head = format!("POST /api/save HTTP/1.1\r\nHost: {}\r\n{}: {}\r\n", s.host, api::HEADER, s.key);
    let _ = write!(stream, "{head}Content-Length: {}\r\n\r\n{large}", large.len());
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer);
    assert!(answer.is_empty() || answer.starts_with(b"HTTP/1.1 413 "), "{}", String::from_utf8_lossy(&answer));
    assert_eq!(s.get("/api/revision").0, 200);
    assert_eq!(f.read("doc/needs.tex"), NEEDS);
}

// IMP-TEST.SAMEPORT-01: satisfy TC-EDIT.SWITCH-02 partial: of step 3, that a specification opened again has its earlier address, under which the web view keeps its unsaved edits
#[test]
fn a_server_that_ended_leaves_its_port() {
    let f = Fixture::new();
    let s = Own::new(&f);
    let (server, host) = (s.running.server.clone(), s.host.clone());
    assert_eq!(s.get("/api/revision").0, 200);
    drop(s);
    // Something holds the first server still, as a drawing at work does. The
    // next one of the same specification takes its port all the same.
    let port = host.rsplit_once(':').unwrap().1.parse().unwrap();
    let next = Server::new(f.open(), port).unwrap();
    assert_eq!(next.local(), format!("http://{host}"));
    assert_eq!(Running::start(next).ask("GET /", &[("Host", &host)], "").0, 200);
    assert!(server.run().is_err());
}

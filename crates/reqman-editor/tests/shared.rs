//! An editor that several people share, as their browsers talk to it through
//! a proxy.

// IMP-TEST.SHARE-01: satisfy TC-TENANT.ENTRY-01 partial: steps 1 to 9 on a small specification, with the tests in access.rs and drawing.rs; the pages themselves have no automatic test yet
// IMP-TEST.KEEPSHARED-01: satisfy TC-EDIT.KEEP-01 partial: step 6
// IMP-TEST.ALLOWSHARED-01: satisfy TC-VIEW.CONSENT-01 partial: step 7
// IMP-TEST.SKILLSSHARED-01: satisfy TC-AGENT.SKILLINSTALL-01 partial: of step 9, the refusal in a shared editor

mod common;

use common::{Fixture, NEEDS, Running, answer, read};
use reqman_api as api;
use reqman_editor::access::{Access, Address, Role, Users};
use reqman_editor::confine;
use reqman_editor::server::Server;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const HOST: &str = "reqman.example.org";
const ORIGIN: &str = "https://reqman.example.org";

/// A drawing that the specification holds.
const HELD: &str = "\\begin{picture}(9,9)\\put(1,1){x}\\end{picture}";

struct Shared {
    f: Fixture,
    users: Users,
    running: Running,
    diary: Arc<Mutex<Vec<String>>>,
}

/// Somebody's browser, with the cookie that it holds.
struct Browser<'a> {
    s: &'a Shared,
    cookie: String,
}

impl Shared {
    fn new() -> Shared {
        let f = Fixture::new();
        f.write("doc/needs.tex", &NEEDS.replace("Nothing here yet.", &format!("Nothing here yet.\n\n{HELD}")));
        f.git(&["commit", "-q", "-a", "-m", "Draw"]);
        let users = || Users::at(f.path().join(".git/data/users.toml"), f.path().join("doc/main.tex"));
        let access = || Access::new(Address::parse(ORIGIN).unwrap(), users(), Duration::from_secs(60));
        // Nobody can use it yet.
        let refused = Server::shared(f.open(), 0, access(), |_| {}).err().unwrap();
        assert!(refused.starts_with("nobody may sign in yet"), "{refused}");
        users().add("first", Role::Reader).unwrap();
        let diary = Arc::new(Mutex::new(Vec::new()));
        let lines = diary.clone();
        let note = move |line: &str| lines.lock().unwrap().push(line.to_string());
        let server = Server::shared(f.open(), 0, access(), note).unwrap();
        // The proxy knows one port, so no other will do.
        let taken = server.local().rsplit_once(':').unwrap().1.parse().unwrap();
        let refused = Server::shared(f.open(), taken, access(), |_| {}).err().unwrap();
        assert!(refused.starts_with(&format!("cannot listen on port {taken}")), "{refused}");
        Shared { users: users(), running: Running::start(server), diary, f }
    }

    fn ask(&self, what: &str, headers: &[(&str, &str)], body: &str) -> (u16, String) {
        let headers: Vec<_> = [("Host", HOST)].iter().chain(headers).copied().collect();
        self.running.ask(what, &headers, body)
    }

    fn sign_in(&self, name: &str, password: &str) -> (u16, String) {
        let form = format!("name={name}&password={password}");
        self.ask("POST /", &[("Origin", ORIGIN), ("Content-Type", "application/x-www-form-urlencoded")], &form)
    }

    /// Adds somebody, who then signs in.
    fn with(&self, name: &str, role: Role) -> Browser<'_> {
        self.enter(name, &self.users.add(name, role).unwrap())
    }

    fn enter(&self, name: &str, password: &str) -> Browser<'_> {
        let (status, answer) = self.sign_in(name, password);
        assert_eq!(status, 303, "{answer}");
        let cookie = line(&answer, "Set-Cookie").split(';').next().unwrap().to_string();
        Browser { s: self, cookie }
    }

    fn diary(&self) -> Vec<String> {
        std::mem::take(&mut self.diary.lock().unwrap())
    }
}

impl Browser<'_> {
    fn ask(&self, what: &str, body: &str) -> (u16, String) {
        self.s.ask(what, &[("Cookie", &self.cookie), (api::HEADER, "none")], body)
    }

    fn spec(&self) -> api::Spec {
        read(&self.ask("GET /api/spec", "").1)
    }

    fn post<T: serde::Serialize>(&self, path: &str, value: &T) -> (u16, String) {
        self.ask(&format!("POST /api/{path}"), &serde_json::to_string(value).unwrap())
    }

    /// Gives an artifact another text.
    fn edit(&self, key: &str, body: &str) -> (u16, String) {
        let (status, answer) = self.ask(&format!("GET /api/artifact/{key}"), "");
        assert_eq!(status, 200, "{answer}");
        let d: api::Document = read(&answer);
        self.post("save", &api::Save { draft: api::Draft { body: body.into(), ..d.draft }, stamp: d.stamp })
    }
}

/// A line of an answer's head.
fn line<'a>(answer: &'a str, name: &str) -> &'a str {
    answer.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(": ")).unwrap_or_default()
}

#[test]
fn strangers_see_where_to_sign_in_and_nothing_else() {
    let s = Shared::new();
    let (status, page) = s.ask("GET /", &[], "");
    assert_eq!(status, 200);
    assert!(page.contains("<h1>Sign in to reqman</h1>") && !page.contains("<script"), "{page}");
    assert!(!page.contains("Fixture Specification") && !page.contains("<!--message"), "{page}");
    assert!(line(&page, "Content-Security-Policy").starts_with("default-src 'none'; style-src 'unsafe-inline';"));
    assert_eq!((line(&page, "Cache-Control"), line(&page, "Set-Cookie")), ("no-store", ""));
    assert_eq!(s.ask("GET /icon.svg", &[], "").0, 200);
    for path in ["/index.html", "/style.css", "/reqman_ui.js", "/reqman_ui_bg.wasm", "/nothing", "/../doc/main.tex"] {
        assert_eq!(s.ask(&format!("GET {path}"), &[], "").0, 401, "{path}");
    }
    s.f.write("doc/main.pdf", "%PDF-1.7\nNEED-STORE.KEEP-01\n%%EOF\n");
    let calls =
        ["GET /api/spec", "GET /api/revision", "GET /api/artifact/NEED-STORE.KEEP", "GET /api/pdf", "POST /api/save"]
            .into_iter()
            .chain(["POST /api/build", "POST /api/build/stop"]);
    for cookie in ["", "__Host-reqman=", "__Host-reqman=0123456789abcdef", "reqman=x"] {
        for what in calls.clone() {
            let (status, answer) = s.ask(what, &[("Cookie", cookie), (api::HEADER, "none")], "{}");
            assert_eq!(status, 401, "{what}");
            let refusal: api::Refusal = read(&answer);
            assert!(refusal.signed_out && !answer.contains("NEED"), "{answer}");
        }
    }
    assert_eq!(s.ask("PUT /", &[], "").0, 401);
    // Only at its own address, whatever else leads to the port.
    for host in ["127.0.0.1", "localhost:7313", "example.org", "reqman.example.org.evil.org"] {
        let (status, answer) = s.running.ask("GET /", &[("Host", host)], "");
        assert!(status == 403 && !answer.contains("Sign in"), "{host}: {answer}");
    }
}

#[test]
fn name_and_password_let_somebody_in() {
    let s = Shared::new();
    let password = s.users.add("maria", Role::Author).unwrap();
    // Whether the name or the password is wrong, strangers read the same.
    let body = |answer: String| answer.split_once("\r\n\r\n").unwrap().1.to_string();
    let (status, wrong) = s.sign_in("maria", "wrong");
    let (other, unknown) = s.sign_in("nobody", &password);
    assert_eq!((status, other, line(&wrong, "Set-Cookie")), (403, 403, ""));
    let wrong = body(wrong);
    assert!(wrong.contains("<p role=\"alert\">The name or the password is wrong.</p>"), "{wrong}");
    assert_eq!(wrong, body(unknown));

    // As a phone has it typed, with a capital and without hyphens.
    let (status, answer) = s.sign_in("+Maria+", &password.replace('-', "+").to_uppercase());
    assert_eq!((status, line(&answer, "Location")), (303, "/"));
    let cookie = line(&answer, "Set-Cookie");
    assert!(cookie.starts_with("__Host-reqman="), "{cookie}");
    assert!(cookie.ends_with("; Path=/; Max-Age=2592000; HttpOnly; SameSite=Lax; Secure"), "{cookie}");
    let maria = Browser { s: &s, cookie: cookie.split(';').next().unwrap().to_string() };
    let (status, page) = maria.ask("GET /", "");
    assert!(status == 200 && page.contains("start.js"), "{page}");
    assert_eq!(maria.ask("GET /reqman_ui_bg.wasm", "").0, 200);
    assert_eq!((maria.ask("GET /nothing", "").0, maria.ask("GET /api/nothing", "").0), (404, 404));
    let spec = maria.spec();
    assert_eq!(spec.user, Some(api::User { name: "maria".into(), role: "author".into(), writes: true }));
    // Where it lies on this machine is nobody else's business.
    assert_eq!((spec.artifacts.len(), spec.root.as_str()), (4, ""));

    // The cookie alone is not enough: the browser sends it for any page.
    let cookie = [("Cookie", maria.cookie.as_str())];
    for what in ["GET /api/spec", "POST /api/undo", "POST /api/leave"] {
        assert_eq!(s.ask(what, &cookie, "").0, 403, "{what}");
    }
    let form = format!("name=maria&password={password}");
    for origin in [None, Some("null"), Some("https://example.org"), Some("http://reqman.example.org")] {
        let headers: Vec<_> = origin.map(|o| ("Origin", o)).into_iter().collect();
        let (status, answer) = s.ask("POST /", &headers, &form);
        assert_eq!((status, line(&answer, "Set-Cookie")), (403, ""), "{origin:?}");
    }
    assert_eq!(s.sign_in("maria", &"x".repeat(5000)).0, 413);

    // Somebody else's specification has its own users.
    let other = Users::at(s.users.file().to_path_buf(), "/other/main.tex".into());
    let password = other.add("john", Role::Author).unwrap();
    assert_eq!(s.sign_in("john", &password).0, 403);
}

#[test]
fn each_does_what_their_role_allows() {
    let s = Shared::new();
    let (reader, author) = (s.with("john", Role::Reader), s.with("maria", Role::Author));
    let draw = |source: &str, help: bool| {
        serde_json::to_string(&api::Draw { source: source.into(), help, ..Default::default() }).unwrap()
    };
    let own = "\\begin{picture}(9,9)\\end{picture}";
    let (held, own, example, no_example) =
        (draw(HELD, false), draw(own, false), draw("\\reqoverviewdiagram", true), draw(own, true));
    let sections = author.spec().sections;
    let section = format!("GET /api/section/{}", sections.iter().find(|s| s.title == "Empty").unwrap().name);
    s.f.write("doc/main.pdf", "%PDF-1.7\n%%EOF\n");
    for (what, body, reads) in [
        ("GET /api/spec", "", true),
        ("GET /api/spec/fresh", "", true),
        ("GET /api/revision", "", true),
        ("GET /api/artifact/NEED-STORE.KEEP", "", true),
        (section.as_str(), "", true),
        ("GET /api/pdf", "", true),
        ("POST /api/drawing", held.as_str(), true),
        ("POST /api/drawing", own.as_str(), false),
        ("GET /api/help/diagrams", "", true),
        ("POST /api/drawing", example.as_str(), true),
        ("POST /api/check", "{}", false),
        ("POST /api/save", "{}", false),
        ("POST /api/delete", "{}", false),
        ("POST /api/move", "{}", false),
        ("POST /api/undo", "", false),
        ("POST /api/redo", "", false),
    ] {
        let (status, answer) = reader.ask(what, body);
        assert_eq!(status, if reads { 200 } else { 403 }, "{what}: {answer}");
        if !reads {
            let why = "To edit this specification takes the role author, and yours is reader.";
            assert_eq!(read::<api::Refusal>(&answer).message, why);
        }
        assert_ne!(author.ask(what, body).0, 403, "{what}");
    }
    assert!(!reader.spec().user.unwrap().writes);

    // The help is the same for both, and draws its own examples alone.
    assert_eq!(reader.spec().help, author.spec().help);
    let pages = reader.spec().help.pages;
    for page in &pages {
        let what = format!("GET /api/help/{}", page.name);
        let given = |b: &Browser| read::<api::HelpPage>(&b.ask(&what, "").1);
        let (to_reader, to_author) = (given(&reader), given(&author));
        assert_eq!((to_reader.title.as_str(), to_reader.html.is_empty()), (page.title.as_str(), false));
        assert_eq!(to_author.html, to_reader.html);
    }
    assert_eq!(pages.len(), 7);
    assert_eq!(reader.ask("GET /api/help/nothing", "").0, 404);
    assert_eq!(author.ask("POST /api/drawing", &no_example).0, 404);

    // What LaTeX may read on this machine is for its own user to settle, whom
    // no drawing asks here.
    let refused = |b: &Browser| {
        let (status, answer) = b.post("allow", &());
        assert_eq!(status, 403, "{answer}");
        read::<api::Refusal>(&answer).message
    };
    assert_eq!(refused(&author), "Only the user of the editor's own machine lets LaTeX draw there.");
    assert!(refused(&reader).starts_with("To edit this specification takes"));
    for (who, source) in [(&reader, &held), (&author, &own)] {
        let drawing: api::Drawing = read(&who.ask("POST /api/drawing", source).1);
        assert!(!matches!(drawing, api::Drawing::Asks(_)), "{drawing:?}");
    }

    // A skill tells an agent on this machine what to do. So no role is enough
    // to have one written, or to learn of those that lie there.
    let wish = serde_json::to_string(&api::PutSkills { dir: ".claude/skills".into(), update: false }).unwrap();
    for what in ["GET /api/skills", "POST /api/skills"] {
        let (status, answer) = author.ask(what, &wish);
        let why = read::<api::Refusal>(&answer).message;
        assert!(status == 403 && why.starts_with("Only the user of the editor's own machine puts skills"), "{answer}");
        assert_eq!(reader.ask(what, &wish).0, 403);
    }
    assert_eq!((author.spec().skills, s.f.path().join(".claude").exists()), (None, false));

    // What the list says counts from the next request on, and the page, which
    // asks every other second, learns it.
    let now = |b: &Browser| read::<api::Now>(&b.ask("GET /api/revision", "").1).user.unwrap();
    assert_eq!((now(&reader).writes, now(&author).writes), (false, true));
    s.users.set_role("john", Role::Author).unwrap();
    s.users.set_role("maria", Role::Reader).unwrap();
    assert_eq!(now(&reader), api::User { name: "john".into(), role: "author".into(), writes: true });
    assert!(!now(&author).writes);
    assert_eq!(reader.edit("NEED-FIND.WORD", "The tool shall find every thing.").0, 200);
    assert_eq!(author.edit("NEED-FIND.WORD", "The tool shall find nothing.").0, 403);
    assert!(s.f.read("doc/needs.tex").contains("The tool shall find every thing."));
}

// IMP-TEST.BUILDSHARED-01: satisfy TC-VIEW.BUILDPDF-01 partial: step 9 for a reader and an author, and the last of step 10 where the system does not hold LaTeX; the strangers are above
#[test]
fn an_author_builds_the_pdf_and_a_reader_sees_it() {
    let s = Shared::new();
    let (reader, author) = (s.with("john", Role::Reader), s.with("maria", Role::Author));
    let now = |b: &Browser| read::<api::Now>(&b.ask("GET /api/revision", "").1).build;
    for what in ["POST /api/build", "POST /api/build/stop"] {
        let (status, answer) = reader.ask(what, "");
        assert_eq!(status, 403, "{what}: {answer}");
    }
    assert_eq!(now(&reader), None);

    let (status, answer) = author.ask("POST /api/build", "");
    if confine::holds().is_err() {
        // Nobody there answers for its macros.
        let message = read::<api::Refusal>(&answer).message;
        assert!(status == 409 && message.starts_with("reqman builds the PDF only where the system holds"), "{message}");
        return assert_eq!(now(&author), None);
    }
    assert_eq!(status, 200, "{answer}");
    let api::Requested::Build(build) = read(&answer) else { panic!("{answer}") };
    assert_eq!((now(&reader).unwrap().number, reader.spec().build.unwrap().number), (build.number, build.number));
    let (status, answer) = author.ask("POST /api/build/stop", "");
    let ended: Option<api::Build> = read(&answer);
    assert!(status == 200 && ended.as_ref().is_some_and(|b| !b.runs()), "{answer}");
    assert_eq!(now(&reader), ended);
}

#[test]
fn a_session_ends_with_what_it_rests_on() {
    let s = Shared::new();
    let revision = |b: &Browser| b.ask("GET /api/revision", "").0;
    let (phone, password) = (s.with("maria", Role::Author), s.users.renew("maria").unwrap());
    assert_eq!(revision(&phone), 401);
    let (phone, desk) = (s.enter("maria", &password), s.enter("maria", &password));
    let (status, answer) = phone.ask("POST /api/leave", "");
    assert_eq!(status, 200);
    assert!(line(&answer, "Set-Cookie").starts_with("__Host-reqman=; Path=/; Max-Age=0;"), "{answer}");
    assert_eq!((revision(&phone), revision(&desk)), (401, 200));
    s.users.remove("maria").unwrap();
    assert_eq!((revision(&desk), s.sign_in("maria", &password).0), (401, 403));
    // Where the list cannot be read, nobody is let in on the last one.
    let first = s.with("john", Role::Reader);
    std::fs::write(s.users.file(), "nonsense").unwrap();
    let (status, answer) = first.ask("GET /api/spec", "");
    assert_eq!(status, 503);
    assert!(!answer.contains("users.toml") && !answer.contains(s.f.path().to_str().unwrap()), "{answer}");
    assert_eq!(s.sign_in("john", "x").0, 503);
}

#[test]
fn each_undoes_their_own_edits() {
    let s = Shared::new();
    let (maria, john) = (s.with("maria", Role::Author), s.with("john", Role::Author));
    assert_eq!(maria.edit("NEED-FIND.WORD", "The tool shall find every thing.").0, 200);
    assert_eq!(john.edit("DES-STORE.FILE", "The store is one file (\\reqref{NEED-STORE.KEEP-01}).").0, 200);
    let undo = |b: &Browser| b.spec().undo.unwrap_or_default();
    assert_eq!(undo(&maria), "the edit that made NEED-FIND.WORD-02");
    assert_eq!(undo(&john), "the edit that made DES-STORE.FILE-02");
    // Hers is not the last one, and still the one that she takes back.
    assert_eq!(maria.ask("POST /api/undo", "").0, 200);
    assert!(s.f.read("doc/needs.tex").contains("The tool shall find things."));
    assert!(s.f.read("doc/designs.tex").contains("The store is one file"));
    let (status, answer) = maria.ask("POST /api/undo", "");
    assert!(status == 409 && answer.contains("nothing to undo"), "{answer}");
    // An edit of his leaves hers to redo, unless it is in the same file.
    assert_eq!(john.edit("CHK-STORE.FILE", "Keep a thing.").0, 200);
    assert!(maria.spec().redo.is_some() && john.spec().redo.is_none());
    assert_eq!(john.edit("NEED-STORE.KEEP", "The tool shall keep things.").0, 200);
    let (status, answer) = maria.ask("POST /api/redo", "");
    assert!(status == 409 && answer.contains("can no longer be redone"), "{answer}");
    assert!(s.f.read("doc/needs.tex").contains("The tool shall keep things."));
}

#[test]
fn its_user_reads_what_goes_on() {
    let s = Shared::new();
    let password = s.users.add("maria", Role::Author).unwrap();
    let maria = s.enter("maria", &password);
    maria.edit("NEED-FIND.WORD", "The tool shall find every thing.");
    maria.ask("POST /api/undo", "");
    maria.ask("POST /api/leave", "");
    let diary = s.diary();
    assert_eq!(
        diary,
        [
            "maria signed in, as author",
            "maria: Saved NEED-FIND.WORD-02, which was NEED-FIND.WORD-01.",
            "maria: Undid the edit that made NEED-FIND.WORD-02.",
            "maria signed out",
        ]
    );
    // What anybody can cause takes one line, however often they do.
    for name in ["maria", "nobody", "\x1b[2J"] {
        for _ in 0..20 {
            s.sign_in(name, "wrong");
        }
    }
    assert_eq!(s.diary(), ["refused: a sign-in as maria, with a wrong password"]);
    let token = maria.cookie.split_once('=').unwrap().1;
    assert!(!diary.iter().any(|l| l.contains(&password) || l.contains(token)));
}

#[test]
fn a_wrong_host_tells_its_user_what_the_proxy_does() {
    let s = Shared::new();
    s.running.ask("GET /", &[("Host", "localhost:7313\x1b[2J")], "");
    s.running.ask("GET /", &[("Host", "localhost:7313")], "");
    let diary = s.diary();
    let asked = "refused: a request for the host “localhost:7313”. Does the proxy hand on the header Host as it came?";
    assert_eq!(diary, [asked]);
}

#[test]
fn strangers_hold_nobody_up() {
    let s = Shared::new();
    let maria = s.with("maria", Role::Author);
    let halves: Vec<_> = (0..60)
        .map(|_| {
            let mut stream = s.running.connect();
            let head =
                format!("POST / HTTP/1.1\r\nHost: {HOST}\r\nOrigin: {ORIGIN}\r\nContent-Length: 4000\r\n\r\nname=");
            stream.write_all(head.as_bytes()).unwrap();
            stream
        })
        .collect();
    let begun = std::time::Instant::now();
    assert_eq!(maria.ask("GET /api/spec", "").0, 200);
    assert!(begun.elapsed() < Duration::from_secs(3), "{:?}", begun.elapsed());
    drop(halves);
    let mut stream = s.running.connect();
    let head = format!("POST / HTTP/1.1\r\nHost: {HOST}\r\nOrigin: {ORIGIN}\r\nContent-Length: 1000000000000\r\n\r\n");
    stream.write_all(head.as_bytes()).unwrap();
    stream.write_all(&[b'x'; 5000]).unwrap();
    assert_eq!(answer(stream).0, 413);
    assert_eq!(maria.ask("GET /api/revision", "").0, 200);
}

#[test]
fn an_author_reaches_no_other_file() {
    let s = Shared::new();
    s.f.write("secret.tex", "A key of this user.");
    s.f.write("doc/secret.tex", "Another one.");
    let maria = s.with("maria", Role::Author);
    let sources = || ["doc/main.tex", "doc/needs.tex", "doc/designs.tex"].map(|p| s.f.read(p));
    let before = sources();
    let d: api::Document = read(&maria.ask("GET /api/artifact/NEED-FIND.WORD", "").1);
    let secret = s.f.path().join("secret.tex");
    for file in ["secret", "../secret", "../secret.tex", secret.to_str().unwrap(), "/etc/passwd", "needs"] {
        let input = format!("\\input{{{file}}}");
        let around = |from: &str, to: &str| {
            format!("{from}x\n\\end{{requirement}}\n{input}\n\\begin{{requirement}}{{NEED-A.B-01}}{to}")
        };
        let latex = |text: &str| api::Words { text: text.to_string(), latex: true };
        let cover = |kind: String, target: &str| api::DraftObligation {
            kind,
            target: target.into(),
            of_type: true,
            ..Default::default()
        };
        let with = |change: &dyn Fn(&mut api::Draft)| {
            let mut draft = d.draft.clone();
            change(&mut draft);
            draft
        };
        let tries = [
            with(&|d| d.body = format!("See {input}")),
            with(&|d| d.body = format!("\\include{{{file}}}")),
            with(&|d| d.body = around("", "{T}\ny")),
            with(&|d| d.title = latex(&input)),
            with(&|d| d.title = latex(&around("T}", "{T"))),
            with(&|d| d.terminal = Some(latex(&input))),
            with(&|d| d.terminal = Some(latex(&around("]", "{T}[")))),
            with(&|d| d.status = format!("draft][need]{{T}}{input}")),
            with(&|d| d.stereotype = around("need]{T}", "[draft][need")),
            with(&|d| d.obligations.push(cover(format!("satisfy}}{{DES}}{input}\\reqcover{{satisfy"), "DES"))),
            with(&|d| d.obligations.push(cover("satisfy".into(), &format!("DES}}{input}\\reqcover{{satisfy}}{{DES")))),
            with(&|d| {
                let (kind, id) = (format!("input{{{file}}}\\trace"), "NEED-STORE.KEEP-01".to_string());
                d.relationships.push(api::Link { kind, to: String::new(), id })
            }),
            with(&|d| {
                let id = format!("NEED-STORE.KEEP-01}}{input}\\trace{{NEED-STORE.KEEP-01");
                d.relationships.push(api::Link { kind: "trace".into(), to: String::new(), id })
            }),
            with(&|d| d.subid = format!("A.B-01}}{input}")),
            with(&|d| (d.key, d.place) = (None, Some(api::Place::In(file.to_string())))),
        ];
        for draft in tries {
            let save = api::Save { draft, stamp: d.stamp.clone() };
            let (checked, saved) = (maria.post("check", &save.draft), maria.post("save", &save));
            assert_eq!(saved.0, 409, "{:?}: {}", save.draft, saved.1);
            assert!(!format!("{checked:?}{saved:?}").contains(" key of this "), "{checked:?} {saved:?}");
        }
    }
    assert_eq!(sources(), before);
}

/// A link in the place of the PDF leads nobody out of the specification.
#[cfg(unix)]
#[test]
fn a_reader_gets_the_specifications_pdf_and_no_other() {
    use std::os::unix::fs::symlink;
    let s = Shared::new();
    let john = s.with("john", Role::Reader);
    let pdf = |words: &str| format!("%PDF-1.7\n{words}\n%%EOF\n");
    s.f.write("letter.pdf", &pdf("A letter of this user."));
    s.f.write("doc/build/main.pdf", &pdf("The specification."));
    let here = s.f.path().join("doc/main.pdf");
    for elsewhere in ["../letter.pdf", s.f.path().join("letter.pdf").to_str().unwrap()] {
        symlink(elsewhere, &here).unwrap();
        let (status, answer) = john.ask("GET /api/pdf", "");
        assert!(status == 409 && !answer.contains("letter"), "{answer}");
        assert_eq!(john.spec().pdf, None);
        std::fs::remove_file(&here).unwrap();
    }
    symlink("build/main.pdf", &here).unwrap();
    let (status, answer) = john.ask("GET /api/pdf", "");
    assert!(status == 200 && answer.ends_with(&pdf("The specification.")), "{answer}");
    // The page learns its name, and not where it lies.
    let now: api::Now = read(&john.ask("GET /api/revision", "").1);
    assert_eq!(now.pdf.unwrap().name, "main.pdf");
}

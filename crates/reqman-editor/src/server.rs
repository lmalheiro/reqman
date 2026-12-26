//! The server: the front end's files, and the session as JSON.
//!
//! It listens on this machine only, and its user has the editor alone. Its
//! address holds a key, made at each start, which the front end sends back
//! with each request, so that no other page of the browser, and no other user
//! who does not know it, reads or writes the specification through it.
//!
//! Its user may also share it. People then come through a proxy or a tunnel
//! of that user's, which brings TLS, and sign in: no key is of use any more,
//! and each request is answered for somebody whose role allows it.

// IMP-EDITOR.SHARE-01: satisfy FDS-TENANT.ENTRY-02 steps 2 to 6, the failures and the last invariant: the page for strangers, and what each request needs
// IMP-EDITOR.ALLOW-01: satisfy FDS-VIEW.CONSENT-01 partial: steps 3 and 4 and the first invariant, whose word counts for a drawing
// IMP-EDITOR.REQUESTED-01: satisfy FDS-VIEW.BUILD-01 partial: of step 1, who may request a build; its state in each answer; the question where the system does not hold LaTeX, and the refusal in a shared editor; its end with the service
// IMP-EDITOR.SKILLSASKED-01: satisfy FDS-AGENT.SKILLINSTALL-01 partial: the last invariant, that nobody who signed in has a skill written

use crate::access::{Access, Permission, Role, User, is_this_machine};
use crate::builds::{self, Builds};
use crate::consent::Consent;
use crate::drawing::{Document, Drawings};
use crate::help::{self, Examples};
use crate::http::{self, Request, Response};
use crate::pdf;
use crate::session::{Answer, Session};
use crate::skills;
use hyper::body::Bytes;
use hyper::header::{self, HeaderValue};
use hyper::http::request::Parts;
use hyper::{Method, StatusCode};
use reqman_api as api;
use reqman_git::{Repo, programs};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};
use tokio::sync::{Notify, Semaphore};

/// A file of the front end: its name, its type and its bytes.
type File = (&'static str, &'static str, &'static [u8]);

/// The front end, built by this crate's build script.
const FILES: &[File] = &[
    ("index.html", "text/html; charset=utf-8", include_bytes!("../../reqman-ui/index.html")),
    ("style.css", "text/css; charset=utf-8", include_bytes!("../../reqman-ui/assets/style.css")),
    ("icon.svg", "image/svg+xml", include_bytes!("../../reqman-ui/assets/icon.svg")),
    ("start.js", "text/javascript; charset=utf-8", include_bytes!("../../reqman-ui/assets/start.js")),
    ("codemirror.js", "text/javascript; charset=utf-8", include_bytes!("../../reqman-ui/assets/codemirror.js")),
    ("reqman_ui.js", "text/javascript; charset=utf-8", include_bytes!(concat!(env!("OUT_DIR"), "/ui/reqman_ui.js"))),
    ("reqman_ui_bg.wasm", "application/wasm", include_bytes!(concat!(env!("OUT_DIR"), "/ui/reqman_ui_bg.wasm"))),
];

/// What a stranger sees of a shared editor, beside the icon.
const SIGN_IN: &str = include_str!("sign-in.html");

/// Names a directory that holds these files, for work on the front end: the
/// server reads them there at each request, instead of its own.
const ELSEWHERE: &str = "REQMAN_UI_DIST";

/// What the page may load: its own files, the pictures that it makes of the
/// drawings, and nothing from elsewhere. No other page shows it in a frame.
const POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; \
                      img-src 'self' data: blob:; connect-src 'self'; base-uri 'none'; form-action 'none'; \
                      frame-ancestors 'none'";

/// The same for the page to sign in at, which has a form and no script.
const SIGN_IN_POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; img-src 'self'; base-uri 'none'; \
                              form-action 'self'; frame-ancestors 'none'";

/// More than any draft takes, and more than any name with its password.
const LARGEST: usize = 8 * 1024 * 1024;
const CREDENTIALS: usize = 4 * 1024;

/// How long what follows the head of a request may take to come.
const PATIENCE: Duration = Duration::from_secs(60);
const WITH_STRANGERS: Duration = Duration::from_secs(10);

/// How many requests wait for LaTeX at a time. The others wait without
/// keeping anybody from an answer that needs none.
const EASELS: usize = 8;

/// How often the user of this machine reads of what was refused.
const REFUSED: Duration = Duration::from_secs(60);

pub struct Server {
    /// Where it listens, and the listener, until `run` takes that.
    at: SocketAddr,
    port: Mutex<Option<TcpListener>>,
    stop: Notify,
    door: Door,
    session: Mutex<Session>,
    drawings: Drawings,
    builds: Builds,
    /// Whether the user of this machine lets LaTeX draw where nothing holds
    /// it. Whoever signs in cannot.
    consent: Option<Consent>,
    examples: Examples,
    easels: Semaphore,
    files: Option<PathBuf>,
}

/// Whom the server lets in.
enum Door {
    /// The user of this machine, who has the key.
    Key(String),
    /// Who signs in.
    Shared(Access, Diary),
}

/// Tells the user of this machine what goes on in a shared editor.
struct Diary {
    write: Box<dyn Fn(&str) + Send + Sync>,
    /// When it last told of something refused, and how often that happened
    /// since.
    refused: Mutex<(Option<SystemTime>, usize)>,
}

impl Diary {
    fn note(&self, what: &str) {
        (self.write)(what);
    }

    /// Notes what was refused, which anybody can have happen at any rate.
    fn refused(&self, what: impl FnOnce() -> String) {
        let now = SystemTime::now();
        let mut held = self.refused.lock().unwrap_or_else(|e| e.into_inner());
        if held.0.is_some_and(|last| now.duration_since(last).is_ok_and(|past| past < REFUSED)) {
            held.1 += 1;
            return;
        }
        let since = std::mem::replace(&mut *held, (Some(now), 0)).1;
        let more = if since > 0 { format!(", and {since} more since the last such line") } else { String::new() };
        self.note(&format!("refused: {}{more}", what()));
    }
}

/// What a request is for, once it is settled that its sender may have that.
enum Errand {
    /// A file of the page.
    Page(&'static File),
    /// The page to sign in at.
    SignIn,
    /// A name with a password.
    Enter,
    /// The end of a session, by its token.
    Leave(String, User),
    Call(Call, Option<User>),
}

impl Errand {
    /// What may follow the head of the request.
    fn takes(&self) -> (usize, Duration) {
        match self {
            Errand::Call(..) => (LARGEST, PATIENCE),
            _ => (CREDENTIALS, WITH_STRANGERS),
        }
    }
}

/// What the page asks of the session.
#[derive(Debug)]
enum Call {
    Spec {
        fresh: bool,
    },
    Revision,
    Artifact(String),
    Section(String),
    Pdf,
    /// To build the PDF.
    Build,
    /// To end the build that is under way.
    Stop,
    /// A page of the help, by its name.
    Help(String),
    Drawing,
    /// To let LaTeX draw the specification.
    Allow,
    /// Where agents look for skills in the repository, and what lies there.
    Skills,
    /// To put skills into a directory, or to update them there.
    PutSkills,
    Check,
    Save,
    Delete,
    Move,
    Undo,
    Redo,
}

impl Call {
    fn parse(method: &Method, path: &str) -> Option<Call> {
        let (name, rest) = path.split_once('/').unwrap_or((path, ""));
        Some(match (method.as_str(), name) {
            ("GET", "spec") => Call::Spec { fresh: rest == "fresh" },
            ("GET", "revision") => Call::Revision,
            ("GET", "artifact") => Call::Artifact(rest.to_string()),
            ("GET", "section") => Call::Section(rest.to_string()),
            ("GET", "pdf") => Call::Pdf,
            ("GET", "help") => Call::Help(rest.to_string()),
            ("GET", "skills") => Call::Skills,
            ("POST", "skills") => Call::PutSkills,
            ("POST", "drawing") => Call::Drawing,
            ("POST", "allow") => Call::Allow,
            ("POST", "build") if rest.is_empty() => Call::Build,
            ("POST", "build") if rest == "stop" => Call::Stop,
            ("POST", "check") => Call::Check,
            ("POST", "save") => Call::Save,
            ("POST", "delete") => Call::Delete,
            ("POST", "move") => Call::Move,
            ("POST", "undo") => Call::Undo,
            ("POST", "redo") => Call::Redo,
            _ => return None,
        })
    }

    /// The permission that it takes. A drawing of the specification, or of the
    /// help, is for whoever reads that, and any other is part of an edit: `draw` tells
    /// them apart.
    fn takes(&self) -> Permission {
        match self {
            Call::Spec { .. } | Call::Revision | Call::Artifact(_) | Call::Section(_) => Permission::Read,
            Call::Pdf | Call::Help(_) | Call::Drawing => Permission::Read,
            Call::Check | Call::Save | Call::Delete | Call::Move | Call::Undo | Call::Redo => Permission::Write,
            // It keeps this machine at work, and writes a file there.
            Call::Build | Call::Stop => Permission::Write,
            // And more than any role gives: `call` refuses them to whoever signed in.
            Call::Allow | Call::Skills | Call::PutSkills => Permission::Write,
        }
    }
}

impl Server {
    /// The editor of this machine's user, on `port`, or on another one if
    /// that is taken.
    pub fn new(session: Session, port: u16) -> Result<Arc<Server>, String> {
        let consent = Consent::of(&session.main_path());
        Server::with(session, port, consent, Drawings::new)
    }

    /// The same, with that user's word on LaTeX from elsewhere than their own
    /// list, and with these drawings.
    pub fn with(
        session: Session,
        port: u16,
        consent: Consent,
        drawings: fn() -> Drawings,
    ) -> Result<Arc<Server>, String> {
        let mut key = [0u8; 16];
        getrandom::fill(&mut key).map_err(|e| format!("no random numbers: {e}"))?;
        let key = Door::Key(key.iter().map(|b| format!("{b:02x}")).collect());
        let port = listen(port).or_else(|_| listen(0)).map_err(|e| format!("cannot listen on this machine: {e}"))?;
        Ok(Server::start(session, port, key, Some(consent), drawings))
    }

    /// An editor for several people, on the port that the proxy in front of
    /// it knows. `diary` takes what its user should know, a line at a time.
    pub fn shared(
        session: Session,
        port: u16,
        access: Access,
        diary: impl Fn(&str) + Send + Sync + 'static,
    ) -> Result<Arc<Server>, String> {
        if access.users().list()?.is_empty() {
            return Err("nobody may sign in yet: add somebody with `reqman-editor users add NAME ROLE`".to_string());
        }
        let port = listen(port).map_err(|e| format!("cannot listen on port {port} of this machine: {e}"))?;
        let diary = Diary { write: Box::new(diary), refused: Mutex::default() };
        Ok(Server::start(session, port, Door::Shared(access, diary), None, Drawings::for_others))
    }

    fn start(
        session: Session,
        (port, at): (TcpListener, SocketAddr),
        door: Door,
        consent: Option<Consent>,
        drawings: fn() -> Drawings,
    ) -> Arc<Server> {
        let drawn = drawings();
        Arc::new(Server {
            at,
            port: Mutex::new(Some(port)),
            stop: Notify::new(),
            door,
            session: Mutex::new(session),
            builds: Builds::on(drawn.bench().clone()),
            drawings: drawn,
            consent,
            examples: Examples::new(drawings()),
            easels: Semaphore::new(EASELS),
            files: std::env::var_os(ELSEWHERE).map(PathBuf::from),
        })
    }

    /// Where it listens.
    pub fn local(&self) -> String {
        format!("http://{}", self.at)
    }

    /// The address to open.
    pub fn address(&self) -> String {
        match &self.door {
            Door::Key(key) => format!("{}/?key={key}", self.local()),
            Door::Shared(access, _) => access.address().to_string(),
        }
    }

    /// Answers requests until `stop`, once.
    pub fn run(self: &Arc<Server>) -> Result<(), String> {
        let port = self.port.lock().unwrap_or_else(|e| e.into_inner()).take();
        let port = port.ok_or("this server ran already")?;
        // LaTeX takes longest over its first drawing, so it starts now.
        let server = self.clone();
        let ahead = std::thread::spawn(move || {
            let document = Some(server.session(None)).filter(|s| s.draws()).map(|s| server.drawn_in(&s, None, ""));
            if let Some(document) = document {
                server.drawings.prepare(&document);
            }
        });
        let server = self.clone();
        let served = http::serve(port, &self.stop, move |request| server.clone().answer(request));
        let _ = ahead.join();
        self.builds.stop();
        self.drawings.clear();
        self.examples.clear();
        served
    }

    pub fn stop(&self) {
        self.builds.give_up();
        self.drawings.stop();
        self.examples.stop();
        self.stop.notify_one();
    }

    /// Says what the desktop client around the page offers now, for the next
    /// index that the page loads.
    pub fn in_window(&self, desktop: api::Desktop) {
        self.session.lock().unwrap_or_else(|e| e.into_inner()).in_window(desktop);
    }

    /// The session, at work for somebody.
    fn session(&self, user: Option<&User>) -> MutexGuard<'_, Session> {
        // A request that failed half way wrote all its files or none.
        let mut session = self.session.lock().unwrap_or_else(|e| e.into_inner());
        session.work_for(user.map(|u| api::User {
            name: u.name.clone(),
            role: u.role.name().to_string(),
            writes: u.role.may(Permission::Write),
        }));
        session.is_built(self.builds.now());
        session
    }

    async fn answer(self: Arc<Server>, request: Request) -> Response {
        let (head, body) = request.into_parts();
        let errand = match self.admit(&head) {
            Ok(errand) => errand,
            Err(refused) => {
                http::pass_over(body, WITH_STRANGERS).await;
                return refused;
            }
        };
        let (most, within) = errand.takes();
        let body = match http::read(body, most, within).await {
            Ok(body) => body,
            Err((status, why)) => return refusal(status, why),
        };
        let _easel = match errand {
            Errand::Call(Call::Drawing, _) => self.easels.acquire().await.ok(),
            _ => None,
        };
        let server = self.clone();
        let done = tokio::task::spawn_blocking(move || server.run_errand(errand, &body)).await;
        done.unwrap_or_else(|_| refusal(500, "The editor failed over this request."))
    }

    /// Settles from the head of a request who sends it and whether they may
    /// have what it asks for, before anything else of it is read.
    fn admit(&self, head: &Parts) -> Result<Errand, Response> {
        let host = text(head, header::HOST);
        let path = head.uri.path();
        let call = path.strip_prefix("/api/");
        let parsed = |call: &str| Call::parse(&head.method, call).ok_or_else(|| refusal(404, "no such request"));
        let (access, diary) = match &self.door {
            Door::Shared(access, diary) => (access, diary),
            Door::Key(key) => {
                // Another name leads here through a tunnel, or through a page
                // that had the name of its own host changed to this machine.
                if !is_this_machine(host) {
                    return Err(refusal(403, "This editor is not shared. Its user starts it with --share for that."));
                }
                return match call {
                    Some(call) if text(head, api::HEADER) == key => Ok(Errand::Call(parsed(call)?, None)),
                    Some(_) => Err(refusal(
                        403,
                        "This page is from an earlier run of the editor: open the address that it printed last.",
                    )),
                    None => page(head),
                };
            }
        };
        if !access.address().is(host) {
            diary.refused(|| {
                format!("a request for the host “{}”. Does the proxy hand on the header Host as it came?", shown(host))
            });
            return Err(refusal(403, "Nothing is shared at this address."));
        }
        let cookies = head.headers.get_all(header::COOKIE).iter().filter_map(|c| c.to_str().ok());
        let token = access.address().token(cookies).unwrap_or_default();
        // The page asks this by itself, every other second.
        let active = call != Some("revision");
        let user = access.who(token, SystemTime::now(), active).map_err(|e| {
            diary.refused(|| format!("everybody, while the list of users cannot be read: {e}"));
            refusal(503, "The editor cannot read who may use it. Tell the person who shares it.")
        })?;
        match (call, user) {
            // No page of another host can have a browser send this header.
            (Some(_), _) if !head.headers.contains_key(api::HEADER) => {
                Err(refusal(403, "Only the editor's page may ask this."))
            }
            (Some(_), None) => Err(signed_out()),
            (Some("leave"), Some(user)) if head.method == Method::POST => Ok(Errand::Leave(token.to_string(), user)),
            (Some(call), Some(user)) => {
                let call = parsed(call)?;
                allowed(&user, call.takes())?;
                Ok(Errand::Call(call, Some(user)))
            }
            (None, _) if head.method == Method::POST && path == "/" => {
                // A browser names the page that a form was sent from.
                if text(head, header::ORIGIN) != access.address().to_string() {
                    return Err(refusal(403, "Sign in on the editor's own page."));
                }
                Ok(Errand::Enter)
            }
            (None, Some(_)) => page(head),
            (None, None) if head.method == Method::GET && path == "/" => Ok(Errand::SignIn),
            (None, None) if path == "/icon.svg" => page(head),
            (None, None) => Err(signed_out()),
        }
    }

    fn run_errand(&self, errand: Errand, body: &[u8]) -> Response {
        match (errand, &self.door) {
            (Errand::Page((name, kind, bytes)), _) => match &self.files {
                Some(dir) => match std::fs::read(dir.join(name)) {
                    Ok(bytes) => respond(200, kind, bytes),
                    Err(e) => refusal(404, &format!("{name}: {e}")),
                },
                None => respond(200, kind, Bytes::from_static(bytes)),
            },
            (Errand::Call(call, user), _) => self.call(&call, user.as_ref(), body),
            (Errand::SignIn, _) => sign_in(200, ""),
            (Errand::Enter, Door::Shared(access, diary)) => enter(access, diary, body),
            (Errand::Leave(token, user), Door::Shared(access, diary)) => {
                access.leave(&token);
                diary.note(&format!("{} signed out", user.name));
                setting(json(&()), &access.address().cookie(None))
            }
            (Errand::Enter | Errand::Leave(..), Door::Key(_)) => refusal(404, "no such request"),
        }
    }

    fn call(&self, call: &Call, user: Option<&User>, body: &[u8]) -> Response {
        match call {
            Call::Spec { fresh } => {
                let mut s = self.session(user);
                if *fresh {
                    s.reload();
                } else {
                    s.refresh();
                }
                json(&s.spec())
            }
            Call::Revision => {
                let mut s = self.session(user);
                s.refresh();
                json(&s.now())
            }
            Call::Artifact(key) => reply(self.session(user).document(key)),
            Call::Section(name) => reply(self.session(user).section(name)),
            Call::Pdf => {
                // The request names no file: there is one PDF. It may be
                // long, and the session is free while it is read.
                let main = self.session(user).main_path();
                match pdf::read(&main) {
                    Ok(bytes) => respond(200, "application/pdf", bytes),
                    Err(why) => refusal(409, &why),
                }
            }
            Call::Help(name) => match help::page(name) {
                Some(Ok(page)) => json(&page),
                Some(Err(why)) => refusal(500, &why),
                None => refusal(404, "The help of this release has no such page."),
            },
            Call::Build => self.build(user),
            Call::Stop => json(&self.builds.stop()),
            Call::Drawing => with(body, |d| self.draw(user, &d)),
            Call::Allow => match &self.consent {
                Some(consent) => json(&api::Allowed { lost: consent.give().err() }),
                None => refusal(403, "Only the user of the editor's own machine lets LaTeX draw there."),
            },
            Call::Skills => self.skills(user, skills::there),
            Call::PutSkills => with(body, |wish| self.skills(user, |repo| skills::put(repo, &wish))),
            Call::Check => with(body, |d| reply(self.session(user).check(&d))),
            Call::Save => with(body, |d| self.wrote(user, self.session(user).save(&d))),
            Call::Delete => with(body, |d| self.wrote(user, self.session(user).delete(&d))),
            Call::Move => with(body, |d| self.wrote(user, self.session(user).arrange(&d))),
            Call::Undo => self.wrote(user, self.session(user).step_back(false)),
            Call::Redo => self.wrote(user, self.session(user).step_back(true)),
        }
    }

    fn draw(&self, user: Option<&User>, d: &api::Draw) -> Response {
        if d.help {
            let drawing = self.examples.draw(&d.source);
            return drawing.map_or_else(|| refusal(404, "The help of this release has no such drawing."), |d| json(&d));
        }
        // LaTeX takes its time, and the session is free meanwhile.
        let document = {
            let s = self.session(user);
            // LaTeX of one's own can do more than show a picture.
            if let Some(user) = user.filter(|_| !s.has_drawing(&d.source))
                && let Err(refused) = allowed(user, Permission::Write)
            {
                return refused;
            }
            self.drawn_in(&s, d.key.as_deref(), &d.source)
        };
        json(&self.drawings.draw(&document, &d.source))
    }

    /// Starts a build of the PDF, unless one is under way.
    fn build(&self, user: Option<&User>) -> Response {
        if let Some(build) = self.builds.now().filter(api::Build::runs) {
            return json(&api::Requested::Build(build));
        }
        let (bench, trusted) = (self.drawings.bench(), self.trusted());
        match bench.holds() {
            Err(why) if bench.is_strict() => return refusal(409, &builds::held_to(&why)),
            // A machine without LaTeX has nothing to ask.
            Err(why) if !trusted && programs::find("pdflatex").is_some() => return json(&api::Requested::Asks(why)),
            _ => {}
        }
        let at = SystemTime::now();
        let order = self.session(user).order(at);
        match order {
            Ok(mut order) => {
                order.project.trusted = trusted;
                json(&api::Requested::Build(self.builds.begin(order)))
            }
            Err(why) => refused(409, &why),
        }
    }

    /// What LaTeX needs to draw something of the session, with the word of the
    /// user of this machine as it is now.
    fn drawn_in(&self, s: &Session, key: Option<&str>, source: &str) -> Document {
        s.drawn_in(key, source).trusted(self.trusted())
    }

    /// Whether the user of this machine answers for the macros of the
    /// specification.
    fn trusted(&self) -> bool {
        self.consent.as_ref().is_some_and(Consent::given)
    }

    /// Looks after the skills in the repository for the user of this machine,
    /// whose agents do what they say. Nobody signed in has any written there.
    fn skills<T: Serialize>(&self, user: Option<&User>, work: impl FnOnce(&Repo) -> Result<T, String>) -> Response {
        if user.is_some() {
            return refusal(403, "Only the user of the editor's own machine puts skills for coding agents there.");
        }
        // The session is free while files are read and written.
        let repo = self.session(user).repo().cloned();
        let outside = || "skills go into the repository of a specification, and this one lies in none".to_string();
        match repo.ok_or_else(outside).and_then(|repo| work(&repo)) {
            Ok(value) => json(&value),
            Err(why) => refusal(409, &why),
        }
    }

    /// Answers an edit, and notes it where several people make them.
    fn wrote(&self, user: Option<&User>, answer: Answer<api::Saved>) -> Response {
        if let (Ok(saved), Some(user), Door::Shared(_, diary)) = (&answer, user, &self.door) {
            diary.note(&format!("{}: {}", user.name, saved.message));
        }
        reply(answer)
    }
}

/// Listens on this machine alone, and says where.
fn listen(port: u16) -> std::io::Result<(TcpListener, SocketAddr)> {
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))?;
    let at = listener.local_addr()?;
    Ok((listener, at))
}

/// What a request says under a name, or nothing.
fn text(head: &Parts, name: impl header::AsHeaderName) -> &str {
    head.headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or_default()
}

/// What a stranger wrote, fit for a terminal.
fn shown(text: &str) -> String {
    text.chars().take(60).flat_map(char::escape_debug).collect()
}

/// The file of the page that a request names.
fn page(head: &Parts) -> Result<Errand, Response> {
    if head.method != Method::GET {
        return Err(refusal(405, "only GET"));
    }
    let name = match head.uri.path() {
        "/" => "index.html",
        path => path.trim_start_matches('/'),
    };
    FILES.iter().find(|(n, _, _)| *n == name).map(Errand::Page).ok_or_else(|| refusal(404, "no such page"))
}

/// Refuses what somebody's role does not allow, and names what would.
fn allowed(user: &User, permission: Permission) -> Result<(), Response> {
    if user.role.may(permission) {
        return Ok(());
    }
    let what = match permission {
        Permission::Read => "read this specification",
        Permission::Write => "edit this specification",
    };
    let roles: Vec<&str> = Role::ALL.iter().filter(|r| r.may(permission)).map(|r| r.name()).collect();
    let role = user.role.name();
    Err(refusal(403, &format!("To {what} takes the role {}, and yours is {role}.", roles.join(" or "))))
}

fn enter(access: &Access, diary: &Diary, body: &[u8]) -> Response {
    let field = |name: &str| {
        let found = form_urlencoded::parse(body).find(|(n, _)| n == name);
        found.map(|(_, value)| value.into_owned()).unwrap_or_default()
    };
    let name = field("name");
    match access.enter(&name, &field("password"), SystemTime::now()) {
        Ok(Some((token, user))) => {
            diary.note(&format!("{} signed in, as {}", user.name, user.role.name()));
            // A page that a browser goes to by itself is not sent twice.
            let mut answer = setting(respond(303, "text/plain", ""), &access.address().cookie(Some(&token)));
            answer.headers_mut().insert(header::LOCATION, HeaderValue::from_static("/"));
            answer
        }
        Ok(None) => {
            diary.refused(|| {
                let known =
                    access.users().list().is_ok_and(|all| all.iter().any(|u| u.name == name.trim().to_lowercase()));
                // Somebody may have typed a password there.
                let name = if known {
                    format!("{}, with a wrong password", shown(&name))
                } else {
                    "a name that nobody has".into()
                };
                format!("a sign-in as {name}")
            });
            sign_in(403, "The name or the password is wrong.")
        }
        Err(e) => {
            diary.refused(|| format!("everybody, while the list of users cannot be read: {e}"));
            sign_in(503, "The editor cannot read who may use it. Tell the person who shares it.")
        }
    }
}

/// The page to sign in at, with what went wrong before.
fn sign_in(status: u16, trouble: &str) -> Response {
    let alert = if trouble.is_empty() { String::new() } else { format!("<p role=\"alert\">{trouble}</p>") };
    let mut page = respond(status, "text/html; charset=utf-8", SIGN_IN.replace("<!--message-->", &alert));
    page.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(SIGN_IN_POLICY));
    // Its form has to say where it comes from.
    page.headers_mut().insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    page
}

fn setting(mut answer: Response, cookie: &str) -> Response {
    if let Ok(value) = HeaderValue::from_str(cookie) {
        answer.headers_mut().insert(header::SET_COOKIE, value);
    }
    answer
}

fn respond(status: u16, kind: &'static str, body: impl Into<Bytes>) -> Response {
    let mut answer = Response::new(body.into().into());
    *answer.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    for (name, value) in [
        (header::CONTENT_TYPE, kind),
        (header::CACHE_CONTROL, "no-store"),
        (header::CONTENT_SECURITY_POLICY, POLICY),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
    ] {
        answer.headers_mut().insert(name, HeaderValue::from_static(value));
    }
    answer
}

fn json<T: Serialize>(value: &T) -> Response {
    match serde_json::to_vec(value) {
        Ok(body) => respond(200, "application/json", body),
        Err(e) => refusal(500, &e.to_string()),
    }
}

fn refused(status: u16, refusal: &api::Refusal) -> Response {
    respond(status, "application/json", serde_json::to_vec(refusal).unwrap_or_default())
}

fn refusal(status: u16, message: &str) -> Response {
    refused(status, &api::Refusal { message: message.to_string(), ..Default::default() })
}

/// What somebody gets whose session ended, or never began.
fn signed_out() -> Response {
    let message = "You are signed out.".to_string();
    let mut answer = refused(401, &api::Refusal { message, signed_out: true, ..Default::default() });
    // The header that goes with this status. No browser asks for a password
    // of its own over it.
    answer.headers_mut().insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Session"));
    answer
}

fn reply<T: Serialize>(answer: Answer<T>) -> Response {
    match answer {
        Ok(value) => json(&value),
        Err(r) => refused(409, &r),
    }
}

/// Answers a request that carries a value.
fn with<T: DeserializeOwned>(body: &[u8], f: impl FnOnce(T) -> Response) -> Response {
    match serde_json::from_slice(body) {
        Ok(value) => f(value),
        Err(e) => refusal(400, &format!("not a request of this editor: {e}")),
    }
}

//! The local server: the front end's files, and the session as JSON.
//!
//! It listens on this machine only. Its address holds a key, made at each
//! start, which the front end sends back with each request, so that no other
//! page of the browser, and no other user who does not know it, reads or
//! writes the specification through it.

use crate::drawing::Drawings;
use crate::session::{Answer, Session};
use reqman_api as api;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::io::Read;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use tiny_http::{Header, Method, Request, Response, StatusCode};

/// The front end, built by this crate's build script.
const FILES: &[(&str, &str, &[u8])] = &[
    ("index.html", "text/html; charset=utf-8", include_bytes!("../../reqman-ui/index.html")),
    ("style.css", "text/css; charset=utf-8", include_bytes!("../../reqman-ui/assets/style.css")),
    ("icon.svg", "image/svg+xml", include_bytes!("../../reqman-ui/assets/icon.svg")),
    ("start.js", "text/javascript; charset=utf-8", include_bytes!("../../reqman-ui/assets/start.js")),
    ("codemirror.js", "text/javascript; charset=utf-8", include_bytes!("../../reqman-ui/assets/codemirror.js")),
    ("reqman_ui.js", "text/javascript; charset=utf-8", include_bytes!(concat!(env!("OUT_DIR"), "/ui/reqman_ui.js"))),
    ("reqman_ui_bg.wasm", "application/wasm", include_bytes!(concat!(env!("OUT_DIR"), "/ui/reqman_ui_bg.wasm"))),
];

/// Names a directory that holds these files, for work on the front end: the
/// server reads them there at each request, instead of its own.
const ELSEWHERE: &str = "REQMAN_UI_DIST";

/// What the page may load: its own files, the pictures that it makes of the
/// drawings, and nothing from elsewhere.
const POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; \
                      img-src 'self' data: blob:; connect-src 'self'; base-uri 'none'; form-action 'none'";

/// How many requests are answered at a time. The session answers one, and
/// some may wait for LaTeX.
const WORKERS: usize = 8;

/// More than any draft takes.
const LARGEST: u64 = 8 * 1024 * 1024;

pub struct Server {
    http: tiny_http::Server,
    session: Mutex<Session>,
    drawings: Drawings,
    key: String,
    port: u16,
    files: Option<PathBuf>,
}

impl Server {
    /// Listens on `port`, or on another one if that is taken.
    pub fn new(session: Session, port: u16) -> Result<Arc<Server>, String> {
        let listen = |port| tiny_http::Server::http(SocketAddr::from((Ipv4Addr::LOCALHOST, port)));
        let http = listen(port).or_else(|_| listen(0)).map_err(|e| format!("cannot listen on this machine: {e}"))?;
        let port = http.server_addr().to_ip().map(|a| a.port()).unwrap_or(port);
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).map_err(|e| format!("no random numbers: {e}"))?;
        Ok(Arc::new(Server {
            http,
            session: Mutex::new(session),
            drawings: Drawings::new(),
            key: bytes.iter().map(|b| format!("{b:02x}")).collect(),
            port,
            files: std::env::var_os(ELSEWHERE).map(PathBuf::from),
        }))
    }

    /// The address to open.
    pub fn address(&self) -> String {
        format!("http://127.0.0.1:{}/?key={}", self.port, self.key)
    }

    /// Answers requests until `stop`.
    pub fn run(self: &Arc<Server>) {
        // LaTeX takes longest over its first drawing, so it starts now.
        let server = self.clone();
        let ahead = std::thread::spawn(move || {
            let document = Some(server.session()).filter(|s| s.draws()).map(|s| s.drawn_in(None, ""));
            if let Some(document) = document {
                server.drawings.prepare(&document);
            }
        });
        let workers: Vec<_> = (0..WORKERS)
            .map(|_| {
                let server = self.clone();
                std::thread::spawn(move || {
                    while let Ok(request) = server.http.recv() {
                        server.answer(request);
                    }
                })
            })
            .collect();
        for w in workers.into_iter().chain([ahead]) {
            let _ = w.join();
        }
        self.drawings.clear();
    }

    pub fn stop(&self) {
        self.drawings.stop();
        for _ in 0..WORKERS {
            self.http.unblock();
        }
    }

    fn session(&self) -> MutexGuard<'_, Session> {
        // A request that failed half way wrote all its files or none.
        self.session.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn answer(&self, mut request: Request) {
        let path = request.url().split(['?', '#']).next().unwrap_or("/").to_string();
        let response = match path.strip_prefix("/api/") {
            Some(call) if self.knows_key(&request) => self.call(call, &mut request),
            Some(_) => {
                refusal(403, "This page is from an earlier run of the editor: open the address that it printed last.")
            }
            None if *request.method() != Method::Get => refusal(405, "only GET"),
            None => {
                let name = if path == "/" { "index.html" } else { &path[1..] };
                match FILES.iter().find(|(n, _, _)| *n == name) {
                    Some((_, kind, bytes)) => match &self.files {
                        Some(dir) => match std::fs::read(dir.join(name)) {
                            Ok(bytes) => respond(200, kind, bytes),
                            Err(e) => refusal(404, &format!("{name}: {e}")),
                        },
                        None => respond(200, kind, bytes.to_vec()),
                    },
                    None => refusal(404, "no such page"),
                }
            }
        };
        // A browser that went away needs no answer.
        let _ = request.respond(response);
    }

    fn knows_key(&self, request: &Request) -> bool {
        request.headers().iter().any(|h| h.field.equiv(api::HEADER) && h.value.as_str() == self.key)
    }

    fn call(&self, call: &str, request: &mut Request) -> Response<std::io::Cursor<Vec<u8>>> {
        let (name, rest) = call.split_once('/').unwrap_or((call, ""));
        match (request.method(), name) {
            (Method::Get, "spec") => {
                let mut s = self.session();
                if rest == "fresh" {
                    s.reload();
                } else {
                    s.refresh();
                }
                json(&s.spec())
            }
            (Method::Get, "revision") => {
                let mut s = self.session();
                s.refresh();
                json(&s.revision())
            }
            (Method::Get, "artifact") => reply(self.session().document(rest)),
            (Method::Get, "section") => reply(self.session().section(rest)),
            (Method::Post, "drawing") => with(request, |d: api::Draw| {
                // LaTeX takes its time, and the session is free meanwhile.
                let document = self.session().drawn_in(d.key.as_deref(), &d.source);
                Ok(self.drawings.draw(&document, &d.source))
            }),
            (Method::Post, "check") => with(request, |d: api::Draft| self.session().check(&d)),
            (Method::Post, "save") => with(request, |d: api::Save| self.session().save(&d)),
            (Method::Post, "delete") => with(request, |d: api::Delete| self.session().delete(&d)),
            (Method::Post, "undo") => reply(self.session().step_back(false)),
            (Method::Post, "redo") => reply(self.session().step_back(true)),
            _ => refusal(404, "no such request"),
        }
    }
}

fn respond(status: u16, kind: &str, body: Vec<u8>) -> Response<std::io::Cursor<Vec<u8>>> {
    let header = |name: &str, value: &str| Header::from_bytes(name, value).expect("a header of plain letters");
    Response::from_data(body)
        .with_status_code(StatusCode(status))
        .with_header(header("Content-Type", kind))
        .with_header(header("Cache-Control", "no-store"))
        .with_header(header("Content-Security-Policy", POLICY))
        .with_header(header("X-Content-Type-Options", "nosniff"))
        .with_header(header("Referrer-Policy", "no-referrer"))
}

fn json<T: Serialize>(value: &T) -> Response<std::io::Cursor<Vec<u8>>> {
    match serde_json::to_vec(value) {
        Ok(body) => respond(200, "application/json", body),
        Err(e) => refusal(500, &e.to_string()),
    }
}

fn refusal(status: u16, message: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let refusal = api::Refusal { message: message.to_string(), current: None };
    respond(status, "application/json", serde_json::to_vec(&refusal).unwrap_or_default())
}

fn reply<T: Serialize>(answer: Answer<T>) -> Response<std::io::Cursor<Vec<u8>>> {
    match answer {
        Ok(value) => json(&value),
        Err(r) => respond(409, "application/json", serde_json::to_vec(&r).unwrap_or_default()),
    }
}

/// Answers a request that carries a value.
fn with<T: DeserializeOwned, R: Serialize>(
    request: &mut Request,
    f: impl FnOnce(T) -> Answer<R>,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let mut body = Vec::new();
    if let Err(e) = request.as_reader().take(LARGEST).read_to_end(&mut body) {
        return refusal(400, &e.to_string());
    }
    match serde_json::from_slice(&body) {
        Ok(value) => reply(f(value)),
        Err(e) => refusal(400, &format!("not a request of this editor: {e}")),
    }
}

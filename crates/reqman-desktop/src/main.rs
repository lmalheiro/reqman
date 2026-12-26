//! reqman's desktop client: a specification in a window of its own, whose
//! web view shows the editor's page (ADR-ARCH.CLIENTS-01). The client serves
//! the page itself, on the loopback interface and with a key, as the editor
//! does; no web browser runs for it (REQ-ARCH.OWNWINDOW-01). From the page's
//! menu of the project, it shows another specification in the same window
//! (ADR-EDIT.SWITCH-02). While none is open, the window shows a page of the
//! client's own, where the user chooses one (ADR-EDIT.WELCOME-01).

// On Windows, no console opens beside the window.
#![cfg_attr(windows, windows_subsystem = "windows")]

// IMP-DESKTOP.WINDOW-01: satisfy FDS-ARCH.WINDOW-02 partial: steps 2 to 8 and the failures; the entries of step 1 in the system's menus come with the packages

mod recent;
mod welcome;

use clap::Parser;
use recent::List;
use reqman_api::{Ask, Desktop};
use reqman_editor::server::Server;
use reqman_editor::session::{Session, holds_none, place};
use reqman_editor::start::{Repository, start};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder};
use tao::platform::run_return::EventLoopExtRunReturn;
use tao::window::{Window, WindowBuilder};
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder};

#[derive(Parser)]
#[command(name = "reqman-desktop", version, about = "Opens a specification in a window of its own")]
struct Args {
    /// The specification's main file, or a directory where one is found, or
    /// else started. Without it, the window offers to open or to start one.
    path: Option<PathBuf>,
}

/// What shows the page, named where the system lacks it.
const WEB_VIEW: &str = if cfg!(windows) {
    "Microsoft Edge WebView2"
} else if cfg!(target_os = "macos") {
    "WKWebView"
} else {
    "WebKitGTK 4.1"
};

fn main() {
    let args = Args::parse();
    // The event loop comes first: on Linux it starts GTK, which the dialogs
    // take from it. It carries what the page asks of the client.
    let mut event_loop = EventLoopBuilder::<Ask>::with_user_event().build();
    let session = args.path.and_then(|p| attempt(Wish::Open(p), None));
    let mut recent = List::load(List::file());
    if let Err(e) = show(&mut event_loop, session, &mut recent) {
        dialogs::tell(&e, None);
        std::process::exit(1);
    }
}

/// What the user asks for.
enum Wish {
    /// A specification, by its main file or by a directory where it is found.
    Open(PathBuf),
    /// A new specification, in this directory.
    Start(PathBuf),
}

// IMP-DESKTOP.NEWSPEC-01: satisfy FDS-EDIT.NEWSPEC-04 partial: steps 1 and 7 in the desktop client, and its failures
/// The specification that a wish leads to, after what the user answers on the
/// way, in dialogs over the window if there is one yet. None where the user
/// goes no further, or where a dialog said why it failed.
fn attempt(wish: Wish, over: Option<&Window>) -> Option<Session> {
    let p = match wish {
        Wish::Open(p) if holds_none(&p) => {
            let offer = format!("{} holds no specification.\n\nStart a new one there?", p.display());
            return if dialogs::ask(&offer, over) { attempt(Wish::Start(p), over) } else { None };
        }
        Wish::Open(p) => p,
        Wish::Start(dir) => match start(&dir) {
            Ok(started) => {
                if let Repository::Failed(why) = &started.repository {
                    let half = format!("The specification is written, but Git made no repository for it: {why}");
                    dialogs::tell(&half, over);
                }
                started.main
            }
            Err(e) => {
                dialogs::tell(&format!("No specification was started.\n\n{e}"), over);
                return dialogs::folder(over).and_then(|d| attempt(Wish::Start(d), over));
            }
        },
    };
    match place(Some(&p)).and_then(|(start, main)| Session::open(&start, main.as_deref())) {
        Ok(session) => Some(session),
        Err(e) => {
            let path = p.display().to_string();
            // Most errors name the path themselves.
            let which = if e.contains(&path) { "The specification" } else { &path };
            dialogs::tell(&format!("{which} cannot be opened.\n\n{e}"), over);
            None
        }
    }
}

/// The page of a specification, as it is served.
struct Served {
    server: Arc<Server>,
    running: JoinHandle<Result<(), String>>,
    /// Its main file, as the list of those opened last names it.
    main: PathBuf,
}

impl Served {
    /// Stops serving the page, and says whether the server failed.
    fn end(self) -> Result<(), String> {
        self.server.stop();
        self.running.join().unwrap_or(Ok(()))
    }
}

/// What the window shows, as the handlers of the web view need to know it.
#[derive(Default)]
struct Stage {
    /// Where the page on display is served: the only page that the client
    /// takes requests from, and that stays in the window. None between two.
    origin: String,
    /// Where each page so far was served. The web view's history leads back to
    /// those that are gone, and neither the window nor a browser follows it.
    seen: Vec<String>,
    /// What the welcome page offers.
    offered: Desktop,
    /// Whether the client is still at what a page asked last.
    busy: bool,
}

impl Stage {
    /// Puts the page that is served at `origin` on display.
    fn show(&mut self, origin: &str) {
        self.origin = origin.to_string();
        if !self.seen.contains(&self.origin) {
            self.seen.push(self.origin.clone());
        }
    }

    /// Whether an address is that of a page that the window shows, or showed.
    fn has_seen(&self, url: &str) -> bool {
        self.seen.iter().any(|origin| from_page(origin, url))
    }

    /// Whether the client takes a request from the page at `url`: only from
    /// the one on display, and one at a time. The second click of an impatient
    /// user would open its dialog once they have answered the first.
    fn takes(&mut self, url: &str) -> bool {
        let takes = !self.busy && from_page(&self.origin, url);
        self.busy |= takes;
        takes
    }
}

/// The window and its web view, which show one specification after another,
/// and the welcome page while none is open.
struct Shell {
    // The web view goes before its window.
    webview: WebView,
    window: Window,
    stage: Arc<Mutex<Stage>>,
}

impl Shell {
    // IMP-DESKTOP.WELCOME-02: satisfy FDS-EDIT.WELCOME-01 partial: steps 1 and 4, the failures, and the invariants on what the client takes from the page; welcome.rs makes the page
    /// Shows the welcome page, where the user chooses a specification.
    fn welcome(&self, recent: &List) {
        {
            let mut stage = lock(&self.stage);
            stage.offered = recent.offered(None);
            stage.show(welcome::ORIGIN);
        }
        self.window.set_title("reqman");
        let _ = self.webview.load_url(&format!("{}/", welcome::ORIGIN));
    }

    // IMP-DESKTOP.SWITCH-01: satisfy FDS-EDIT.SWITCH-02 partial: steps 1 and 4 to 6, and the failures, in the desktop client
    /// Serves a specification, and loads its page.
    fn serve(&self, mut session: Session, recent: &mut List) -> Result<Served, String> {
        let main = session.main_path();
        let title = session.title().to_string();
        recent.remember(&main, &title);
        session.in_window(recent.offered(Some(&main)));
        let server = Server::new(session, port_of(&main))?;
        let serving = server.clone();
        let running = std::thread::spawn(move || serving.run());
        lock(&self.stage).show(&server.local());
        self.window.set_title(&format!("{title} — reqman"));
        let served = Served { server, running, main };
        match self.webview.load_url(&served.server.address()) {
            Ok(()) => Ok(served),
            Err(e) => {
                let _ = self.blank(served);
                Err(format!("The window loads no page: {e}"))
            }
        }
    }

    /// Stops serving a specification, and shows an empty page meanwhile.
    fn blank(&self, served: Served) -> Result<(), String> {
        lock(&self.stage).origin.clear();
        let _ = self.webview.load_url("about:blank");
        self.window.set_title("reqman");
        served.end()
    }

    /// Shows `session` in place of what the window shows. Where it cannot be
    /// served, a dialog says why, and the user chooses again.
    fn turn(&self, served: &mut Option<Served>, session: Session, recent: &mut List) {
        // The same specification takes the same port again: the server that
        // holds it stops first.
        if let Some(old) = served.take() {
            let _ = self.blank(old);
        }
        match self.serve(session, recent) {
            Ok(s) => *served = Some(s),
            Err(e) => {
                dialogs::tell(&e, Some(&self.window));
                self.welcome(recent);
            }
        }
    }

    /// Does what the page on display asked.
    fn answer(&self, served: &mut Option<Served>, ask: Ask, recent: &mut List) {
        let over = Some(&self.window);
        let session = match ask {
            Ask::Open => dialogs::pick(over).and_then(|p| attempt(Wish::Open(p), over)),
            Ask::Start => dialogs::folder(over).and_then(|d| attempt(Wish::Start(d), over)),
            Ask::Recent(path) => {
                let session = attempt(Wish::Open(PathBuf::from(&path)), over);
                if session.is_none() {
                    // The dialog said why: the page loads again without it.
                    recent.forget(&path);
                    match served {
                        Some(s) => {
                            s.server.in_window(recent.offered(Some(&s.main)));
                            let _ = self.webview.reload();
                        }
                        None => self.welcome(recent),
                    }
                }
                session
            }
            Ask::Close => {
                if let Some(old) = served.take() {
                    let _ = self.blank(old);
                }
                self.welcome(recent);
                None
            }
        };
        if let Some(session) = session {
            self.turn(served, session, recent);
        }
    }
}

fn lock(stage: &Mutex<Stage>) -> MutexGuard<'_, Stage> {
    stage.lock().unwrap_or_else(|e| e.into_inner())
}

/// Shows the specification, or else the welcome page, then what the user turns
/// to, until the window closes.
fn show(event_loop: &mut EventLoop<Ask>, session: Option<Session>, recent: &mut List) -> Result<(), String> {
    let window = WindowBuilder::new()
        .with_title("reqman")
        .with_inner_size(LogicalSize::new(1400.0, 900.0))
        .with_min_inner_size(LogicalSize::new(400.0, 320.0))
        .build(event_loop)
        .map_err(|e| format!("The system opens no window: {e}"))?;
    let stage = Arc::new(Mutex::new(Stage::default()));
    let data = dirs::data_local_dir().map(|d| d.join("reqman").join("webview"));
    let mut context = WebContext::new(data);
    let proxy = event_loop.create_proxy();
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_url("about:blank")
        .with_clipboard(true)
        .with_custom_protocol(welcome::SCHEME.to_string(), {
            let stage = stage.clone();
            move |_, request| welcome::answer(request.uri().path(), &lock(&stage).offered)
        })
        // What the page asks of the client, from the page alone.
        .with_ipc_handler({
            let stage = stage.clone();
            move |request| {
                let ask = serde_json::from_str::<Ask>(request.body()).ok();
                if let Some(ask) = ask.filter(|_| lock(&stage).takes(&request.uri().to_string())) {
                    let _ = proxy.send_event(ask);
                }
            }
        })
        .with_navigation_handler({
            let stage = stage.clone();
            move |url| {
                let (stays, seen) = {
                    let stage = lock(&stage);
                    (own(&stage.origin, &url), stage.has_seen(&url))
                };
                stays || (!seen && outside(&url))
            }
        })
        .with_new_window_req_handler(|url, _| {
            outside(&url);
            NewWindowResponse::Deny
        })
        // The web view puts what the page saves among the user's downloads,
        // without overwriting a file there.
        .with_download_started_handler({
            let stage = stage.clone();
            move |url, _| own(&lock(&stage).origin, &url)
        })
        .with_download_completed_handler(|_, path, done| {
            if let (true, Some(path)) = (done, path) {
                open(&path);
            }
        });
    #[cfg(target_os = "linux")]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let room = window.default_vbox().ok_or("The window has no room for a web view.")?;
        builder.build_gtk(room)
    };
    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window);
    let webview = webview.map_err(|e| format!("The window needs {WEB_VIEW}, which the system refused: {e}"))?;
    let shell = Shell { webview, window, stage };
    let mut served = None;
    match session {
        Some(session) => shell.turn(&mut served, session, recent),
        None => shell.welcome(recent),
    }
    event_loop.run_return(|event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *flow = ControlFlow::Exit,
            Event::UserEvent(ask) => {
                shell.answer(&mut served, ask, recent);
                lock(&shell.stage).busy = false;
            }
            _ => {}
        }
    });
    let ended = served.map_or(Ok(()), Served::end);
    drop(shell);
    ended
}

/// The port of a specification: the same from one start to the next, so that
/// the page's origin is, and with it what the page keeps in the web view's
/// storage (ADR-EDIT.KEEP-01). Outside the ports that systems hand out.
fn port_of(main: &Path) -> u16 {
    // FNV-1a, which no release of Rust changes.
    let hash = main
        .to_string_lossy()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    20000 + (hash % 10000) as u16
}

/// Whether an address is that of the page on display.
fn from_page(origin: &str, url: &str) -> bool {
    !origin.is_empty() && url.strip_prefix(origin).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Whether an address may show in the window: the page's own, a file that the
/// page made of what its server sent, or the empty page between two.
fn own(origin: &str, url: &str) -> bool {
    url == "about:blank" || from_page(origin, url.strip_prefix("blob:").unwrap_or(url))
}

/// Opens a link to the web, or to a mail address, in the system's application
/// for it, and nothing else. Says that the page stays as it is.
fn outside(url: &str) -> bool {
    if ["https://", "http://", "mailto:"].iter().any(|scheme| url.starts_with(scheme)) {
        open(OsStr::new(url));
    }
    false
}

/// Opens a file or an address in the system's application for it.
fn open(target: &(impl AsRef<OsStr> + ?Sized)) {
    let mut command = if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    let started = command.arg(target).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    // It ends by itself; nothing of it is left behind.
    if let Ok(mut child) = started {
        std::thread::spawn(move || child.wait());
    }
}

/// The dialogs of the system, each over the window if there is one yet, which
/// then takes nothing until the user has answered.
#[cfg(target_os = "linux")]
mod dialogs {
    use gtk::prelude::*;
    use std::path::PathBuf;
    use tao::platform::unix::WindowExtUnix;
    use tao::window::Window;

    /// The main file of a specification, as the user chooses it.
    pub fn pick(over: Option<&Window>) -> Option<PathBuf> {
        let dialog = gtk::FileChooserNative::new(
            Some("Open a specification: its main LaTeX file"),
            over.map(Window::gtk_window),
            gtk::FileChooserAction::Open,
            Some("Open"),
            Some("Cancel"),
        );
        let filter = gtk::FileFilter::new();
        filter.set_name(Some("LaTeX"));
        filter.add_pattern("*.tex");
        dialog.add_filter(filter);
        chosen(&dialog)
    }

    /// A directory, as the user chooses it, for a new specification.
    pub fn folder(over: Option<&Window>) -> Option<PathBuf> {
        let dialog = gtk::FileChooserNative::new(
            Some("Choose the directory of the new specification"),
            over.map(Window::gtk_window),
            gtk::FileChooserAction::SelectFolder,
            Some("Start"),
            Some("Cancel"),
        );
        dialog.set_create_folders(true);
        chosen(&dialog)
    }

    fn chosen(dialog: &gtk::FileChooserNative) -> Option<PathBuf> {
        dialog.set_modal(true);
        let chosen = if dialog.run() == gtk::ResponseType::Accept { dialog.filename() } else { None };
        dialog.destroy();
        settle();
        chosen
    }

    pub fn tell(message: &str, over: Option<&Window>) {
        say(message, over, gtk::MessageType::Error, gtk::ButtonsType::Ok);
    }

    /// Whether the user answers yes.
    pub fn ask(question: &str, over: Option<&Window>) -> bool {
        say(question, over, gtk::MessageType::Question, gtk::ButtonsType::YesNo) == gtk::ResponseType::Yes
    }

    fn say(text: &str, over: Option<&Window>, kind: gtk::MessageType, buttons: gtk::ButtonsType) -> gtk::ResponseType {
        let over = over.map(Window::gtk_window);
        let dialog = gtk::MessageDialog::new(over, gtk::DialogFlags::MODAL, kind, buttons, text);
        dialog.set_title("reqman");
        let answer = dialog.run();
        dialog.close();
        settle();
        answer
    }

    /// Lets GTK take a closed dialog off the screen.
    fn settle() {
        while gtk::events_pending() {
            gtk::main_iteration();
        }
    }
}

/// The dialogs of the system, each over the window if there is one yet, which
/// then takes nothing until the user has answered.
#[cfg(not(target_os = "linux"))]
mod dialogs {
    use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
    use std::path::PathBuf;
    use tao::window::Window;

    /// The main file of a specification, as the user chooses it.
    pub fn pick(over: Option<&Window>) -> Option<PathBuf> {
        files(over).set_title("Open a specification: its main LaTeX file").add_filter("LaTeX", &["tex"]).pick_file()
    }

    /// A directory, as the user chooses it, for a new specification.
    pub fn folder(over: Option<&Window>) -> Option<PathBuf> {
        files(over).set_title("Choose the directory of the new specification").pick_folder()
    }

    fn files(over: Option<&Window>) -> FileDialog {
        let dialog = FileDialog::new();
        match over {
            Some(window) => dialog.set_parent(window),
            None => dialog,
        }
    }

    pub fn tell(message: &str, over: Option<&Window>) {
        say(message, over, MessageLevel::Error, MessageButtons::Ok);
    }

    /// Whether the user answers yes.
    pub fn ask(question: &str, over: Option<&Window>) -> bool {
        say(question, over, MessageLevel::Info, MessageButtons::YesNo) == MessageDialogResult::Yes
    }

    fn say(text: &str, over: Option<&Window>, level: MessageLevel, buttons: MessageButtons) -> MessageDialogResult {
        let dialog =
            MessageDialog::new().set_level(level).set_title("reqman").set_description(text).set_buttons(buttons);
        match over {
            Some(window) => dialog.set_parent(window).show(),
            None => dialog.show(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // IMP-TEST.WINDOW-01: satisfy TC-ARCH.WINDOW-02 partial: the port of step 3 and the addresses of step 5, without a window
    #[test]
    fn a_specification_keeps_its_port() {
        let a = port_of(Path::new("/home/someone/spec/doc/main.tex"));
        assert_eq!(a, port_of(Path::new("/home/someone/spec/doc/main.tex")));
        assert!((20000..30000).contains(&a));
        assert_ne!(a, port_of(Path::new("/home/someone/other/doc/main.tex")));
    }

    #[test]
    fn only_the_page_stays_in_the_window() {
        let origin = "http://127.0.0.1:2000";
        assert!(own(origin, "http://127.0.0.1:2000/?key=abc"));
        assert!(own(origin, "http://127.0.0.1:2000"));
        assert!(own(origin, "blob:http://127.0.0.1:2000/5f0c"));
        assert!(!own(origin, "http://127.0.0.1:20001/"));
        assert!(!own(origin, "https://example.org/"));
        assert!(!own(origin, "file:///home/someone/notes.txt"));
        // Between two specifications, the window shows an empty page.
        assert!(own("", "about:blank"));
        assert!(!own("", "http://127.0.0.1:2000/"));
    }

    // IMP-TEST.WELCOME-01: satisfy TC-EDIT.WELCOME-01 partial: steps 4 and 7, where the web view's history may lead, and a choice pressed twice, without a window
    #[test]
    fn the_history_leads_back_to_no_page_that_is_gone() {
        let (welcome, spec) = (format!("{}/", welcome::ORIGIN), "http://127.0.0.1:2000/?key=abc");
        let mut stage = Stage::default();
        stage.show(welcome::ORIGIN);
        assert!(own(&stage.origin, &welcome));
        // The specification that the user opened from there: back is no way out.
        stage.show("http://127.0.0.1:2000");
        assert!(own(&stage.origin, spec) && !own(&stage.origin, &welcome) && stage.has_seen(&welcome));
        // And closed again.
        stage.show(welcome::ORIGIN);
        assert!(own(&stage.origin, &welcome) && !own(&stage.origin, spec) && stage.has_seen(spec));
        assert_eq!(stage.seen.len(), 2);
        // A link to anywhere else opens outside.
        assert!(!stage.has_seen("https://example.org/") && !stage.has_seen("http://127.0.0.1:20001/"));
    }

    #[test]
    fn a_page_asks_one_thing_at_a_time() {
        let welcome = format!("{}/", welcome::ORIGIN);
        let mut stage = Stage::default();
        assert!(!stage.takes(&welcome));
        stage.show(welcome::ORIGIN);
        assert!(!stage.takes("http://127.0.0.1:2000/") && !stage.takes("https://example.org/"));
        assert!(stage.takes(&welcome));
        // Pressed again before the dialog came.
        assert!(!stage.takes(&welcome));
        // The client is done with the first.
        stage.busy = false;
        assert!(stage.takes(&welcome));
    }

    // IMP-TEST.SWITCH-01: satisfy TC-EDIT.SWITCH-02 partial: step 7, what the client takes from a page, without a window
    #[test]
    fn only_the_page_on_display_asks_the_client() {
        let origin = "http://127.0.0.1:2000";
        assert!(from_page(origin, "http://127.0.0.1:2000/?key=abc#/DES-POWER.CELL"));
        assert!(!from_page(origin, "http://127.0.0.1:20001/?key=abc"));
        assert!(!from_page(origin, "about:blank"));
        assert!(!from_page(origin, "https://example.org/"));
        // Nothing asks while no page is on display.
        assert!(!from_page("", "http://127.0.0.1:2000/"));
        // What the page sends, as it sends it.
        let asks = [Ask::Start, Ask::Open, Ask::Recent("/specs/a/docs/a.tex".into()), Ask::Close];
        for ask in asks {
            let sent = serde_json::to_string(&ask).unwrap();
            assert_eq!(serde_json::from_str::<Ask>(&sent).unwrap(), ask);
        }
        assert_eq!(serde_json::to_string(&Ask::Close).unwrap(), r#""close""#);
        assert!(serde_json::from_str::<Ask>(r#""delete""#).is_err());
    }
}

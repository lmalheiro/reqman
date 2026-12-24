//! reqman's desktop client: a specification in a window of its own, whose
//! web view shows the editor's page (ADR-ARCH.CLIENTS-01). The client serves
//! the page itself, on the loopback interface and with a key, as the editor
//! does; no web browser runs for it (REQ-ARCH.OWNWINDOW-01).

// On Windows, no console opens beside the window.
#![cfg_attr(windows, windows_subsystem = "windows")]

// IMP-DESKTOP.WINDOW-01: satisfy FDS-ARCH.WINDOW-01 partial: steps 2 to 7 and the failures; the entries of step 1 in the system's menus come with the packages

use clap::Parser;
use reqman_editor::server::Server;
use reqman_editor::session::{Session, holds_none};
use reqman_editor::start::{Repository, start};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::platform::run_return::EventLoopExtRunReturn;
use tao::window::WindowBuilder;
use wry::{NewWindowResponse, WebContext, WebViewBuilder};

#[derive(Parser)]
#[command(name = "reqman-desktop", version, about = "Opens a specification in a window of its own")]
struct Args {
    /// The specification's main file, or a directory where one is found, or
    /// else started. Without it, a dialog asks for the main file.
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
    // take from it.
    let mut event_loop = EventLoop::new();
    let Some(session) = choose(args.path) else { return };
    if let Err(e) = show(&mut event_loop, session) {
        dialogs::tell(&e);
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

/// What the client asks a user who chooses no main file.
const ANEW: &str = "Start a new specification?\n\nreqman writes its files, without artifacts, in a directory that you \
                    choose next, and opens it.";

// IMP-DESKTOP.NEWSPEC-01: satisfy FDS-EDIT.NEWSPEC-01 partial: steps 1 and 6 in the desktop client, and its failures
/// The specification to open: the one named, or else one that the user
/// chooses, or starts. Where it can be neither opened nor started, the user
/// reads why and chooses again, or chooses none.
fn choose(path: Option<PathBuf>) -> Option<Session> {
    let mut next = path.map(Wish::Open);
    loop {
        let wish = match next.take() {
            Some(Wish::Open(p)) if holds_none(&p) => {
                if !dialogs::ask(&format!("{} holds no specification.\n\nStart a new one there?", p.display())) {
                    continue;
                }
                Wish::Start(p)
            }
            Some(wish) => wish,
            None => match dialogs::pick() {
                Some(p) => Wish::Open(p),
                None if dialogs::ask(ANEW) => match dialogs::folder() {
                    Some(dir) => Wish::Start(dir),
                    None => continue,
                },
                None => return None,
            },
        };
        let p = match wish {
            Wish::Open(p) => p,
            Wish::Start(dir) => match start(&dir) {
                Ok(started) => {
                    if let Repository::Failed(why) = &started.repository {
                        dialogs::tell(&format!(
                            "The specification is written, but Git made no repository for it: {why}"
                        ));
                    }
                    started.main
                }
                Err(e) => {
                    dialogs::tell(&format!("No specification was started in {}: {e}", dir.display()));
                    next = dialogs::folder().map(Wish::Start);
                    continue;
                }
            },
        };
        let (from, main) = if p.is_dir() { (p.as_path(), None) } else { (Path::new("."), Some(p.as_path())) };
        match Session::open(from, main) {
            Ok(session) => return Some(session),
            Err(e) => dialogs::tell(&format!("{} cannot be opened: {e}", p.display())),
        }
    }
}

/// Serves the page and shows it until the user closes the window.
fn show(event_loop: &mut EventLoop<()>, session: Session) -> Result<(), String> {
    let title = format!("{} — reqman", session.title());
    let port = port_of(&session.root().join(session.main()));
    let server = Server::new(session, port)?;
    let serving = server.clone();
    let served = std::thread::spawn(move || serving.run());
    let shown = window(event_loop, &server, &title);
    server.stop();
    match served.join() {
        Ok(Err(e)) if shown.is_ok() => Err(e),
        _ => shown,
    }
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

fn window(event_loop: &mut EventLoop<()>, server: &Arc<Server>, title: &str) -> Result<(), String> {
    let window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(1400.0, 900.0))
        .with_min_inner_size(LogicalSize::new(400.0, 320.0))
        .build(event_loop)
        .map_err(|e| format!("The system opens no window: {e}"))?;
    let origin = server.local();
    let ours = move |url: &str| own(&origin, url);
    let data = dirs::data_local_dir().map(|d| d.join("reqman").join("webview"));
    let mut context = WebContext::new(data);
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(server.address())
        .with_clipboard(true)
        .with_navigation_handler({
            let ours = ours.clone();
            move |url| ours(&url) || outside(&url)
        })
        .with_new_window_req_handler(|url, _| {
            outside(&url);
            NewWindowResponse::Deny
        })
        // The web view puts what the page saves among the user's downloads,
        // without overwriting a file there.
        .with_download_started_handler(move |url, _| ours(&url))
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
    event_loop.run_return(|event, _, flow| {
        *flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *flow = ControlFlow::Exit;
        }
    });
    drop(webview);
    drop(window);
    Ok(())
}

/// Whether an address is the page's own, or a file that the page made of
/// what its server sent.
fn own(origin: &str, url: &str) -> bool {
    let url = url.strip_prefix("blob:").unwrap_or(url);
    url == "about:blank" || url.strip_prefix(origin).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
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

#[cfg(target_os = "linux")]
mod dialogs {
    use gtk::prelude::*;
    use std::path::PathBuf;

    /// The main file of a specification, as the user chooses it.
    pub fn pick() -> Option<PathBuf> {
        let dialog = gtk::FileChooserNative::new(
            Some("Open a specification: its main LaTeX file"),
            None::<&gtk::Window>,
            gtk::FileChooserAction::Open,
            Some("Open"),
            Some("Cancel"),
        );
        let filter = gtk::FileFilter::new();
        filter.set_name(Some("LaTeX"));
        filter.add_pattern("*.tex");
        dialog.add_filter(filter);
        let chosen = if dialog.run() == gtk::ResponseType::Accept { dialog.filename() } else { None };
        dialog.destroy();
        settle();
        chosen
    }

    /// A directory, as the user chooses it, for a new specification.
    pub fn folder() -> Option<PathBuf> {
        let dialog = gtk::FileChooserNative::new(
            Some("Choose the directory of the new specification"),
            None::<&gtk::Window>,
            gtk::FileChooserAction::SelectFolder,
            Some("Start"),
            Some("Cancel"),
        );
        dialog.set_create_folders(true);
        let chosen = if dialog.run() == gtk::ResponseType::Accept { dialog.filename() } else { None };
        dialog.destroy();
        settle();
        chosen
    }

    pub fn tell(message: &str) {
        let dialog = gtk::MessageDialog::new(
            None::<&gtk::Window>,
            gtk::DialogFlags::MODAL,
            gtk::MessageType::Error,
            gtk::ButtonsType::Ok,
            message,
        );
        dialog.set_title("reqman");
        dialog.run();
        dialog.close();
        settle();
    }

    /// Whether the user answers yes.
    pub fn ask(question: &str) -> bool {
        let dialog = gtk::MessageDialog::new(
            None::<&gtk::Window>,
            gtk::DialogFlags::MODAL,
            gtk::MessageType::Question,
            gtk::ButtonsType::YesNo,
            question,
        );
        dialog.set_title("reqman");
        let yes = dialog.run() == gtk::ResponseType::Yes;
        dialog.close();
        settle();
        yes
    }

    /// Lets GTK take a closed dialog off the screen.
    fn settle() {
        while gtk::events_pending() {
            gtk::main_iteration();
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod dialogs {
    use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
    use std::path::PathBuf;

    /// The main file of a specification, as the user chooses it.
    pub fn pick() -> Option<PathBuf> {
        FileDialog::new()
            .set_title("Open a specification: its main LaTeX file")
            .add_filter("LaTeX", &["tex"])
            .pick_file()
    }

    /// A directory, as the user chooses it, for a new specification.
    pub fn folder() -> Option<PathBuf> {
        FileDialog::new().set_title("Choose the directory of the new specification").pick_folder()
    }

    pub fn tell(message: &str) {
        MessageDialog::new()
            .set_level(MessageLevel::Error)
            .set_title("reqman")
            .set_description(message)
            .set_buttons(MessageButtons::Ok)
            .show();
    }

    /// Whether the user answers yes.
    pub fn ask(question: &str) -> bool {
        let answer = MessageDialog::new()
            .set_level(MessageLevel::Info)
            .set_title("reqman")
            .set_description(question)
            .set_buttons(MessageButtons::YesNo)
            .show();
        answer == MessageDialogResult::Yes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // IMP-TEST.WINDOW-01: satisfy TC-ARCH.WINDOW-01 partial: the port of step 3 and the addresses of step 5, without a window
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
    }
}

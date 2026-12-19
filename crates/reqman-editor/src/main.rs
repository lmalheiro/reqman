//! `reqman-editor`: opens the editor of a specification.

use clap::Parser;
use reqman_editor::server::Server;
use reqman_editor::session::Session;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

/// Edits a specification written with reqman.sty, in a window: forms and
/// text for each artifact, beside a graph to move through them.
#[derive(Parser)]
#[command(name = "reqman-editor", version)]
struct Args {
    /// The specification's main LaTeX file, or a directory of its repository,
    /// of this project or any other. By default, the specification around the
    /// current directory.
    path: Option<PathBuf>,
    /// The port of the local server that the window talks to.
    #[arg(long, default_value_t = 7313)]
    port: u16,
    /// Print the address, and open no window.
    #[arg(long)]
    no_browser: bool,
}

fn main() -> ExitCode {
    match run(&Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("reqman-editor: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), String> {
    let here = Path::new(".");
    let session = match &args.path {
        Some(p) if p.is_dir() => Session::open(p, None)?,
        Some(p) => Session::open(here, Some(p))?,
        None => Session::open(here, None)?,
    };
    println!("{}\n{}", session.title(), session.root().join(session.main()).display());
    if !session.others().is_empty() {
        println!("\nThere are more specifications here. To open another, name its main file:");
        session.others().iter().for_each(|o| println!("{}", o.display()));
    }
    let server = Server::new(session, args.port)?;
    let address = server.address();
    println!("\nThe editor is at {address}\nIt runs until you stop this program, with Ctrl+C.");
    if !args.no_browser
        && let Err(e) = open(&address)
    {
        println!("No browser opened ({e}): open the address yourself.");
    }
    // The server ends by itself, so that nothing of it stays behind. If
    // something keeps it, the program ends all the same.
    let stopped = server.clone();
    ctrlc::set_handler(move || {
        stopped.stop();
        std::thread::sleep(Duration::from_secs(3));
        std::process::exit(1);
    })
    .map_err(|e| format!("cannot wait for Ctrl+C: {e}"))?;
    server.run();
    Ok(())
}

/// Opens an address in the user's browser.
fn open(address: &str) -> std::io::Result<()> {
    let mut command = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        Command::new("xdg-open")
    };
    command.arg(address).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(drop)
}

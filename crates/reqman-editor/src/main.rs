//! `reqman-editor`: opens the editor of a specification.

use clap::{Parser, Subcommand};
use reqman_editor::access::{Access, Address, Permission, Role, Users, named};
use reqman_editor::server::Server;
use reqman_editor::session::{Session, holds_none, main_file};
use reqman_editor::start::{self, Repository};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, SystemTime};

/// Edits a specification written with reqman.sty, in a window: forms and
/// text for each artifact, beside a graph to move through them.
#[derive(Parser)]
#[command(name = "reqman-editor", version, args_conflicts_with_subcommands = true)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,
    #[command(flatten)]
    open: Open,
}

#[derive(clap::Args)]
struct Open {
    /// The specification's main LaTeX file, or a directory of its repository,
    /// of this project or any other. By default, the specification around the
    /// current directory.
    path: Option<PathBuf>,
    #[command(flatten)]
    serve: Serve,
}

/// How the editor is served.
#[derive(clap::Args)]
struct Serve {
    /// The port of the local server that the window talks to.
    #[arg(long, default_value_t = 7313)]
    port: u16,
    /// Print the address, and open no window.
    #[arg(long)]
    no_browser: bool,
    /// Share the editor with the people that `reqman-editor users` lists, who
    /// sign in at this address, such as https://reqman.example.org.
    ///
    /// The program itself still listens on this machine only. A proxy or a
    /// tunnel of yours answers at the address, over TLS, and hands the
    /// requests on to the port, with their Host header as it came.
    #[arg(long, value_name = "ADDRESS", value_parser = Address::parse)]
    share: Option<Address>,
    /// How many hours a session of a shared editor lasts that nobody uses.
    #[arg(long, value_name = "HOURS", default_value_t = 12, value_parser = clap::value_parser!(u32).range(1..=720))]
    idle_hours: u32,
}

#[derive(Subcommand)]
enum Commands {
    /// Starts a specification in a directory, and opens it: its LaTeX files in
    /// the directory's `docs`, from the template of this release, and a Git
    /// repository whose first commit holds them, where the directory lies in
    /// none. Overwrites no file.
    New {
        /// The directory, made if it is missing. By default, the current one.
        dir: Option<PathBuf>,
        #[command(flatten)]
        serve: Serve,
    },
    /// Lists who may sign in to a shared editor of the specification, or
    /// changes that. A change counts at once, also where somebody is signed in.
    Users {
        #[command(subcommand)]
        change: Option<Change>,
        /// The specification, as for the editor itself.
        #[arg(long, global = true, value_name = "PATH")]
        path: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum Change {
    /// Lets somebody sign in, and prints the password that reqman draws.
    Add { name: String, role: Role },
    /// Gives somebody another role.
    Role { name: String, role: Role },
    /// Draws a new password for somebody. The old one, and whoever is signed
    /// in with it, stops working.
    Password { name: String },
    /// Lets somebody sign in no more.
    Remove { name: String },
}

fn main() -> ExitCode {
    let args = Args::parse();
    let done = match &args.command {
        Some(Commands::New { dir, serve }) => new(dir.as_deref(), serve),
        Some(Commands::Users { change, path }) => users(path.as_deref(), change.as_ref()),
        None => open(&args.open),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("reqman-editor: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Where to look for a specification, and its main file if that is named.
fn place(path: Option<&Path>) -> (&Path, Option<&Path>) {
    let here = Path::new(".");
    match path {
        Some(p) if p.is_dir() => (p, None),
        main => (here, main),
    }
}

fn users(path: Option<&Path>, change: Option<&Change>) -> Result<(), String> {
    let (start, main) = place(path);
    let specification = main_file(start, main)?;
    println!("{}\n", specification.display());
    let users = Users::of(specification)?;
    let hand_over = |name: &str, password: String| -> Result<(), String> {
        let name = named(name)?;
        println!("{name} signs in with this password, which is shown only now:\n\n    {password}\n");
        println!("Hand it over in private. If it gets into other hands, draw a new one.");
        Ok(())
    };
    match change {
        None => {
            let list = users.list()?;
            if list.is_empty() {
                println!("Nobody may sign in. Add somebody with `reqman-editor users add NAME ROLE`.");
            }
            for u in &list {
                let does = if u.role.may(Permission::Write) { "reads and edits" } else { "reads" };
                println!("{:<20} {:<8} {does}", u.name, u.role.name());
            }
        }
        Some(Change::Add { name, role }) => hand_over(name, users.add(name, *role)?)?,
        Some(Change::Password { name }) => hand_over(name, users.renew(name)?)?,
        Some(Change::Role { name, role }) => {
            users.set_role(name, *role)?;
            println!("The role of {} is {} from now on.", named(name)?, role.name());
        }
        Some(Change::Remove { name }) => {
            users.remove(name)?;
            println!("{} may not sign in any more.", named(name)?);
        }
    }
    Ok(())
}

// IMP-EDITOR.NEWCMD-01: satisfy FDS-EDIT.NEWSPEC-01 partial: steps 1 and 6 in the editor's program
fn open(args: &Open) -> Result<(), String> {
    let (start, main) = place(args.path.as_deref());
    let session = Session::open(start, main).map_err(|e| {
        if main.is_some() || !holds_none(start) {
            return e;
        }
        let command = args
            .path
            .as_ref()
            .map_or("reqman-editor new".to_string(), |p| format!("reqman-editor new {}", p.display()));
        format!("{e}\n\nTo start a specification there, run `{command}`.")
    })?;
    serve(session, &args.serve)
}

/// Starts a specification in `dir`, and opens it.
fn new(dir: Option<&Path>, args: &Serve) -> Result<(), String> {
    let started = start::start(dir.unwrap_or(Path::new(".")))?;
    println!("Started the specification {}", started.main.display());
    match &started.repository {
        Repository::Made => println!("in a Git repository of its own, whose first commit holds its files.\n"),
        Repository::Found => println!("in the Git repository around it: commit its files with your other work.\n"),
        Repository::Failed(why) => println!("in no Git repository, since Git failed: {why}\n"),
    }
    serve(Session::open(Path::new("."), Some(&started.main))?, args)
}

fn serve(session: Session, args: &Serve) -> Result<(), String> {
    println!("{}\n{}", session.title(), session.root().join(session.main()).display());
    if let Some(why) = session.read_only() {
        println!("\n{why} It is for reading alone: run `git init` in {} to edit it.", session.root().display());
    }
    if !session.others().is_empty() {
        println!("\nThere are more specifications here. To open another, name its main file:");
        session.others().iter().for_each(|o| println!("{}", o.display()));
    }
    let server = match &args.share {
        Some(address) => {
            let users = Users::of(session.root().join(session.main()))?;
            let idle = Duration::from_secs(u64::from(args.idle_hours) * 60 * 60);
            let list = users.list()?.into_iter().map(|u| format!("{} ({})", u.name, u.role.name()));
            let list = list.collect::<Vec<_>>().join(", ");
            let server = Server::shared(session, args.port, Access::new(address.clone(), users, idle), diary)?;
            println!("\nShared at {address}, where a proxy or a tunnel hands the requests on to {}.", server.local());
            println!("These may sign in: {list}.");
            server
        }
        None => {
            let server = Server::new(session, args.port)?;
            let address = server.address();
            println!("\nThe editor is at {address}");
            if !args.no_browser
                && let Err(e) = browse(&address)
            {
                println!("No browser opened ({e}): open the address yourself.");
            }
            server
        }
    };
    println!("It runs until you stop this program, with Ctrl+C.\n");
    // The server ends by itself, so that nothing of it stays behind. If
    // something keeps it, the program ends all the same.
    let stopped = server.clone();
    ctrlc::set_handler(move || {
        stopped.stop();
        std::thread::sleep(Duration::from_secs(3));
        std::process::exit(1);
    })
    .map_err(|e| format!("cannot wait for Ctrl+C: {e}"))?;
    server.run()
}

/// Tells what goes on in a shared editor. It goes on without the terminal.
fn diary(what: &str) {
    let _ = writeln!(std::io::stdout(), "{}  {what}", httpdate::fmt_http_date(SystemTime::now()));
}

/// Opens an address in the user's browser.
fn browse(address: &str) -> std::io::Result<()> {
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

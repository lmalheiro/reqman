//! The `reqman` program: the commands on a specification in a working copy,
//! and the MCP server (ADR-AGENT.PROTOCOL-01). Its exit status tells success
//! (0), a refusal or a failed check (1), a usage error (2) and any other
//! error (3) apart (SDS-AGENT.SURFACES-01).

// IMP-CLI.COMMANDS-01: satisfy ADR-AGENT.PROTOCOL-01 partial: the command-line program and the MCP server, on a working copy without a service; the HTTP API is left for later
// IMP-CLI.LOCAL-01: trace FRE-CHECK.LOCAL-01 `reqman check --base` gives on a workstation the result that continuous integration gives
// IMP-CLI.FIXUP-01: trace FRE-INTEROP.FIXUP-01 `reqman fix` applies next versions and reference updates in a working copy
// IMP-CLI.EXTERNALS-01: satisfy FDS-INTEROP.EXTERNALS-01 partial: step 6, the rows in the copy that `reqman import` writes, which the other commands read

use clap::{Parser, Subcommand, ValueEnum};
use reqman_ops::reqman_core::check::{self, Report};
use reqman_ops::reqman_core::diff::word_diff;
use reqman_ops::reqman_core::edits;
use reqman_ops::reqman_core::format;
use reqman_ops::reqman_core::ident::{Ident, Key};
use reqman_ops::reqman_core::impact::impact;
use reqman_ops::reqman_core::marks;
use reqman_ops::reqman_core::records::write_record;
use reqman_ops::reqman_core::render::{context, ContextRequest, Direction};
use reqman_ops::reqman_core::rules::RULES;
use reqman_ops::reqman_core::State;
use reqman_ops::reqman_git::{destination, programs, real, within, Repo};
use reqman_ops::{new_record_id, now_iso, text, Workspace};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "reqman",
    version,
    about = "Requirements as code: a specification in a repository, checked, traced to code, and published."
)]
struct Cli {
    /// The specification's directory, which holds reqman.toml. Found from
    /// the current directory when not given.
    #[arg(long, global = true)]
    spec: Option<PathBuf>,
    /// Run as if started in this directory.
    #[arg(short = 'C', global = true, default_value = ".")]
    dir: PathBuf,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
    Sarif,
}

#[derive(Subcommand)]
enum Cmd {
    /// Import a specification written with reqman.sty, from its main file.
    Import {
        main: PathBuf,
        /// The directory to write the specification to.
        #[arg(long, default_value = "spec")]
        out: PathBuf,
        /// The predecessor's JSON export, to compare the checks with.
        #[arg(long)]
        compare: Option<PathBuf>,
        /// A path, relative to the repository's root, that the citation
        /// scan leaves out. The LaTeX sources' directory is left out anyway.
        #[arg(long)]
        exclude: Vec<String>,
        /// An address, or a pattern, by which commits name agents.
        #[arg(long)]
        agent: Vec<String>,
        /// Write into a directory that is not empty, such as the copy of an
        /// earlier import, and take away from it the artifacts and the
        /// sections that the sources no longer hold.
        #[arg(long)]
        force: bool,
        /// The project's lasting identifier; a new one when not given, as
        /// for a new project.
        #[arg(long)]
        project_id: Option<String>,
        /// The template of a link to a file and line in the repository's
        /// web view, with {path}, {line} and {revision}.
        #[arg(long)]
        link: Option<String>,
    },
    /// Check the specification; with --base, check the change from a base
    /// revision, as continuous integration does.
    Check {
        #[arg(long)]
        base: Option<String>,
        /// The change's head; the working copy when not given.
        #[arg(long)]
        head: Option<String>,
        /// Check a revision rather than the working copy.
        #[arg(long, conflicts_with = "base")]
        rev: Option<String>,
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
        /// Also write the SARIF of the breaches to this file.
        #[arg(long)]
        sarif: Option<PathBuf>,
        /// Run although the project pins another release of reqman.
        #[arg(long)]
        any_release: bool,
    },
    /// Give each altered artifact its next version, and update the
    /// references to it, in the working copy.
    Fix {
        /// The revision the change starts from; the merge base with the main
        /// line when not given.
        #[arg(long)]
        base: Option<String>,
        #[arg(long)]
        dry_run: bool,
    },
    /// An artifact and its neighbourhood, as Markdown for agents.
    Show {
        id: String,
        #[arg(long, default_value_t = 1)]
        depth: u32,
        #[arg(long, default_value = "both")]
        direction: String,
        #[arg(long)]
        max_bytes: Option<usize>,
        #[arg(long, default_value_t = 0)]
        cursor: usize,
    },
    /// The artifacts whose identifier, title or body hold every term.
    Search { terms: Vec<String> },
    /// The specification in figures.
    Overview,
    /// The dependents that altering artifacts reaches, or that a change
    /// from a base revision reaches.
    Impact {
        ids: Vec<String>,
        #[arg(long, default_value_t = 0)]
        depth: u32,
        #[arg(long)]
        base: Option<String>,
        #[arg(long)]
        head: Option<String>,
    },
    /// The suspect artifacts, and the agents' reviews that wait.
    Suspects,
    /// Record the review of a suspect artifact.
    Review {
        dependent: String,
        /// The alteration answered: the altered artifact at the version it
        /// produced.
        #[arg(long)]
        answers: String,
        #[arg(long, default_value = "holds")]
        verdict: String,
        #[arg(long)]
        reviewer: Option<String>,
        /// The agent that writes the review, if an agent does.
        #[arg(long)]
        agent: Option<String>,
    },
    /// Approve an agent's review.
    Approve {
        review: String,
        #[arg(long)]
        approver: Option<String>,
    },
    /// The citations of artifacts in the code.
    Citations { id: Option<String> },
    /// The project's authoring rules.
    Rules {
        #[arg(long)]
        json: bool,
    },
    /// The versions of an artifact on the main line.
    History { id: String },
    /// The differences between two versions of an artifact.
    Diff {
        id: String,
        #[arg(long)]
        from: Option<u32>,
        #[arg(long)]
        to: Option<u32>,
    },
    /// A change, artifact by artifact, from a base revision.
    Digest {
        #[arg(long)]
        base: String,
        #[arg(long)]
        head: Option<String>,
    },
    /// Publish the specification as an HTML document, and a PDF.
    Publish {
        #[arg(long, default_value = "specification.html")]
        out: PathBuf,
        /// Publish a revision rather than the working copy.
        #[arg(long)]
        rev: Option<String>,
        #[arg(long)]
        pdf: bool,
    },
    /// Serve MCP on the standard input and output.
    Mcp,
}

struct Failed(u8, String);

impl From<String> for Failed {
    fn from(s: String) -> Self {
        Failed(3, s)
    }
}

impl From<&str> for Failed {
    fn from(s: &str) -> Self {
        Failed(3, s.to_string())
    }
}

type Res = Result<(), Failed>;

fn key_of(id: &str) -> Result<Key, String> {
    Ident::parse(id).map(|i| i.key).or_else(|_| Key::parse(id)).map_err(|e| format!("{id}: {e}"))
}

/// The user, as Git knows them in the repository, or else outside of any: one
/// that reqman does not read could lead Git to another machine.
fn git_user(repo: Option<&Repo>) -> String {
    let dir = repo.map_or_else(std::env::temp_dir, |r| r.root.clone());
    let get = |k: &str| {
        reqman_ops::reqman_git::reading(&dir)
            .args(["config", k])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let (name, email) = (get("user.name"), get("user.email"));
    if email.is_empty() { name } else { format!("{name} <{email}>") }
}

fn print_report(report: &Report, format: Format, spec_dir: &str) -> Result<(), String> {
    match format {
        Format::Text => print!("{}", report.render_text()),
        Format::Json => println!("{}", serde_json::to_string_pretty(report).map_err(|e| e.to_string())?),
        Format::Sarif => println!(
            "{}",
            serde_json::to_string_pretty(&check::to_sarif(&report.diagnostics, spec_dir, reqman_ops::reqman_core::RELEASE))
                .map_err(|e| e.to_string())?
        ),
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) => {
            let _ = e.print();
            return ExitCode::from(if e.use_stderr() { 2 } else { 0 });
        }
    };
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failed(code, message)) => {
            if !message.is_empty() {
                eprintln!("reqman: {message}");
            }
            ExitCode::from(code)
        }
    }
}

fn run(cli: Cli) -> Res {
    if let Cmd::Import { main, out, compare, exclude, agent, force, project_id, link } = &cli.command {
        let ids = (project_id.clone(), link.clone());
        return import(&cli.dir, main, out, compare.as_deref(), exclude, agent, *force, ids);
    }
    let ws = Workspace::open(&cli.dir, cli.spec.as_deref())?;
    match cli.command {
        Cmd::Import { .. } => unreachable!(),
        Cmd::Check { base, head, rev, format, sarif, any_release } => {
            let sarif = sarif.map(|path| destination(&ws.root, &path)).transpose()?;
            if let Some(base) = base {
                let cc = ws.check_change(&base, head.as_deref(), any_release)?;
                match format {
                    Format::Text => print!("{}", text::change_text(&cc)),
                    Format::Json => println!("{}", serde_json::to_string_pretty(&cc.brought_in).map_err(|e| e.to_string())?),
                    Format::Sarif => println!(
                        "{}",
                        serde_json::to_string_pretty(&check::to_sarif(&cc.brought_in, &ws.spec_dir, reqman_ops::reqman_core::RELEASE))
                            .map_err(|e| e.to_string())?
                    ),
                }
                if let Some(path) = sarif {
                    let s = check::to_sarif(&cc.brought_in, &ws.spec_dir, reqman_ops::reqman_core::RELEASE);
                    std::fs::write(&path, serde_json::to_string_pretty(&s).unwrap_or_default())
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                }
                if cc.fails() {
                    return Err(Failed(1, String::new()));
                }
                return Ok(());
            }
            let report = ws.check(rev.as_deref())?;
            print_report(&report, format, &ws.spec_dir)?;
            if let Some(path) = sarif {
                let s = check::to_sarif(&report.diagnostics, &ws.spec_dir, reqman_ops::reqman_core::RELEASE);
                std::fs::write(&path, serde_json::to_string_pretty(&s).unwrap_or_default())
                    .map_err(|e| format!("{}: {e}", path.display()))?;
            }
            if report.has_blocking() {
                return Err(Failed(1, format!("{} blocking breaches", report.counts.blocking)));
            }
            Ok(())
        }
        Cmd::Fix { base, dry_run } => {
            let head = ws.load()?.state;
            let base_rev = match base {
                Some(b) => Some(b),
                None => match (&ws.repo, ws.main_ref(&head)) {
                    (Some(r), Some(main)) => r.merge_base("HEAD", &main).ok(),
                    _ => None,
                },
            };
            let base_state = match &base_rev {
                Some(r) => ws.load_at(r)?.map(|l| l.state),
                None => None,
            };
            let (fixed, edits) = edits::generate(base_state.as_ref(), &head);
            if edits.is_empty() {
                println!("Nothing to fix: every altered artifact has its next version, and every reference is current.");
                return Ok(());
            }
            for e in &edits {
                println!("{e}");
            }
            if !dry_run {
                let written = ws.write_changed(&head, &fixed)?;
                println!("\nWrote {} files.", written.len());
            }
            Ok(())
        }
        Cmd::Show { id, depth, direction, max_bytes, cursor } => {
            let state = ws.load()?.state;
            let cites = ws.citations(&state, None)?;
            let (marks, _) = ws.marks(&state)?;
            let direction = Direction::parse(&direction).ok_or_else(|| Failed(2, format!("unknown direction {direction}")))?;
            let page = context(&state, &cites, &marks, &ContextRequest { id, depth, direction, max_bytes, start: cursor })?;
            print!("{}", page.markdown);
            if let Some(next) = page.next {
                match page.next_size {
                    Some(size) => println!("\n<!-- more: --cursor {next}, with --max-bytes of at least {size} -->"),
                    None => println!("\n<!-- more: --cursor {next} -->"),
                }
            }
            Ok(())
        }
        Cmd::Search { terms } => {
            print!("{}", text::search(&ws.load()?.state, &terms));
            Ok(())
        }
        Cmd::Overview => {
            print!("{}", text::overview(&ws.load()?.state));
            Ok(())
        }
        Cmd::Impact { ids, depth, base, head } => {
            let state = ws.load()?.state;
            let (state, keys) = match base {
                Some(base) => {
                    let before = ws.load_at(&base)?.ok_or_else(|| format!("{base} holds no specification"))?.state;
                    let after = match head {
                        Some(h) => ws.load_at(&h)?.ok_or_else(|| format!("{h} holds no specification"))?.state,
                        None => state,
                    };
                    let keys = marks::alterations(&before, &after).into_iter().map(|a| a.before.key).collect();
                    (before, keys)
                }
                None => {
                    let keys = ids.iter().map(|i| Ok(state.current(&key_of(i)?))).collect::<Result<Vec<_>, String>>()?;
                    (state, keys)
                }
            };
            let cites = ws.citations(&state, None)?;
            print!("{}", text::impact(&state, &keys, &impact(&state, &keys, depth, &cites)));
            Ok(())
        }
        Cmd::Suspects => {
            let state = ws.load()?.state;
            let (open, waiting) = ws.marks(&state)?;
            print!("{}", text::suspects(&state, &open, &waiting));
            Ok(())
        }
        Cmd::Review { dependent, answers, verdict, reviewer, agent } => {
            let state = ws.load()?.state;
            let key = key_of(&dependent)?;
            let dep = state.holder(&key).ok_or_else(|| format!("the specification holds no {key}"))?;
            let answers = Ident::parse(&answers).map_err(|e| format!("{answers}: {e}"))?;
            if verdict != "holds" && verdict != "revised" {
                return Err(Failed(2, "the verdict is `holds` or `revised`".to_string()));
            }
            let reviewer = reviewer.unwrap_or_else(|| git_user(ws.repo.as_ref()));
            let id = new_record_id();
            let mut fields = vec![
                ("dependent", dep.id.to_string()),
                ("answers", answers.to_string()),
                ("verdict", verdict),
                ("reviewer", reviewer),
                ("time", now_iso()),
            ];
            if let Some(a) = agent {
                fields.push(("agent", a));
            }
            let path = format::record_path("review", &id);
            ws.write_spec_file(&path, &write_record(&fields))?;
            println!("Recorded the review {id} in {}/{path}.", ws.spec_dir);
            Ok(())
        }
        Cmd::Approve { review, approver } => {
            let state = ws.load()?.state;
            if !state.records.iter().any(|r| r.kind == "review" && r.id == review) {
                return Err(Failed(1, format!("no review {review}")));
            }
            let id = new_record_id();
            let path = format::record_path("approval", &id);
            ws.write_spec_file(
                &path,
                &write_record(&[
                    ("follows", review.clone()),
                    ("approver", approver.unwrap_or_else(|| git_user(ws.repo.as_ref()))),
                    ("time", now_iso()),
                ]),
            )?;
            println!("Recorded the approval of {review} in {}/{path}.", ws.spec_dir);
            Ok(())
        }
        Cmd::Citations { id } => {
            let state = ws.load()?.state;
            let cites = ws.citations(&state, None)?;
            let filter = id.as_deref().map(key_of).transpose()?.map(|k| state.current(&k));
            print!("{}", text::citations_text(&cites, filter.as_ref()));
            Ok(())
        }
        Cmd::Rules { json } => {
            let state = ws.load()?.state;
            if json {
                let rules: Vec<serde_json::Value> = RULES
                    .iter()
                    .map(|r| {
                        let (on, blocking) = reqman_ops::reqman_core::rules::effective(&state.project, r.id);
                        let mut v = serde_json::to_value(r).unwrap_or_default();
                        v["on"] = on.into();
                        v["blocking"] = blocking.into();
                        v
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&rules).map_err(|e| e.to_string())?);
            } else {
                print!("{}", text::rules_text(&state.project));
            }
            Ok(())
        }
        Cmd::History { id } => {
            let state = ws.load()?.state;
            print!("{}", text::history_text(&ws.history(&key_of(&id)?, &state)?));
            Ok(())
        }
        Cmd::Diff { id, from, to } => {
            let state = ws.load()?.state;
            let key = key_of(&id)?;
            let versions = ws.history(&key, &state)?;
            let current = state.holder(&key).ok_or_else(|| format!("the specification holds no {key}"))?;
            let pick = |v: Option<u32>, default_last: bool| -> Option<(String, String)> {
                match v {
                    Some(n) if n == current.id.version => Some((current.title.clone(), current.body.clone())),
                    Some(n) => versions.iter().rev().find(|x| x.id.version == n).map(|x| (x.title.clone(), x.body.clone())),
                    None if default_last => Some((current.title.clone(), current.body.clone())),
                    None => versions
                        .iter()
                        .rev()
                        .find(|x| x.id.version < current.id.version)
                        .map(|x| (x.title.clone(), x.body.clone())),
                }
            };
            let old = pick(from, false).ok_or("no earlier version on the main line")?;
            let new = pick(to, true).ok_or("no such version")?;
            println!("{}", word_diff(&format!("{}\n\n{}", old.0, old.1), &format!("{}\n\n{}", new.0, new.1)));
            Ok(())
        }
        Cmd::Digest { base, head } => {
            let before = ws.load_at(&base)?.ok_or_else(|| format!("{base} holds no specification"))?.state;
            let after = match &head {
                Some(h) => ws.load_at(h)?.ok_or_else(|| format!("{h} holds no specification"))?.state,
                None => ws.load()?.state,
            };
            let cc = ws.check_change(&base, head.as_deref(), true)?;
            print!("{}", text::digest(&before, &after, &cc.brought_in));
            Ok(())
        }
        Cmd::Publish { out, rev, pdf } => {
            // Both places, before anything is written.
            let html_at = destination(&ws.root, &out)?;
            let pdf_path = out.with_extension("pdf");
            let pdf_at = pdf.then(|| destination(&ws.root, &pdf_path)).transpose()?;
            let (state, label): (State, String) = match &rev {
                Some(r) => (
                    ws.load_at(r)?.ok_or_else(|| format!("{r} holds no specification"))?.state,
                    format!("revision {r}"),
                ),
                None => (ws.load()?.state, "the working copy".to_string()),
            };
            let label = match (&ws.repo, &rev) {
                (Some(repo), _) => {
                    let commit = repo.rev_parse(rev.as_deref().unwrap_or("HEAD")).unwrap_or_default();
                    let short = &commit[..commit.len().min(12)];
                    if rev.is_some() { format!("Commit {short}") } else { format!("The working copy, at commit {short}") }
                }
                _ => label,
            };
            let report = ws.check(rev.as_deref())?;
            let cites = ws.citations(&state, rev.as_deref())?;
            let html = reqman_publish::document(&state, &report, &cites, &label, &now_iso()[..10]);
            std::fs::write(&html_at, html).map_err(|e| format!("{}: {e}", out.display()))?;
            println!("Wrote {}.", out.display());
            if let Some(pdf_at) = pdf_at {
                match reqman_publish::print_pdf(&html_at, &pdf_at, programs::command) {
                    Ok(browser) => println!("Printed {} with {browser}.", pdf_path.display()),
                    Err(e) => return Err(Failed(3, e)),
                }
            }
            Ok(())
        }
        Cmd::Mcp => {
            let stdin = std::io::stdin();
            reqman_mcp::serve(&ws, stdin.lock(), std::io::stdout()).map_err(|e| e.to_string())?;
            Ok(())
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn import(
    dir: &Path,
    main: &Path,
    out: &Path,
    compare: Option<&Path>,
    exclude: &[String],
    agents: &[String],
    force: bool,
    (project_id, link): (Option<String>, Option<String>),
) -> Res {
    let main = real(&dir.join(main))?;
    let here = real(dir)?;
    let root = Repo::discover(&here).map(|r| r.root).unwrap_or_else(|_| here.clone());
    let mut excluded: Vec<String> = exclude.to_vec();
    if let Some(src) = main.parent() {
        let src = src.strip_prefix(&root).unwrap_or(src).to_string_lossy().replace('\\', "/");
        if !src.is_empty() {
            excluded.push(format!("{src}/"));
        }
    }
    // IMP-CLI.ELSEWHERE-01: satisfy FDS-INTEROP.ELSEWHERE-01 partial: steps 1 and 2 for the import, whose project is the repository of the main file, or else the directory that the command runs in, or the main file's own; and of step 3 what the commands write
    let beside = main.parent().unwrap_or(&main);
    let project = match Repo::discover(beside) {
        Ok(repo) => repo.root,
        Err(_) if main.starts_with(&here) => here,
        Err(_) => beside.to_path_buf(),
    };
    // It can write into that project, or into the one around.
    let out = destination(&root, &destination(&project, &dir.join(out))?)?;
    if !force && std::fs::read_dir(&out).is_ok_and(|mut d| d.next().is_some()) {
        return Err(Failed(1, format!("{} is not empty: give --force to write into it", out.display())));
    }
    let read = |p: &str| within(&project, p).and_then(|at| std::fs::read_to_string(at).map_err(|e| format!("{p}: {e}")));
    let main = main.strip_prefix(&project).unwrap_or(&main).to_string_lossy().replace('\\', "/");
    let options = reqman_import::Options {
        project_id: project_id.unwrap_or_else(new_record_id),
        exclude: excluded,
        agents: agents.to_vec(),
        keep_labels: false,
    };
    let mut imported = reqman_import::import(&main, &read, &options)?;
    if link.is_some() {
        imported.state.project.source.link = link;
    }
    let files = imported.state.files();
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let into = real(&out)?;
    // Every place, before anything is written.
    let places = files.keys().map(|path| within(&into, path)).collect::<Result<Vec<_>, _>>()?;
    for (place, text) in places.iter().zip(files.values()) {
        reqman_ops::write_file(place, text)?;
    }
    // The file that an earlier import wrote for an artifact that the sources
    // have renamed or removed since would stand beside its successor, and
    // hold its former key: it goes, and so do a section's and a file of
    // external links.
    let gone = left_over(&out, &files);
    for path in &gone {
        let file = out.join(path);
        std::fs::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        // The directory of a type that holds no artifact any more; it stays
        // if it holds anything else.
        if let Some(dir) = file.parent().filter(|d| d.parent() == Some(out.join("artifacts").as_path())) {
            let _ = std::fs::remove_dir(dir);
        }
    }
    let state = &imported.state;
    println!(
        "Imported {} artifacts, {} types and {} narrative sections into {}.",
        state.artifacts.len(),
        state.project.types.len(),
        state.sections.len(),
        out.display()
    );
    if !gone.is_empty() {
        println!("Removed what the sources no longer hold: {}.", gone.join(", "));
    }
    if !imported.losses.is_empty() {
        println!("\n{} constructs that reqman's text format cannot express, kept as LaTeX (HLR-INTEROP.LOSSES-02):", imported.losses.len());
        for l in &imported.losses {
            println!("  {} — {} at {}:{}; kept: {}", l.place, l.construct, l.file, l.line, l.kept);
        }
    }
    if !imported.unknown.is_empty() {
        println!(
            "\nMacros and environments that the mapping does not know, unwrapped to their text: {}",
            imported.unknown.iter().cloned().collect::<Vec<_>>().join(", ")
        );
    }
    if !imported.missing.is_empty() {
        println!("\nLabels that no text sets, and the files that refer to them:");
        for (label, homes) in &imported.missing {
            println!("  {label}: {}", homes.iter().map(|h| h.path()).collect::<Vec<_>>().join(", "));
        }
    }
    for w in &imported.warnings {
        println!("warning: {w}");
    }
    if let Some(json_path) = compare {
        let ws = Workspace::open(dir, Some(&into))?;
        let report = ws.check(None)?;
        let json: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(real(json_path)?).map_err(|e| format!("{}: {e}", json_path.display()))?,
        )
        .map_err(|e| format!("{}: {e}", json_path.display()))?;
        let differences = compare_with_export(state, &report, &json);
        if differences.is_empty() {
            println!(
                "\nThe checks agree with the predecessor's export, but for the three differences of FRE-INTEROP.IMPORTSAME-02: {} unmet obligations, {} unaccounted artifacts, {} orphans.",
                report.counts.unmet, report.counts.unaccounted, report.counts.orphans
            );
        } else {
            println!("\n{} differences from the predecessor's export (FRE-INTEROP.IMPORTSAME-02):", differences.len());
            for d in &differences {
                println!("  {d}");
            }
            return Err(Failed(1, String::new()));
        }
    }
    Ok(())
}

/// The files of artifacts and sections in `out` that the import did not
/// write: an earlier import's, whose artifact or section the sources have
/// renamed or removed since. Only plain files count, in plain directories.
fn left_over(out: &Path, written: &std::collections::BTreeMap<String, String>) -> Vec<String> {
    let mut left = Vec::new();
    let mut dirs = vec![out.join("artifacts"), out.join("sections")];
    dirs.retain(|dir| dir.symlink_metadata().is_ok_and(|m| m.is_dir()));
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let (path, kind) = (entry.path(), entry.file_type());
            if kind.as_ref().is_ok_and(|k| k.is_dir()) {
                dirs.push(path);
            } else if kind.is_ok_and(|k| k.is_file()) && path.extension().is_some_and(|e| e == "md") {
                let name = path.strip_prefix(out).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                if !written.contains_key(&name) {
                    left.push(name);
                }
            }
        }
    }
    // The file of external links, which the sources no longer hold.
    let externals = format::EXTERNALS_FILE;
    if !written.contains_key(externals) && out.join(externals).symlink_metadata().is_ok_and(|m| m.is_file()) {
        left.push(externals.to_string());
    }
    left.sort();
    left
}

/// The differences between reqman's checks and the predecessor's JSON
/// export, once the three differences of FRE-INTEROP.IMPORTSAME-02 are
/// applied to the export (FDS-INTEROP.IMPORT-03, step 3).
fn compare_with_export(state: &State, report: &Report, json: &serde_json::Value) -> Vec<String> {
    use reqman_ops::reqman_core::rules::ReportSection;
    use std::collections::BTreeSet;
    let obj = json.as_object().cloned().unwrap_or_default();
    let deprecated = |v: &serde_json::Value| v.get("status").and_then(|s| s.as_str()) == Some("deprecated");
    let mut theirs_unmet = BTreeSet::new();
    let mut theirs_unaccounted = BTreeSet::new();
    let mut theirs_orphans = BTreeSet::new();
    for (id, a) in &obj {
        let cov = a.get("coverage");
        let required = cov.and_then(|c| c.get("required")).and_then(|r| r.as_array()).cloned().unwrap_or_default();
        let terminal = cov.and_then(|c| c.get("terminal")).and_then(|t| t.as_bool()).unwrap_or(false);
        if !deprecated(a) {
            for r in &required {
                if r.get("met").and_then(|m| m.as_bool()) == Some(false) {
                    let rel = r.get("rel").and_then(|x| x.as_str()).unwrap_or("");
                    let target = r
                        .get("target_id")
                        .and_then(|x| x.as_str())
                        .filter(|s| !s.is_empty())
                        .or_else(|| r.get("prefix").and_then(|x| x.as_str()))
                        .unwrap_or("");
                    theirs_unmet.insert(format!("{id} {rel} {target}"));
                }
            }
        }
        let rels_empty = a
            .get("relationships")
            .and_then(|r| r.as_object())
            .map(|m| m.values().all(|v| v.as_array().is_none_or(|x| x.is_empty())))
            .unwrap_or(true);
        let key = Ident::parse(id).map(|i| i.key);
        let has_marker = key.as_ref().ok().and_then(|k| state.get(k)).and_then(|x| x.terminal.as_ref()).is_some();
        let type_terminal = key
            .as_ref()
            .ok()
            .and_then(|k| state.project.type_of(&k.prefix))
            .is_some_and(|t| t.terminal);
        if required.is_empty() && !terminal && !type_terminal && !deprecated(a) {
            theirs_unaccounted.insert(id.clone());
        }
        if rels_empty && required.is_empty() && !has_marker {
            theirs_orphans.insert(id.clone());
        }
    }
    let ids = |s: ReportSection| -> BTreeSet<String> {
        report
            .section(s)
            .filter_map(|d| match &d.place {
                check::Place::Artifact { id, .. } => Some(id.clone()),
                _ => None,
            })
            .collect()
    };
    let ours_unmet: BTreeSet<String> = report
        .section(ReportSection::Unmet)
        .filter_map(|d| match &d.place {
            check::Place::Artifact { id, .. } => Some(format!("{id} {}", d.words)),
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    for x in theirs_unmet.difference(&ours_unmet) {
        out.push(format!("unmet in the export only: {x}"));
    }
    for x in ours_unmet.difference(&theirs_unmet) {
        out.push(format!("unmet in reqman only: {x}"));
    }
    let ours_unaccounted = ids(ReportSection::Unaccounted);
    for x in theirs_unaccounted.symmetric_difference(&ours_unaccounted) {
        out.push(format!("unaccounted in one only: {x}"));
    }
    let ours_orphans = ids(ReportSection::Orphans);
    for x in theirs_orphans.symmetric_difference(&ours_orphans) {
        out.push(format!("orphan in one only: {x}"));
    }
    out
}

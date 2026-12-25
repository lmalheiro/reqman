//! A new specification, from the template of this release
//! (ADR-EDIT.NEWSPEC-02): its LaTeX files in a directory `docs` of the one
//! that the user chooses, and, where that one lies in no Git repository, a
//! repository whose first commit holds them.

// IMP-EDITOR.NEWSPEC-01: satisfy FDS-EDIT.NEWSPEC-02 partial: steps 2 to 5 without the sample, the post-processor and latexmkrc, the failures and the invariants

use crate::drawing::PACKAGES;
use reqman_git::{Repo, programs};
use reqman_import::source;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The directory of the files, in the one chosen.
pub const DOCS: &str = "docs";

/// Who makes the first commit where Git knows nobody: reqman, at an address
/// that reaches nobody.
const NOBODY: [&str; 4] = ["-c", "user.name=reqman", "-c", "user.email=noreply@reqman.invalid"];

/// The chapters, in their order: the part of each one's file name, its title,
/// and what it says it holds.
const CHAPTERS: [(&str, &str, &str); 6] = [
    (
        "intro",
        "Introduction",
        "State here what the specification is for, who its stakeholders are, and what
lies outside its scope.

Each chapter that follows holds a level of the refinement: the high-level
requirements, which state what the stakeholders need without committing to a
solution; the use cases and the functional requirements that refine them; the
architecture decisions, and the base requirements that the decisions bring;
the structural and functional designs that realise the decisions; and the
test cases that verify them all.
",
    ),
    (
        "hlr",
        "High-Level Requirements",
        "The needs and expectations of the stakeholders, each stated without
commitment to a solution.
",
    ),
    (
        "refinement",
        "High-Level Refinement",
        "The use cases that elaborate the stakeholders' goals, and the functional
requirements that refine the high-level requirements.
",
    ),
    (
        "detailed",
        "Detailed Refinement",
        "The architecture decisions, each a choice among alternatives, and the base
requirements that the decisions bring.
",
    ),
    (
        "design",
        "Structural and Functional Design",
        "The structural and functional designs that realise the decisions.\n",
    ),
    (
        "testcases",
        "Test Case Specifications",
        "The test cases that verify the requirements, the decisions and the designs.\n",
    ),
];

/// The main file. `@NAME@` stands for the specification's name, `@TITLE@` for
/// its title and `@CHAPTERS@` for the lines that take in the chapters.
const MAIN: &str = r"% The main file of the specification @NAME@. LaTeX builds it with the files
% of this directory alone: run `latexmk -pdf @NAME@` here, or pdflatex twice.
\documentclass[a4paper]{report}
% Latin Modern, where the LaTeX distribution holds it: fonts in outline, which
% a reader of the PDF zooms and searches.
\IfFileExists{lmodern.sty}{\usepackage{lmodern}}{}

% reqman.sty sets out the artifacts, and lists them with their links for
% reqman and its tools; reqman-uml.sty draws packages, classes and states.
% Both are copies of those of the release of reqman that started the
% specification.
\usepackage{reqman}
\reqmanoutdir{build}  % where a build writes those lists
\usepackage{reqman-uml}
% Sequence diagrams.
\usepackage[underline=false]{pgf-umlsd}

\title{@TITLE@}
\author{}
\date{}

\begin{document}

% The types of artifact, in the order of the refinement: the needs of the
% stakeholders, their refinement, the decisions, the designs, and last the
% test cases and the code. A declaration gives a type's prefix, the stereotype
% of its artifacts and its description, whose words before the colon tell
% reqman the type's role. [terminal] marks a type that ends the refinement:
% its artifacts need declare no coverage.
\reqmantype{HLR}{stakeholderRequirement}{High-Level Requirement: a stakeholder need or expectation, stated without commitment to a solution.}
\reqmantype{UC}{useCase}{Use Case: a behavioural scenario elaborating a stakeholder goal.}
\reqmantype{REQ}{requirement}{Base Requirement: a solution-neutral statement of capability or constraint.}
\reqmantype{FRE}{functionalRequirement}{Functional Requirement: a solution-neutral statement of a verifiable function that the system must perform.}
\reqmantype{ADR}{designConstraint}{Architecture Decision Record: a choice among alternatives, closing design freedom; argued by context, alternatives, and consequences.}
\reqmantype{SDS}{structuralRequirement}{Structural Design: the static aspect of a design --- the shape realising the decisions above it; it specifies rather than decides.}
\reqmantype{FDS}{functionalRequirement}{Functional Design: the dynamic aspect of a design --- the behaviour realising the decisions above it; it specifies rather than decides.}
\reqmantype{TC}{verify}{Test Case: verifies that a requirement, decision, or design holds.}[terminal]
\reqmantype{IMP}{requirement}{Implementation: source code satisfying a requirement or design.}[terminal]

% Test cases, whose stereotype is verify, read as such.
\reqmanlabel{verify}{test case}

\maketitle
\tableofcontents

% Each chapter is in a file of its own, taken in right after the line that
% opens the chapter. reqman adds an artifact at the end of the chapter, or of
% the section, that its author chooses.
@CHAPTERS@\end{document}
";

/// What Git leaves out beside the main file.
const IGNORED: &str = "# What LaTeX writes beside the main file, and the document that it makes
*.aux
*.fdb_latexmk
*.fls
*.lof
*.log
*.lot
*.out
*.synctex.gz
*.toc
/@NAME@.pdf
# What reqman's toolchain makes of the document, where a build runs it
/@NAME@.html
/@NAME@-requirements.json
/@NAME@-types.json
/@NAME@-pending-coverage.json
";

/// What Git leaves out of the directory of what a build writes: all but
/// this file, which keeps the directory in every clone.
const BUILT: &str = "# What a build of the document writes: \\reqmanoutdir names this directory
*
!.gitignore
";

/// What became of the repository of a new specification.
#[derive(Debug, PartialEq, Eq)]
pub enum Repository {
    /// reqman made it, and its first commit holds the files.
    Made,
    /// The directory lies in one already, where reqman commits nothing.
    Found,
    /// Git made none: what it answered.
    Failed(String),
}

/// A specification that reqman started.
#[derive(Debug)]
pub struct Started {
    /// Its main file.
    pub main: PathBuf,
    pub repository: Repository,
}

/// Starts a specification in `dir`, which is made if it is missing: writes
/// the files, unless one of them exists already, and makes `dir` a
/// repository if it lies in none.
pub fn start(dir: &Path) -> Result<Started, String> {
    start_with(dir, &[])
}

/// As `start`, with these variables in Git's environment besides.
fn start_with(dir: &Path, env: &[(&str, &str)]) -> Result<Started, String> {
    let made = std::fs::create_dir_all(dir).and_then(|()| dunce::canonicalize(dir));
    let dir = made.map_err(|e| format!("{}: {e}", dir.display()))?;
    let base = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let name = name_of(&base);
    let title = if base.is_empty() { name.clone() } else { base };
    let files = files(&name, &source::escape(&title));
    let at = |path: &str| path.split('/').fold(dir.clone(), |p, part| p.join(part));
    // A link counts, even one that leads nowhere.
    if let Some((path, _)) = files.iter().find(|(path, _)| at(path).symlink_metadata().is_ok()) {
        return Err(format!("{} exists already, and reqman overwrites no file", at(path).display()));
    }
    for (path, text) in &files {
        let file = at(path);
        let wrote = file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| OpenOptions::new().write(true).create_new(true).open(&file))
            .and_then(|mut f| f.write_all(text.as_bytes()));
        wrote.map_err(|e| format!("{}: {e}", file.display()))?;
    }
    let written: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    let repository = if Repo::discover(&dir).is_ok() {
        Repository::Found
    } else {
        commit_first(&dir, &written, &name, env).map_or_else(Repository::Failed, |()| Repository::Made)
    };
    Ok(Started { main: at(&files[0].0), repository })
}

/// The name of a specification started in a directory of this name: in
/// lower case, with a hyphen for each run of other characters than ASCII
/// letters and digits, and none at either end.
pub fn name_of(directory: &str) -> String {
    let mut name = String::new();
    for c in directory.chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c.to_ascii_lowercase());
        } else if !name.is_empty() && !name.ends_with('-') {
            name.push('-');
        }
    }
    match name.trim_end_matches('-') {
        "" => "specification".to_string(),
        name => name.to_string(),
    }
}

/// The files of a new specification, by their paths from the directory
/// chosen, the main file first; `title` is LaTeX already.
fn files(name: &str, title: &str) -> Vec<(String, String)> {
    let at = |file: &str| format!("{DOCS}/{file}");
    let inputs: String = CHAPTERS
        .iter()
        .map(|(part, heading, _)| format!("\\chapter{{{heading}}}\n\\input{{{name}-{part}}}\n\n"))
        .collect();
    // The title last: what it holds is the directory's, and stays as it is.
    let main = MAIN.replace("@NAME@", name).replace("@CHAPTERS@", &inputs).replace("@TITLE@", title);
    let mut out = vec![(at(&format!("{name}.tex")), main)];
    for (part, heading, text) in CHAPTERS {
        out.push((
            at(&format!("{name}-{part}.tex")),
            format!("% The chapter {heading}, which {name}.tex takes in.\n{text}"),
        ));
    }
    out.extend(PACKAGES.iter().map(|(file, text)| (at(file), text.to_string())));
    out.push((at(".gitignore"), IGNORED.replace("@NAME@", name)));
    out.push((at("build/.gitignore"), BUILT.to_string()));
    out
}

/// Makes `dir` a repository whose first commit holds the files written, in
/// the name that Git knows for the user, or else in reqman's.
fn commit_first(dir: &Path, written: &[&str], name: &str, env: &[(&str, &str)]) -> Result<(), String> {
    let git = |args: &[&str]| -> Result<(), String> {
        let out = programs::command("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .envs(env.iter().copied())
            .output()
            .map_err(|e| format!("cannot run git: {e}"))?;
        if !out.status.success() {
            let words: Vec<&str> = args.iter().copied().take_while(|a| *a != "-m").collect();
            return Err(format!("git {}: {}", words.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
        }
        Ok(())
    };
    git(&["init", "--quiet"])?;
    // Named one by one, so that nothing else of the directory comes in, and
    // that no rule of the user's leaves one out.
    git(&[&["add", "--force", "--"][..], written].concat())?;
    let known = git(&["var", "GIT_AUTHOR_IDENT"]).and_then(|()| git(&["var", "GIT_COMMITTER_IDENT"])).is_ok();
    let who: &[&str] = if known { &[] } else { &NOBODY };
    let message = format!(
        "Start the specification {name}\n\nreqman {} wrote these files from the template of its release.",
        env!("CARGO_PKG_VERSION")
    );
    git(&[who, &["commit", "--quiet", "-m", message.as_str()][..]].concat())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Session;
    use reqman_api::{self as api, Change, Place};

    /// Git's environment apart from the user's configuration, with these
    /// settings.
    struct Git {
        _home: tempfile::TempDir,
        env: Vec<(String, String)>,
    }

    impl Git {
        fn new(settings: &[(&str, &str)]) -> Git {
            let home = tempfile::tempdir().unwrap();
            let empty = home.path().join("gitconfig");
            std::fs::write(&empty, "").unwrap();
            let mut env = vec![
                ("GIT_CONFIG_GLOBAL".to_string(), empty.display().to_string()),
                ("GIT_CONFIG_NOSYSTEM".to_string(), "1".to_string()),
                ("GIT_CONFIG_COUNT".to_string(), settings.len().to_string()),
            ];
            for (i, (key, value)) in settings.iter().enumerate() {
                env.push((format!("GIT_CONFIG_KEY_{i}"), key.to_string()));
                env.push((format!("GIT_CONFIG_VALUE_{i}"), value.to_string()));
            }
            Git { _home: home, env }
        }

        /// Git knows nobody, and guesses nobody.
        fn nobody() -> Git {
            Git::new(&[("user.useConfigOnly", "true")])
        }

        fn env(&self) -> Vec<(&str, &str)> {
            self.env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
        }

        fn start(&self, dir: &Path) -> Result<Started, String> {
            start_with(dir, &self.env())
        }

        fn run(&self, dir: &Path, args: &[&str]) -> String {
            let out = programs::command("git").arg("-C").arg(dir).args(args).envs(self.env()).output().unwrap();
            assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8(out.stdout).unwrap()
        }
    }

    /// The files of a specification of this name, from the directory chosen.
    fn paths(name: &str) -> Vec<String> {
        let mut out = vec![format!("docs/{name}.tex")];
        let parts = ["intro", "hlr", "refinement", "detailed", "design", "testcases"];
        out.extend(parts.iter().map(|part| format!("docs/{name}-{part}.tex")));
        out.extend(
            ["docs/reqman.sty", "docs/reqman-uml.sty", "docs/.gitignore", "docs/build/.gitignore"].map(String::from),
        );
        out
    }

    /// Everything under `dir`, but Git's own directory.
    fn listed(dir: &Path) -> Vec<String> {
        fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() && entry.file_name() != ".git" {
                    walk(&path, root, out);
                } else if path.is_file() {
                    out.push(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
                }
            }
        }
        let mut out = Vec::new();
        walk(dir, dir, &mut out);
        out.sort();
        out
    }

    fn sorted(mut list: Vec<String>) -> Vec<String> {
        list.sort();
        list
    }

    // IMP-TEST.NEWSPEC-01: satisfy TC-EDIT.NEWSPEC-02 partial: steps 1 to 5, without the sample and the post-processor of step 1; step 6 needs a person at the desktop client, and tests/start.rs holds step 7
    #[test]
    fn a_specification_starts_in_an_empty_directory() {
        let git = Git::nobody();
        let place = tempfile::tempdir().unwrap();
        let dir = place.path().join("Payments & Co_2");
        let started = git.start(&dir).unwrap();
        let docs = dunce::canonicalize(&dir).unwrap().join("docs");
        assert_eq!(started.main, docs.join("payments-co-2.tex"));
        assert_eq!(started.repository, Repository::Made);
        assert_eq!(listed(&dir), sorted(paths("payments-co-2")));

        // One commit, which holds those files and no other, in reqman's name.
        let committed = git.run(&dir, &["ls-tree", "-r", "--name-only", "HEAD"]);
        assert_eq!(committed.lines().collect::<Vec<_>>(), sorted(paths("payments-co-2")));
        let log = git.run(&dir, &["log", "--format=%an <%ae>|%s"]);
        assert_eq!(log, "reqman <noreply@reqman.invalid>|Start the specification payments-co-2\n");
        let main = std::fs::read_to_string(&started.main).unwrap();
        assert!(main.contains("\\title{Payments \\& Co\\_2}"), "{main}");
        assert!(main.contains("\\chapter{High-Level Requirements}\n\\input{payments-co-2-hlr}\n"), "{main}");

        // Open: the nine types, each in its role, and no artifact.
        let mut s = Session::open(Path::new("."), Some(&started.main)).unwrap();
        assert_eq!((s.title(), s.read_only()), ("Payments & Co_2", None));
        let spec = s.spec();
        let types: Vec<(&str, &str, bool)> =
            spec.types.iter().map(|t| (t.prefix.as_str(), t.role.as_str(), t.terminal)).collect();
        assert_eq!(
            types,
            [
                ("HLR", "requirement", false),
                ("UC", "use case", false),
                ("REQ", "requirement", false),
                ("FRE", "requirement", false),
                ("ADR", "decision", false),
                ("SDS", "design", false),
                ("FDS", "design", false),
                ("TC", "test case", true),
                ("IMP", "implementation", true),
            ]
        );
        assert!(spec.artifacts.is_empty());
        assert!(spec.problems.is_empty(), "{:?}", spec.problems);

        // The first artifact, at the end of the chapter of high-level
        // requirements: in that chapter's file, new since the first commit.
        let chapter = spec.sections.iter().find(|x| x.title == "High-Level Requirements").unwrap().name.clone();
        let draft = api::Draft {
            prefix: "HLR".into(),
            subid: "PAY.ONCE".into(),
            title: api::Words { text: "Each payment made once".into(), latex: false },
            status: "draft".into(),
            stereotype: "stakeholderRequirement".into(),
            body: "The system shall make each payment once.".into(),
            place: Some(Place::In(chapter)),
            ..Default::default()
        };
        let saved = s.save(&api::Save { draft, stamp: String::new() }).unwrap();
        let id = ["HLR", "PAY.ONCE", "01"].join("-");
        assert_eq!(saved.message, format!("Added {id}."));
        let hlr = std::fs::read_to_string(docs.join("payments-co-2-hlr.tex")).unwrap();
        assert!(hlr.contains(&format!("\\begin{{requirement}}{{{id}}}[draft][stakeholderRequirement]")), "{hlr}");
        let added = saved.spec.artifacts.iter().find(|a| a.id == id).unwrap();
        assert_eq!((added.file.as_str(), added.change), ("docs/payments-co-2-hlr.tex", Change::New));

        // LaTeX builds it, with nothing of reqman's on its search path.
        if programs::find("pdflatex").is_none() {
            eprintln!("no pdflatex: the build is not tried");
            return;
        }
        let out = programs::command("pdflatex")
            .args(["-interaction=nonstopmode", "-halt-on-error", "payments-co-2.tex"])
            .current_dir(&docs)
            .env_remove("TEXINPUTS")
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
        assert!(docs.join("payments-co-2.pdf").is_file());
        let listed = std::fs::read_to_string(docs.join("build/payments-co-2-artifacts.csv")).unwrap();
        assert!(listed.contains(&id), "{listed}");
        // The editor draws with the template's preamble, as a sequence shows.
        if programs::find("pdftocairo").is_some() {
            let sequence = "\\begin{sequencediagram}\n  \\newinst{a}{Payer}\n  \\newinst[3]{b}{Bank}\n  \
                            \\begin{call}{a}{pay()}{b}{paid}\n  \\end{call}\n\\end{sequencediagram}";
            let drawn = crate::drawing::Drawings::new().draw(&s.drawn_in(None, sequence), sequence);
            assert!(matches!(drawn, api::Drawing::Picture(_)), "{drawn:?}");
        }
        // What the build wrote, Git leaves out.
        assert_eq!(
            git.run(&dir, &["status", "--porcelain", "--untracked-files=all"]),
            " M docs/payments-co-2-hlr.tex\n"
        );
    }

    #[test]
    fn the_first_commit_is_in_the_users_name_where_git_knows_it() {
        let git = Git::new(&[("user.name", "Someone"), ("user.email", "someone@example.org")]);
        let place = tempfile::tempdir().unwrap();
        let started = git.start(&place.path().join("notes")).unwrap();
        assert_eq!(started.repository, Repository::Made);
        let log = git.run(&place.path().join("notes"), &["log", "--format=%an <%ae>"]);
        assert_eq!(log, "Someone <someone@example.org>\n");
    }

    #[test]
    fn a_repository_that_exists_gets_no_commit() {
        let git = Git::new(&[("user.name", "Someone"), ("user.email", "someone@example.org")]);
        let place = tempfile::tempdir().unwrap();
        let project = place.path();
        git.run(project, &["init", "--quiet"]);
        std::fs::write(project.join("main.rs"), "fn main() {}\n").unwrap();
        git.run(project, &["add", "main.rs"]);
        git.run(project, &["commit", "--quiet", "-m", "Code"]);

        let started = git.start(&project.join("spec")).unwrap();
        assert_eq!(started.repository, Repository::Found);
        assert_eq!(git.run(project, &["rev-list", "--count", "HEAD"]), "1\n");
        let untracked = git.run(project, &["status", "--porcelain", "--untracked-files=all"]);
        let expected: Vec<String> = paths("spec").iter().map(|p| format!("?? spec/{p}")).collect();
        assert_eq!(sorted(untracked.lines().map(String::from).collect()), sorted(expected));
        let s = Session::open(Path::new("."), Some(&started.main)).unwrap();
        assert_eq!(s.read_only(), None, "edits are offered");
    }

    #[test]
    fn a_repository_without_a_commit_takes_edits() {
        let git = Git::nobody();
        let place = tempfile::tempdir().unwrap();
        git.run(place.path(), &["init", "--quiet"]);
        let started = git.start(place.path()).unwrap();
        assert_eq!(started.repository, Repository::Found);
        let mut s = Session::open(Path::new("."), Some(&started.main)).unwrap();
        let chapter = s.spec().sections.iter().find(|x| x.title == "Test Case Specifications").unwrap().name.clone();
        let draft = api::Draft {
            prefix: "TC".into(),
            subid: "PAY.ONCE".into(),
            title: api::Words { text: "One payment".into(), latex: false },
            status: "draft".into(),
            stereotype: "verify".into(),
            body: "Pay twice with one key. Expect one payment.".into(),
            place: Some(Place::In(chapter)),
            ..Default::default()
        };
        let saved = s.save(&api::Save { draft, stamp: String::new() }).unwrap();
        assert!(saved.message.starts_with("Added "), "{}", saved.message);
    }

    #[test]
    fn nothing_is_written_where_a_file_exists() {
        let git = Git::nobody();
        let place = tempfile::tempdir().unwrap();
        let dir = place.path().join("ledger");
        std::fs::create_dir_all(dir.join("docs")).unwrap();
        std::fs::write(dir.join("docs/ledger-hlr.tex"), "An earlier chapter.\n").unwrap();
        let refused = git.start(&dir).unwrap_err();
        assert!(refused.contains("ledger-hlr.tex") && refused.contains("exists already"), "{refused}");
        assert_eq!(listed(&dir), ["docs/ledger-hlr.tex"]);
        assert!(!dir.join(".git").exists(), "no repository");
        assert_eq!(std::fs::read_to_string(dir.join("docs/ledger-hlr.tex")).unwrap(), "An earlier chapter.\n");
    }

    #[test]
    fn a_name_comes_from_the_directory() {
        for (directory, name) in [
            ("Payments", "payments"),
            ("my spec", "my-spec"),
            ("  -- Lots__of   room --  ", "lots-of-room"),
            ("especificação", "especifica-o"),
            ("v2.1", "v2-1"),
            ("ãé", "specification"),
            ("", "specification"),
        ] {
            assert_eq!(name_of(directory), name, "{directory:?}");
        }
    }
}

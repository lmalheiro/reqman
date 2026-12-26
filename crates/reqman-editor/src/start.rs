//! A new specification, from the template of this release
//! (ADR-EDIT.NEWSPEC-03): its LaTeX files in a directory `docs` of the one
//! that the user chooses, and, where that one lies in no Git repository, a
//! repository whose first commit holds them.

// IMP-EDITOR.NEWSPEC-01: satisfy FDS-EDIT.NEWSPEC-04 partial: steps 2 to 6, the failures and the invariants; the clients do the rest
// IMP-EDITOR.SAMPLE-01: satisfy FDS-EDIT.SAMPLE-01 the texts of the template are under docs/template

use crate::bench::PACKAGES;
use crate::confine;
use crate::consent::Consent;
use crate::overview::REPORT;
use reqman_git::{Repo, programs, reach, real, within};
use reqman_import::source;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The directory of the files, in the one chosen.
pub const DOCS: &str = "docs";

/// Who makes the first commit where Git knows nobody: reqman, at an address
/// that reaches nobody.
const NOBODY: [&str; 4] = ["-c", "user.name=reqman", "-c", "user.email=noreply@reqman.invalid"];

/// The template of the main file.
const MAIN: &str = include_str!("../../../docs/template/NAME.tex");

/// The template: a specification of its own, under `docs/template`, that the
/// editor opens and LaTeX builds as they do any other. `NAME` stands in it, and
/// in the names of its files, for the specification's name, and `TITLE` for its
/// title. The main file comes first, and then the chapters in their order,
/// which hold the sample (ADR-EDIT.SAMPLE-01).
const TEMPLATE: &[(&str, &str)] = &[
    ("NAME.tex", MAIN),
    ("NAME-intro.tex", include_str!("../../../docs/template/NAME-intro.tex")),
    ("NAME-hlr.tex", include_str!("../../../docs/template/NAME-hlr.tex")),
    ("NAME-refinement.tex", include_str!("../../../docs/template/NAME-refinement.tex")),
    ("NAME-detailed.tex", include_str!("../../../docs/template/NAME-detailed.tex")),
    ("NAME-design.tex", include_str!("../../../docs/template/NAME-design.tex")),
    ("NAME-built.tex", include_str!("../../../docs/template/NAME-built.tex")),
    ("NAME-testcases.tex", include_str!("../../../docs/template/NAME-testcases.tex")),
    ("latexmkrc", include_str!("../../../docs/template/latexmkrc")),
];

/// What Git leaves out beside the main file.
const IGNORED: &str = "# What LaTeX writes beside the main file, and the document that it makes
*.aux
*.fdb_latexmk
*.fls
*.lof
*.log
*.lot
*.out
*.synctex(busy)
*.synctex.gz
*.toc
/NAME.pdf
# What reqman-report.py and the rest of reqman's toolchain make of the document
/NAME.html
/NAME-requirements.json
/NAME-types.json
/NAME-pending-coverage.json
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
/// the files, and makes `dir` a repository if it lies in none. Nothing is
/// written where one of the files exists already, or a `.git` that is no
/// repository.
pub fn start(dir: &Path) -> Result<Started, String> {
    let started = start_with(dir, &[])?;
    // Nobody has to ask its user whether they trust it. Where that cannot be
    // noted, the editor asks all the same.
    if confine::holds().is_err() {
        let _ = Consent::of(&started.main).give();
    }
    Ok(started)
}

/// As `start`, with these variables in Git's environment besides.
fn start_with(dir: &Path, env: &[(&str, &str)]) -> Result<Started, String> {
    reach(dir)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let dir = real(dir)?;
    let base = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let name = name_of(&base);
    let title = if base.is_empty() { name.clone() } else { base };
    let files = files(&name, &source::escape(&title));
    let at = |path: &str| path.split('/').fold(dir.clone(), |p, part| p.join(part));
    // What lies in the directory already may be links of somebody else's.
    if let Some(why) = files.iter().find_map(|(path, _)| within(&dir, path).err()) {
        return Err(why);
    }
    // A link counts, even one that leads nowhere.
    let there = |path: &str| at(path).symlink_metadata().is_ok();
    if let Some((path, _)) = files.iter().find(|(path, _)| there(path)) {
        return Err(format!("{} exists already, and reqman overwrites no file", at(path).display()));
    }
    let around = Repo::discover(&dir);
    if let (Err(why), true) = (&around, there(".git")) {
        // `git init` would keep the settings and the hooks that it holds, and
        // the commit would start the programs that they name.
        return Err(format!(
            "{} exists already, and is no repository that reqman can read: {why}",
            at(".git").display()
        ));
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
    let repository = match around {
        Ok(_) => Repository::Found,
        Err(_) => commit_first(&dir, &written, &name, env).map_or_else(Repository::Failed, |()| Repository::Made),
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
pub(crate) fn files(name: &str, title: &str) -> Vec<(String, String)> {
    let at = |file: &str| format!("{DOCS}/{file}");
    // The title last: what it holds is the directory's, and stays as it is.
    let named = |text: &str| text.replace("NAME", name).replace("TITLE", title);
    let mut out: Vec<(String, String)> = TEMPLATE.iter().map(|(file, text)| (at(&named(file)), named(text))).collect();
    out.extend(PACKAGES.iter().map(|(file, text)| (at(file), text.to_string())));
    out.push((at("reqman-report.py"), REPORT.to_string()));
    out.push((at(".gitignore"), IGNORED.replace("NAME", name)));
    out.push((at("build/.gitignore"), BUILT.to_string()));
    // Built on Windows, the program took them in as Git wrote them there.
    out.into_iter().map(|(path, text)| (path, text.replace("\r\n", "\n"))).collect()
}

/// Makes `dir` a repository whose first commit holds the files written, in
/// the name that Git knows for the user, or else in reqman's. Git heeds its
/// settings and hooks here, as it does for the user: a new repository has none
/// but theirs.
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
    use crate::bench::Bench;
    use crate::builds::Builds;
    use crate::builds::tests::follow;
    use crate::drawing::Drawings;
    use crate::session::Session;
    use reqman_api::{self as api, Change, Place, Stage};
    use std::sync::Arc;
    use std::time::SystemTime;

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
        let parts = ["intro", "hlr", "refinement", "detailed", "design", "built", "testcases"];
        out.extend(parts.iter().map(|part| format!("docs/{name}-{part}.tex")));
        let others =
            ["latexmkrc", "reqman.sty", "reqman-uml.sty", "reqman-report.py", ".gitignore", "build/.gitignore"];
        out.extend(others.iter().map(|file| format!("docs/{file}")));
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

    /// Whether this machine has the programs, and says which it lacks.
    fn has(programs: &[&str]) -> bool {
        let lacks = programs.iter().find(|p| programs::find(p).is_none());
        lacks.inspect(|p| eprintln!("Not checked: no {p}")).is_none()
    }

    // IMP-TEST.NEWSPEC-01: satisfy TC-EDIT.NEWSPEC-04 partial: steps 1 to 5; step 6 needs a person at the desktop client, and tests/start.rs holds step 7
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

        // Open: the nine types, each in its role, and the sample.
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
        assert_eq!(spec.artifacts.len(), 8);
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
        if !has(&["pdflatex"]) {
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
        // What the build wrote, Git leaves out.
        assert_eq!(
            git.run(&dir, &["status", "--porcelain", "--untracked-files=all"]),
            " M docs/payments-co-2-hlr.tex\n"
        );
    }

    // IMP-TEST.INSERTDRAWN-01: satisfy TC-EDIT.INSERT-01 partial: step 2, each text as the page inserts it; steps 1, 4 and 5 are in snippets.rs of reqman-ui, and step 3 is CodeMirror's
    #[test]
    fn every_diagram_that_the_page_inserts_draws_with_the_template_s_packages() {
        if !has(&["pdflatex", "pdftocairo", "python3", "dot"]) {
            return;
        }
        let place = tempfile::tempdir().unwrap();
        let started = Git::nobody().start(place.path()).unwrap();
        let s = Session::open(Path::new("."), Some(&started.main)).unwrap();
        let of_code = |text: &str| text.replace("@LABEL@", "fds-notes-save");
        let need = ["HLR", "NOTES.KEEP", "01"].join("-");
        let around = format!("\\localreqdiagram*{{hlr-notes-keep-around}}{{{need}}}{{The artifacts around {need}}}");
        let texts = [
            // In its own body, `\reqid` names the artifact.
            (Some("FDS-NOTES.SAVE"), "\\localreqdiagram*{fds-notes-save-around}{\\reqid}{Around \\reqid}".to_string()),
            (None, around.clone()),
            (None, around.replace('*', "")),
            (None, "\\reqdomaindiagram{NOTES}{The artifacts of NOTES}".to_string()),
            (None, of_code(include_str!("../../reqman-ui/src/snippets/class.tex"))),
            (None, of_code(include_str!("../../reqman-ui/src/snippets/package.tex"))),
            (None, of_code(include_str!("../../reqman-ui/src/snippets/sequence.tex"))),
        ];
        let drawings = Drawings::new();
        let mut sizes = Vec::new();
        for (key, text) in texts {
            let source = &reqman_import::convert::drawings(&text)[0].source;
            match drawings.draw(&s.drawn_in(key, source).trusted(true), source) {
                api::Drawing::Picture(p) => sizes.push((p.width, p.height)),
                api::Drawing::Unable(why) if why.contains("not on this machine") => {
                    return eprintln!("Not checked: {why}");
                }
                other => panic!("{source}: {other:?}"),
            }
        }
        // What lies around the design takes three rows, itself between them.
        // The need alone, without the star, is a single card.
        assert!(sizes[0].1 > sizes[2].1 && sizes[1].1 > sizes[2].1, "{sizes:?}");
        assert!(sizes[1].0 > 2.0 * sizes[2].0, "{sizes:?}");
    }

    // IMP-TEST.SAMPLE-01: satisfy TC-EDIT.SAMPLE-01 partial: steps 1 to 3, on what the session answers, and step 4 but for what the PDF shows; step 5 is the search for citations in reqman's own code
    #[test]
    fn the_sample_holds_an_artifact_of_each_type_and_breaches_no_rule() {
        let place = tempfile::tempdir().unwrap();
        let started = Git::nobody().start(place.path()).unwrap();
        let mut s = Session::open(Path::new("."), Some(&started.main)).unwrap();
        let spec = s.spec();
        // One of each type but the implementation, in one domain.
        let mut types: Vec<&str> = spec.artifacts.iter().map(|a| a.key.split('-').next().unwrap()).collect();
        types.sort_unstable();
        assert_eq!(types, ["ADR", "FDS", "FRE", "HLR", "REQ", "SDS", "TC", "UC"]);
        assert!(spec.artifacts.iter().all(|a| a.domain == "NOTES" && a.title.chars().count() <= 36));
        // Related as the introduction's table says, each with what its type
        // expects of others: only code is missing.
        for a in &spec.artifacts {
            let prefix = a.key.split('-').next().unwrap();
            assert_eq!(a.obligations.is_empty(), prefix == "TC", "{}", a.id);
            for p in &a.problems {
                assert_eq!((p.rule.as_str(), p.severity), ("coverage.unmet", api::Severity::Open), "{}: {p:?}", a.id);
                assert!(p.message.contains("IMP"), "{}: {p:?}", a.id);
            }
        }
        let open: Vec<&str> = spec
            .artifacts
            .iter()
            .filter(|a| !a.problems.is_empty())
            .map(|a| a.key.split('-').next().unwrap())
            .collect();
        assert_eq!(open, ["SDS", "FDS"]);

        let sections: Vec<&str> = spec.sections.iter().map(|s| s.title.as_str()).collect();
        for title in ["The Refinement Model", "Conventions", "As Built"] {
            assert!(sections.contains(&title), "{sections:?}");
        }
        let conventions = spec.sections.iter().find(|s| s.title == "Conventions").unwrap();
        let html = s.section(&conventions.name).unwrap().html;
        for word in ["WHEN", "WHILE", "IF", "WHERE", "// IMP-"] {
            assert!(html.contains(word), "{word}: {html}");
        }

        // Every section has words of its own but those that frame others.
        assert!(spec.sections.iter().filter(|s| s.depth == 1).all(|s| s.prose || s.title == "Introduction"));

        // It goes as the help says: one by one, each once no other refers to
        // it, from the test case up to the need.
        let mut gone = Vec::new();
        while let Some(key) = s.spec().artifacts.into_iter().map(|a| a.key).find(|key| {
            let stamp = s.document(key).unwrap().stamp;
            s.delete(&api::Delete { key: key.clone(), stamp }).is_ok()
        }) {
            gone.push(key);
        }
        assert_eq!(gone.len(), spec.artifacts.len(), "{gone:?}");
        assert!(gone[0].starts_with("TC-") && gone[7].starts_with("HLR-"), "{gone:?}");
        assert_eq!(s.spec().problems, []);
    }

    #[test]
    fn every_diagram_of_the_sample_draws() {
        if !has(&["pdflatex", "pdftocairo", "python3", "dot"]) {
            return;
        }
        let place = tempfile::tempdir().unwrap();
        let started = Git::nobody().start(place.path()).unwrap();
        let s = Session::open(Path::new("."), Some(&started.main)).unwrap();
        let spec = s.spec();
        let mut found: Vec<(Option<String>, String)> = Vec::new();
        for a in &spec.artifacts {
            let doc = s.document(&a.key).unwrap();
            let sketches = s.check(&doc.draft).unwrap().sketches;
            found.extend(sketches.into_iter().map(|d| (Some(a.key.clone()), d.source)));
        }
        for x in &spec.sections {
            for p in s.section(&x.name).unwrap().passages {
                let sketches = p.document.map(|d| s.check(&d.draft).unwrap().sketches).unwrap_or_default();
                found.extend(sketches.into_iter().map(|d| (None, d.source)));
            }
        }
        // The classes, the sequence with a message that nobody waits for, the
        // domain, what lies around the need, and the program as built.
        for word in ["umlclass", "\\mess{", "\\reqdomaindiagram", "\\localreqdiagram*", "\\umlpackage"] {
            assert!(found.iter().any(|(_, source)| source.contains(word)), "{word}: {found:?}");
        }
        assert_eq!(found.len(), 6, "{found:?}");
        let drawings = Drawings::new();
        for (key, source) in found {
            match drawings.draw(&s.drawn_in(key.as_deref(), &source).trusted(true), &source) {
                api::Drawing::Picture(p) => assert!(p.width > 100.0 && p.height > 40.0, "{source}"),
                api::Drawing::Unable(why) if why.contains("not on this machine") => eprintln!("Not checked: {why}"),
                other => panic!("{source}: {other:?}"),
            }
        }
    }

    /// Requests a build of the PDF, as whoever answers for the macros.
    fn begin(builds: &Builds, main: &Path) {
        let mut s = Session::open(Path::new("."), Some(main)).unwrap();
        let mut order = s.order(SystemTime::now()).unwrap();
        order.project.trusted = true;
        builds.begin(order);
    }

    /// What a program of Poppler's says of a PDF, if this machine has it.
    fn told(program: &str, args: &[&str], pdf: &Path) -> Option<String> {
        if !has(&[program]) {
            return None;
        }
        let end = (program == "pdftotext").then_some("-");
        let out = programs::command(program).args(args).arg(pdf).args(end).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        Some(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Whether two PDFs have the same text on each page, and the same links.
    fn agree(one: &Path, other: &Path) {
        for (program, args) in [("pdftotext", ["-layout"]), ("pdfinfo", ["-url"])] {
            let [Some(one), Some(other)] = [one, other].map(|pdf| told(program, &args, pdf)) else { continue };
            let differs = one.lines().zip(other.lines()).find(|(a, b)| a != b);
            assert!(one == other, "{program}: {differs:?}");
        }
    }

    // IMP-TEST.BUILDSAME-01: satisfy TC-VIEW.BUILDPDF-01 partial: step 1, and the first half of step 2
    #[test]
    fn latexmk_and_a_build_make_the_same_of_the_sample() {
        if !has(&["latexmk", "pdflatex", "python3", "dot"]) {
            return;
        }
        let git = Git::nobody();
        let place = tempfile::tempdir().unwrap();
        let [ledger, copy] = ["ledger", "copy/ledger"].map(|dir| place.path().join(dir));
        let started = git.start(&ledger).unwrap();
        // Its code, and where others see that.
        let id = |prefix: &str, name: &str| format!("{prefix}-{name}-01");
        let marker = |code: &str, design: &str, note: &str| format!("// {code}: satisfy {design}{note}\n");
        let code = marker(&id("IMP", "STORE.NOTES"), &id("SDS", "NOTES.MODEL"), " its {notes} & more")
            + &marker(&id("IMP", "STORE.SAVE"), &id("FDS", "NOTES.SAVE"), "");
        std::fs::create_dir(ledger.join("src")).unwrap();
        std::fs::write(ledger.join("src/notes.rs"), code).unwrap();
        git.run(&ledger, &["add", "src"]);
        git.run(&ledger, &["-c", "user.name=T", "-c", "user.email=t@example.org", "commit", "-q", "-m", "Code"]);
        git.run(place.path(), &["clone", "-q", "ledger", "copy/ledger"]);
        let origin = "https://github.com/example/ledger";
        git.run(&ledger, &["remote", "add", "origin", origin]);
        git.run(&copy, &["remote", "set-url", "origin", origin]);

        // One builds while the other does.
        let builds = Builds::on(Arc::new(Bench::new()));
        begin(&builds, &started.main);
        // The user's own settings of latexmk have no say here.
        let docs = copy.join("docs");
        let out = programs::command("latexmk")
            .args(["-norc", "-r", "latexmkrc"])
            .current_dir(&docs)
            .env_remove("TEXINPUTS")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{said}");
        if said.contains("No Python with Jinja2 here") {
            return eprintln!("Not checked: no Jinja2");
        }
        assert!(docs.join("ledger.pdf").is_file());
        let log = String::from_utf8_lossy(&std::fs::read(docs.join("ledger.log")).unwrap()).into_owned();
        assert!(!log.contains("not yet generated") && !log.contains("No file build/"), "{log}");
        assert!(!log.contains("undefined references"), "{log}");
        for part in ["partial-domain-NOTES-p1", "partial-hlr-notes-keep-around-p1"] {
            assert!(log.contains(&format!("build/ledger-{part}-tikz.tikz")), "{part}: {log}");
        }
        let listed = std::fs::read_to_string(docs.join("ledger-requirements.json")).unwrap();
        assert!(listed.contains("NOTES.KEEP"), "{listed}");
        // Nothing that the build wrote is Git's.
        let status = |dir: &Path, more: &[&str]| {
            git.run(dir, &[&["status", "--porcelain", "--untracked-files=all"], more].concat())
        };
        assert_eq!(status(&copy, &[]), "");

        // And reqman's own has the same, and leaves nothing but the PDF.
        let stages = follow(&builds).unwrap();
        assert_eq!(stages.last(), Some(&Stage::Done(vec![])));
        let pdf = ledger.join("docs/ledger.pdf");
        agree(&pdf, &docs.join("ledger.pdf"));
        if let Some(links) = told("pdfinfo", &["-url"], &pdf) {
            for line in ["/src/notes.rs#L1", "/src/notes.rs#L2"] {
                assert!(links.contains(&format!("{origin}/blob/")) && links.contains(line), "{links}");
            }
        }
        assert_eq!(status(&ledger, &["--ignored"]), "!! docs/ledger.pdf\n");

        // The next one starts from what this one read, and takes one pass.
        begin(&builds, &started.main);
        let stages = follow(&builds).unwrap();
        assert!(stages.iter().all(|s| !matches!(s, Stage::Pass { number: 2.., .. })), "{stages:?}");
        assert_eq!(stages.last(), Some(&Stage::Done(vec![])));
        agree(&pdf, &docs.join("ledger.pdf"));
    }

    // IMP-TEST.BUILDOWN-01: satisfy TC-VIEW.BUILDPDF-01 partial: the second half of step 2, and steps 3 and 4
    #[test]
    fn a_build_takes_the_sources_and_nothing_else_that_lies_there() {
        if !has(&["pdflatex", "python3", "dot"]) {
            return;
        }
        let git = Git::nobody();
        let place = tempfile::tempdir().unwrap();
        let [ledger, copy] = ["ledger", "copy/ledger"].map(|dir| place.path().join(dir));
        let started = git.start(&ledger).unwrap();
        let builds = Builds::on(Arc::new(Bench::new()));
        begin(&builds, &started.main);
        let Some(stages) = follow(&builds) else { return };
        assert_eq!(stages.last(), Some(&Stage::Done(vec![])));

        let docs = ledger.join("docs");
        let change = |file: &str, from: &str, to: &str| {
            let text = std::fs::read_to_string(docs.join(file)).unwrap();
            assert_eq!(text.matches(from).count(), 1, "{file}: {from}");
            std::fs::write(docs.join(file), text.replace(from, to)).unwrap();
        };
        change("ledger.tex", "\\chapter{As Built}", "\\chapter{The Program as It Is Built}");
        change("ledger-hlr.tex", "{Notes kept between sessions}", "{Notes that outlive the program}");
        let leaves = |by: &str| format!("echo x > left-by-{by}");
        change("ledger.tex", "\\maketitle\n", &format!("\\maketitle\n\\immediate\\write18{{{}}}\n", leaves("macro")));
        git.run(place.path(), &["clone", "-q", "ledger", "copy/ledger"]);
        for file in ["ledger.tex", "ledger-hlr.tex"] {
            std::fs::copy(docs.join(file), copy.join("docs").join(file)).unwrap();
        }
        // An earlier build left what LaTeX stops at, and somebody programs.
        for file in ["toc", "aux", "out", "lof"].map(|end| format!("ledger.{end}")) {
            std::fs::write(docs.join(file), "\\wrong\n").unwrap();
        }
        let high = format!("{}-01", ["HLR", "NOTES.KEEP"].join("-"));
        for file in ["tracing-report.tex".to_string(), format!("coverage-{high}.tex"), format!("reqtables-{high}.tex")]
        {
            std::fs::write(docs.join(format!("build/ledger-{file}")), "\\wrong\n").unwrap();
        }
        std::fs::write(docs.join("latexmkrc"), format!("system('{}');\n", leaves("latexmk"))).unwrap();
        std::fs::write(docs.join("reqman-report.py"), "open('left-by-report', 'w').close()\n").unwrap();
        git.run(&ledger, &["config", "core.fsmonitor", &leaves("git")]);

        // The one goes on from the build before, and the other begins anew.
        let anew = Builds::on(Arc::new(Bench::new()));
        begin(&builds, &started.main);
        begin(&anew, &copy.join("docs/ledger.tex"));
        for builds in [&builds, &anew] {
            assert_eq!(follow(builds).unwrap().last(), Some(&Stage::Done(vec![])));
        }
        agree(&docs.join("ledger.pdf"), &copy.join("docs/ledger.pdf"));
        if let Some(text) = told("pdftotext", &[], &docs.join("ledger.pdf")) {
            // In the table of contents, and at the head of the chapter.
            assert_eq!(text.matches("The Program as It Is Built").count(), 2, "{text}");
            assert!(text.contains("Notes that outlive the program") && !text.contains("kept between sessions"));
        }
        let left: Vec<String> = listed(place.path()).into_iter().filter(|f| f.contains("left-by-")).collect();
        assert_eq!(left, [""; 0]);
    }

    #[test]
    fn the_template_names_its_specification_only_where_a_name_goes() {
        for (file, text) in TEMPLATE {
            let words = text.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| w.contains("NAME"));
            assert!(words.clone().all(|w| w == "NAME"), "{file}: {:?}", words.collect::<Vec<_>>());
            assert_eq!(text.matches("TITLE").count(), usize::from(*file == "NAME.tex"), "{file}");
            assert!(text.is_ascii(), "{file}");
        }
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
    fn no_repository_is_made_over_a_git_that_somebody_left() {
        let git = Git::new(&[("user.name", "Someone"), ("user.email", "someone@example.org")]);
        let place = tempfile::tempdir().unwrap();
        let dir = place.path().join("notes");
        // Without a HEAD it is no repository, until `git init` makes it one,
        // with the settings that it holds.
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        let settings = "[core]\n\thooksPath = .\n";
        std::fs::write(dir.join(".git/config"), settings).unwrap();
        let why = git.start(&dir).unwrap_err();
        let held = dunce::canonicalize(dir.join(".git")).unwrap();
        assert!(why.starts_with(&format!("{} exists already", held.display())), "{why}");
        assert_eq!(std::fs::read_to_string(dir.join(".git/config")).unwrap(), settings);
        assert!(!dir.join(".git/HEAD").exists() && !dir.join(DOCS).exists());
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

    // IMP-TEST.ELSEWHERE-06: satisfy TC-INTEROP.ELSEWHERE-01 partial: step 3 for a new specification
    #[cfg(unix)]
    #[test]
    fn nothing_is_written_through_a_link() {
        let git = Git::nobody();
        let place = tempfile::tempdir().unwrap();
        let (dir, elsewhere) = (place.path().join("ledger"), place.path().join("elsewhere"));
        std::fs::create_dir(&dir).unwrap();
        std::fs::create_dir(&elsewhere).unwrap();
        std::os::unix::fs::symlink("../elsewhere", dir.join("docs")).unwrap();
        let refused = git.start(&dir).unwrap_err();
        assert!(refused.starts_with("docs/") && refused.contains("leads out of the project's directory"), "{refused}");
        assert_eq!(listed(&elsewhere), [""; 0]);
        assert!(!dir.join(".git").exists(), "no repository");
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

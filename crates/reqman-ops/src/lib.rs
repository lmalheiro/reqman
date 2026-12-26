//! The operations of reqman on a specification in a working copy and its
//! repository: loading a state, the citation scan, the walk of the main line
//! for suspect marks and history, the checks, and the check of a change.
//!
//! In the design, the commands and the MCP server reach these operations
//! through the service's HTTP API (ADR-AGENT.PROTOCOL-01). This release has
//! no service: both call this library, which calls the core library.

// IMP-OPS.CICHECK-01: satisfy FDS-CHECK.CICHECK-02 steps 1 to 4, 6 and 7: the pinned release, the base and the head, the rules that compare them, the breaches brought in and the report; the formal checks and the digest's posting are left for later
// IMP-OPS.MARKS-01: trace FDS-IMPACT.MARKS-01 the log walked on the main line, with the reviews of the current state
// IMP-OPS.PAST-01: trace FRE-MODEL.PAST-01 earlier versions read from the commits that produced them
// IMP-OPS.FORMER-01: satisfy FDS-EDIT.RENAME-01 partial: step 7, the history followed through former keys; the commands take them through State::current

use reqman_core::check::{self, ChangeFacts, Diagnostic, Input, Report};
use reqman_core::cite::Citation;
use reqman_core::format::{self, FileKind};
use reqman_core::ident::{Ident, Key};
use reqman_core::marks::{self, ChangeSetRef, Mark, Waiting};
use reqman_core::records::{Approval, Review};
use reqman_core::state::{Loaded, State};
use reqman_git::{Commit, Repo, real, within};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub mod text;

pub use reqman_core;
pub use reqman_git;

/// A specification in a working copy.
pub struct Workspace {
    /// The repository's root, or the directory the program started in.
    pub root: PathBuf,
    /// The specification's directory, relative to the root.
    pub spec_dir: String,
    pub repo: Option<Repo>,
    /// Why there is no repository, where there is none that reqman can read.
    lacking: String,
}

/// The check of a change: its base, its head, and what it brings in.
pub struct ChangeCheck {
    pub base: Option<Report>,
    pub head: Report,
    pub compared: Vec<Diagnostic>,
    pub brought_in: Vec<Diagnostic>,
}

impl ChangeCheck {
    pub fn fails(&self) -> bool {
        self.brought_in.iter().any(|d| d.blocking)
    }
}

/// A version of an artifact in the history of the main line.
#[derive(Clone, Debug)]
pub struct Version {
    pub id: Ident,
    pub title: String,
    pub body: String,
    pub status: String,
    pub commit: Commit,
}

/// A path relative to the root, or the absolute path of one outside it.
fn rel(root: &Path, path: &Path) -> String {
    match path.strip_prefix(root) {
        Ok(r) => r.to_string_lossy().replace('\\', "/").trim_matches('/').to_string(),
        Err(_) => path.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_string(),
    }
}

// IMP-OPS.ELSEWHERE-01: satisfy FDS-INTEROP.ELSEWHERE-01 partial: steps 2 and 3 for the commands and the MCP server, on the files of the converted specification and on those of a directory in no repository
/// The texts under `dir`, by their paths from it, but for hidden files. A link
/// to a directory is not followed, as by Git, and one to a file only as far as
/// it stays in the project at `root`.
fn read_dir_files(root: &Path, dir: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    let mut left = vec![dir.to_path_buf()];
    while let Some(at) = left.pop() {
        let entries = std::fs::read_dir(&at).map_err(|e| format!("{}: {e}", at.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            let (path, kind) = (entry.path(), entry.file_type().map_err(|e| e.to_string())?);
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if kind.is_dir() {
                left.push(path);
                continue;
            }
            let file = if kind.is_symlink() { within(root, &rel(root, &path)) } else { Ok(path.clone()) };
            // What is no file, such as a named pipe, could keep it waiting.
            if let Some(text) = file.ok().filter(|f| f.is_file()).and_then(|f| std::fs::read_to_string(f).ok()) {
                out.insert(rel(dir, &path), text);
            }
        }
    }
    Ok(out)
}

impl Workspace {
    /// Opens the specification at `spec`, or finds it: the directory that
    /// holds `reqman.toml`, from `start` up to the repository's root, or the
    /// shallowest one that the repository tracks.
    pub fn open(start: &Path, spec: Option<&Path>) -> Result<Workspace, String> {
        let start = real(start)?;
        let named = spec.map(|dir| real(&start.join(dir))).transpose()?;
        // The repository around, or else that of the specification which the
        // user names, whose files are bounded by it, not by a directory above.
        let of_named = || named.as_ref().and_then(|dir| Repo::discover(dir).ok());
        let (repo, lacking) = match Repo::discover(&start).or_else(|why| of_named().ok_or(why)) {
            Ok(repo) => (Some(repo), String::new()),
            Err(why) => (None, why),
        };
        let root = repo.as_ref().map(|r| r.root.clone()).unwrap_or_else(|| start.clone());
        let spec_abs = match named {
            Some(dir) => dir,
            None => {
                let mut found = None;
                let mut dir = start.clone();
                loop {
                    if within(&dir, format::PROJECT_FILE).is_ok_and(|file| file.is_file()) {
                        found = Some(dir.clone());
                        break;
                    }
                    if dir == root || !dir.pop() {
                        break;
                    }
                }
                if found.is_none() {
                    if let Some(r) = &repo {
                        let mut candidates: Vec<String> = r
                            .working_files()?
                            .into_iter()
                            .filter(|f| f == format::PROJECT_FILE || f.ends_with(&format!("/{}", format::PROJECT_FILE)))
                            .collect();
                        candidates.sort_by_key(|c| (c.matches('/').count(), c.clone()));
                        found = candidates.first().map(|c| {
                            let p = root.join(c);
                            p.parent().map(Path::to_path_buf).unwrap_or(p)
                        });
                    }
                }
                found.ok_or("no reqman.toml found: give the specification's directory with --spec")?
            }
        };
        Ok(Workspace {
            spec_dir: rel(&root, &spec_abs),
            root,
            repo,
            lacking,
        })
    }

    pub fn spec_path(&self) -> PathBuf {
        if self.spec_dir.is_empty() {
            self.root.clone()
        } else {
            self.root.join(&self.spec_dir)
        }
    }

    /// The directory that the files of the specification may not lie outside
    /// of: the project's, or the specification's own where that is elsewhere.
    fn bounds(&self) -> PathBuf {
        let dir = self.spec_path();
        if dir.starts_with(&self.root) { self.root.clone() } else { dir }
    }

    /// Where a file of the specification lies.
    fn place(&self, path: &str) -> Result<PathBuf, String> {
        let bounds = self.bounds();
        within(&bounds, &rel(&bounds, &self.spec_path().join(path)))
    }

    /// The repository that holds the specification.
    pub fn repo(&self) -> Result<&Repo, String> {
        match &self.repo {
            Some(r) if !Path::new(&self.spec_dir).is_absolute() => Ok(r),
            Some(r) => Err(format!("the specification is not in the git repository at {}", r.root.display())),
            None => Err(self.lacking.clone()),
        }
    }

    /// The files of the specification in the working copy.
    pub fn spec_files(&self) -> Result<BTreeMap<String, String>, String> {
        read_dir_files(&self.bounds(), &self.spec_path())
    }

    pub fn load(&self) -> Result<Loaded, String> {
        State::load(&self.spec_files()?)
    }

    /// The specification at a revision, or none if the revision does not
    /// hold it.
    pub fn load_at(&self, rev: &str) -> Result<Option<Loaded>, String> {
        let files = self.repo()?.dir_at(rev, &self.spec_dir)?;
        if !files.contains_key(format::PROJECT_FILE) {
            return Ok(None);
        }
        State::load(&files).map(Some)
    }

    /// The files of the governed system, in the working copy or at a
    /// revision.
    pub fn source_files(&self, rev: Option<&str>) -> Result<Vec<(String, Vec<u8>)>, String> {
        match (&self.repo, rev) {
            (Some(r), Some(rev)) => Ok(r.files_at(rev, "")?.into_iter().collect()),
            (Some(r), None) => {
                let mut out = Vec::new();
                for f in r.working_files()? {
                    if let Ok(bytes) = std::fs::read(r.root.join(&f)) {
                        out.push((f, bytes));
                    }
                }
                Ok(out)
            }
            (None, _) => {
                let files = read_dir_files(&self.root, &self.root)?;
                Ok(files.into_iter().map(|(p, t)| (p, t.into_bytes())).collect())
            }
        }
    }

    /// The citation index of the governed system's code.
    pub fn citations(&self, state: &State, rev: Option<&str>) -> Result<Vec<Citation>, String> {
        let files = self.source_files(rev)?;
        Ok(reqman_code::scan(
            files.iter().map(|(p, b)| (p.as_str(), b.as_slice())),
            &self.spec_dir,
            state,
        ))
    }

    /// The branch of the main line: the origin's, else the local one, else
    /// the current commit.
    pub fn main_ref(&self, state: &State) -> Option<String> {
        let repo = self.repo().ok()?;
        let branches = state.project.project.main_branches();
        let remote = branches.iter().map(|b| format!("refs/remotes/origin/{b}"));
        remote.chain(branches.iter().cloned()).chain(["HEAD".to_string()]).find(|r| repo.exists(r))
    }

    /// The change sets of the main line that touched the specification,
    /// oldest first, each with its state.
    fn walk_log(&self, state: &State) -> Result<Vec<(Commit, Option<State>)>, String> {
        let Some(main) = self.main_ref(state) else {
            return Ok(Vec::new());
        };
        let repo = self.repo()?;
        let mut out = Vec::new();
        for c in repo.first_parent_log(&main, &self.spec_dir)? {
            let s = self.load_at(&c.id)?.map(|l| l.state);
            out.push((c, s));
        }
        Ok(out)
    }

    /// The open suspect marks, and the agents' reviews that wait for an
    /// approval, derived from the main line and the records of `now`.
    pub fn marks(&self, now: &State) -> Result<(Vec<Mark>, Vec<Waiting>), String> {
        if self.repo().is_err() {
            return Ok((Vec::new(), Vec::new()));
        }
        let log = self.walk_log(now)?;
        let mut all = Vec::new();
        let mut before: Option<&State> = None;
        for (pos, (c, after)) in log.iter().enumerate() {
            if let (Some(b), Some(a)) = (before, after.as_ref()) {
                let alts = marks::alterations(b, a);
                let cs = ChangeSetRef {
                    id: c.id.clone(),
                    time: c.time.clone(),
                    author: format!("{} <{}>", c.author, c.email),
                };
                all.extend(marks::marks_of_change(b, &alts, &cs, pos));
            }
            if after.is_some() {
                before = after.as_ref();
            }
        }
        let reviews: Vec<Review> = now
            .records
            .iter()
            .filter(|r| r.kind == "review")
            .filter_map(|r| Review::from_record(r).ok())
            .collect();
        let approvals: Vec<Approval> = now
            .records
            .iter()
            .filter(|r| r.kind == "approval")
            .filter_map(|r| Approval::from_record(r).ok())
            .collect();
        Ok(marks::open_marks(all, &reviews, &approvals, now))
    }

    /// The versions of an artifact on the main line, oldest first
    /// (HLR-MODEL.HISTORY-01), under its former keys too
    /// (FRE-MODEL.FORMERKEY-02).
    pub fn history(&self, key: &Key, now: &State) -> Result<Vec<Version>, String> {
        let keys: Vec<Key> = match now.holder(key) {
            Some(a) => std::iter::once(a.key()).chain(a.formerly.iter().rev()).cloned().collect(),
            None => vec![key.clone()],
        };
        let mut out: Vec<Version> = Vec::new();
        for (c, s) in self.walk_log(now)? {
            let Some(a) = s.as_ref().and_then(|s| keys.iter().find_map(|k| s.get(k))) else {
                continue;
            };
            let changed = match out.last() {
                Some(v) => v.id != a.id || v.title != a.title || v.body != a.body || v.status != a.status.name(),
                None => true,
            };
            if changed {
                out.push(Version {
                    id: a.id.clone(),
                    title: a.title.clone(),
                    body: a.body.clone(),
                    status: a.status.name().to_string(),
                    commit: c,
                });
            }
        }
        Ok(out)
    }

    /// The checks of the working copy, or of a revision.
    pub fn check(&self, rev: Option<&str>) -> Result<Report, String> {
        let (loaded, label) = match rev {
            Some(r) => (
                self.load_at(r)?.ok_or_else(|| format!("{r} holds no specification at {}", self.spec_dir))?,
                format!("revision {r}"),
            ),
            None => (self.load()?, "the working copy".to_string()),
        };
        let cites = self.citations(&loaded.state, rev)?;
        let (marks, _) = self.marks(&loaded.state)?;
        Ok(check::check(&Input {
            state: &loaded.state,
            label,
            format: &loaded.diagnostics,
            citations: &cites,
            marks: &marks,
        }))
    }

    /// The check of a change from `base` to `head`, or to the working copy
    /// (ADR-CHECK.CI-02, FDS-CHECK.CICHECK-02).
    pub fn check_change(&self, base: &str, head: Option<&str>, any_release: bool) -> Result<ChangeCheck, String> {
        let repo = self.repo()?;
        let head_loaded = match head {
            Some(h) => self.load_at(h)?.ok_or_else(|| format!("{h} holds no specification"))?,
            None => self.load()?,
        };
        let pinned = &head_loaded.state.project.project.reqman;
        if !any_release && pinned != reqman_core::RELEASE {
            return Err(format!(
                "the project pins reqman {pinned}, and this is reqman {}: run the pinned release",
                reqman_core::RELEASE
            ));
        }
        let head_label = head.map(|h| format!("revision {h}")).unwrap_or_else(|| "the working copy".to_string());
        let head_cites = self.citations(&head_loaded.state, head)?;
        let (head_marks, _) = self.marks(&head_loaded.state)?;
        let head_report = check::check(&Input {
            state: &head_loaded.state,
            label: head_label,
            format: &head_loaded.diagnostics,
            citations: &head_cites,
            marks: &head_marks,
        });
        let Some(base_loaded) = self.load_at(base)? else {
            // A change that adds the specification brings in all it holds.
            return Ok(ChangeCheck {
                base: None,
                brought_in: head_report.diagnostics.clone(),
                head: head_report,
                compared: Vec::new(),
            });
        };
        let base_cites = self.citations(&base_loaded.state, Some(base))?;
        let (base_marks, _) = self.marks(&base_loaded.state)?;
        let base_report = check::check(&Input {
            state: &base_loaded.state,
            label: format!("revision {base}"),
            format: &base_loaded.diagnostics,
            citations: &base_cites,
            marks: &base_marks,
        });
        let mut facts = ChangeFacts::default();
        let prefix = if self.spec_dir.is_empty() { String::new() } else { format!("{}/", self.spec_dir) };
        for ch in repo.changes(base, head, &self.spec_dir)? {
            let inner = |p: &str| p.strip_prefix(&prefix).unwrap_or(p).to_string();
            let path = inner(&ch.path);
            match (ch.status, format::classify(&path)) {
                ('R', _) => {
                    let old = inner(ch.old_path.as_deref().unwrap_or(""));
                    if matches!(format::classify(&old), FileKind::Record { .. }) {
                        facts.altered_records.push(old.clone());
                    }
                    facts.renamed.push((old, path));
                }
                ('A', FileKind::Record { kind, .. }) => facts.added_records.push((kind, path)),
                ('M' | 'D', FileKind::Record { .. }) => facts.altered_records.push(path),
                _ => {}
            }
        }
        let range = match head {
            Some(h) => format!("{base}..{h}"),
            None => format!("{base}..HEAD"),
        };
        for c in repo.commits(&range).unwrap_or_default() {
            if let Some((name, _)) = c
                .coauthors()
                .into_iter()
                .find(|(_, email)| head_loaded.state.project.is_agent_address(email))
            {
                facts.agent = Some(name);
                break;
            }
            if head_loaded.state.project.is_agent_address(&c.email) {
                facts.agent = Some(c.author.clone());
                break;
            }
        }
        let compared = check::compare(&base_loaded.state, &head_loaded.state, &facts);
        let mut brought_in = check::brought_in(&base_report.diagnostics, &head_report.diagnostics);
        brought_in.extend(compared.iter().cloned());
        Ok(ChangeCheck {
            base: Some(base_report),
            head: head_report,
            compared,
            brought_in,
        })
    }

    /// Writes the files of a state whose content differs from the working
    /// copy's, leaving every other file as it is (FRE-INTEROP.STABLE-01).
    pub fn write_changed(&self, before: &State, after: &State) -> Result<Vec<String>, String> {
        let mut texts = Vec::new();
        for (key, a) in &after.artifacts {
            if before.get(key) != Some(a) {
                texts.push((format::artifact_path(key), format::write_artifact(a)));
            }
        }
        for (name, s) in &after.sections {
            if before.sections.get(name) != Some(s) {
                texts.push((format::section_path(name), format::write_section(s)));
            }
        }
        // Every place, before anything is written.
        let places = texts.iter().map(|(path, _)| self.place(path)).collect::<Result<Vec<_>, _>>()?;
        for (place, (_, text)) in places.iter().zip(&texts) {
            write_file(place, text)?;
        }
        Ok(texts.into_iter().map(|(path, _)| path).collect())
    }

    /// Writes a new file of the specification.
    pub fn write_spec_file(&self, path: &str, text: &str) -> Result<(), String> {
        write_file(&self.place(path)?, text)
    }
}

pub fn write_file(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// A fresh record identifier, from the clock and the system's randomness.
pub fn new_record_id() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let mut random: u128 = 0;
    for _ in 0..2 {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(ms);
        random = (random << 64) | h.finish() as u128;
    }
    reqman_core::records::ulid(ms, random)
}

/// The current time in UTC, as ISO 8601.
pub fn now_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

//! The specifications that the user of this machine opened last in the
//! desktop client, kept in reqman's directory of their data
//! (FDS-EDIT.SWITCH-02). They belong to the user, and to no specification.

// IMP-DESKTOP.RECENT-01: satisfy FDS-EDIT.SWITCH-02 partial: step 1 and the failures, the list of the specifications opened last

use reqman_api::{Desktop, Recent};
use std::path::{Path, PathBuf};

/// How many the list keeps.
pub const KEPT: usize = 10;

/// The specifications opened last, the latest first, and the file that keeps
/// them.
pub struct List {
    file: Option<PathBuf>,
    entries: Vec<Recent>,
}

impl List {
    /// Where the desktop client keeps the list.
    pub fn file() -> Option<PathBuf> {
        dirs::data_local_dir().map(|d| d.join("reqman").join("recent.json"))
    }

    /// The list that `file` keeps: an empty one where there is none yet, or
    /// where it cannot be read.
    pub fn load(file: Option<PathBuf>) -> List {
        let text = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok());
        let entries: Vec<Recent> = text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let mut list = List { file, entries: Vec::new() };
        // A file written by hand may hold more, or one twice.
        for e in entries.into_iter().rev() {
            list.put(e);
        }
        list
    }

    /// Puts a specification first, by the path of its main file, and keeps
    /// the list.
    pub fn remember(&mut self, main: &Path, title: &str) {
        self.put(Recent { title: title.to_string(), path: main.display().to_string() });
        self.keep();
    }

    /// Takes a specification off the list, and keeps the list.
    pub fn forget(&mut self, path: &str) {
        self.entries.retain(|e| e.path != path);
        self.keep();
    }

    /// What a page offers: the list without the specification on display.
    pub fn offered(&self, shown: Option<&Path>) -> Desktop {
        let shown = shown.map(|s| s.display().to_string());
        Desktop { recent: self.entries.iter().filter(|e| Some(&e.path) != shown.as_ref()).cloned().collect() }
    }

    fn put(&mut self, entry: Recent) {
        self.entries.retain(|e| e.path != entry.path);
        self.entries.insert(0, entry);
        self.entries.truncate(KEPT);
    }

    /// Writes the list. Where that fails, the next start finds the list as it
    /// was: it only spares the user a dialog.
    fn keep(&self) {
        let Some(file) = &self.file else { return };
        let Ok(text) = serde_json::to_string_pretty(&self.entries) else { return };
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // A list cut short by a crash would be lost: the new one replaces it whole.
        let new = file.with_extension("json.new");
        if std::fs::write(&new, text).is_ok() {
            let _ = std::fs::rename(&new, file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &List) -> Vec<&str> {
        list.entries.iter().map(|e| e.path.as_str()).collect()
    }

    // IMP-TEST.RECENT-01: satisfy TC-EDIT.SWITCH-02 partial: steps 1 and 2, the list that the client keeps and offers
    #[test]
    fn the_latest_come_first_once_and_ten_at_most() {
        let mut list = List::load(None);
        for name in ["c", "b", "a"] {
            list.remember(Path::new(&format!("/specs/{name}/docs/{name}.tex")), &name.to_uppercase());
        }
        assert_eq!(paths(&list), ["/specs/a/docs/a.tex", "/specs/b/docs/b.tex", "/specs/c/docs/c.tex"]);
        // A page lists all but the one on display.
        let offered = |shown| list.offered(shown).recent.into_iter().map(|r| r.title).collect::<Vec<_>>();
        assert_eq!(offered(Some(Path::new("/specs/a/docs/a.tex"))), ["B", "C"]);
        assert_eq!(offered(None), ["A", "B", "C"]);
        // Opened again, a specification moves to the front, once.
        list.remember(Path::new("/specs/c/docs/c.tex"), "C");
        assert_eq!(paths(&list)[..2], ["/specs/c/docs/c.tex", "/specs/a/docs/a.tex"]);
        for i in 0..11 {
            list.remember(Path::new(&format!("/specs/{i}/main.tex")), "Other");
        }
        assert_eq!(list.entries.len(), KEPT);
        assert_eq!(paths(&list)[0], "/specs/10/main.tex");
        assert!(!paths(&list).contains(&"/specs/0/main.tex"));
    }

    // IMP-TEST.RECENT-02: satisfy TC-EDIT.SWITCH-02 partial: step 4, the list without the specification that failed, as the next start finds it
    #[test]
    fn the_file_keeps_the_list_and_forgets_what_failed() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("reqman").join("recent.json");
        let mut list = List::load(Some(file.clone()));
        assert!(list.entries.is_empty());
        list.remember(Path::new("/specs/a/docs/a.tex"), "A");
        list.remember(Path::new("/specs/b/docs/b.tex"), "B");
        list.forget("/specs/a/docs/a.tex");
        let again = List::load(Some(file.clone()));
        assert_eq!(paths(&again), ["/specs/b/docs/b.tex"]);
        assert_eq!(again.entries[0].title, "B");
        // A list that cannot be read is an empty one.
        std::fs::write(&file, "not a list").unwrap();
        assert!(List::load(Some(file)).entries.is_empty());
    }
}

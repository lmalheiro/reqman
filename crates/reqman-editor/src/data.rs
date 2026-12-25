//! The files that reqman keeps for the user of this machine: in the directory
//! of that user's data, outside every repository, each as TOML.

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Where the one of this name lies.
pub fn file(name: &str) -> Result<PathBuf, String> {
    let var = |name| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let home = |rest| var("HOME").map(|h| h.join(rest));
    let data = if cfg!(windows) {
        var("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        home("Library/Application Support")
    } else {
        var("XDG_DATA_HOME").or_else(|| home(".local/share"))
    };
    let data = data.ok_or("this system names no directory for the data of its user")?;
    Ok(data.join("reqman").join(name))
}

/// What a file holds, which is nothing before the first is written.
pub fn read<T: DeserializeOwned + Default>(file: &Path) -> Result<T, String> {
    match std::fs::read_to_string(file) {
        Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {}", file.display(), e.message())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}

/// Writes a file whole or not at all, under a comment that says what it is.
/// Only its user can read it.
pub fn write<T: Serialize>(file: &Path, comment: &str, value: &T) -> Result<(), String> {
    let text = toml::to_string_pretty(value).map_err(|e| e.to_string())?;
    let dir = file.parent().unwrap_or(Path::new("."));
    let write = || -> std::io::Result<()> {
        let mut made = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut made, 0o700);
        made.recursive(true).create(dir)?;
        // Such a file is its user's alone.
        let mut beside = tempfile::NamedTempFile::new_in(dir)?;
        write!(beside, "{comment}\n{text}")?;
        beside.as_file().sync_all()?;
        beside.persist(file)?;
        Ok(())
    };
    write().map_err(|e| format!("{}: {e}", file.display()))
}

//! The PDF of a specification, for whoever wants to take it along.
//!
//! LaTeX makes it, when the user or their other tools run it, and leaves it
//! beside the main file. The editor hands on what is there, and says how old
//! that is. It runs no build: a project brings the programs of its own, and
//! none of them runs because somebody reads the specification.

// IMP-EDITOR.PDF-01: satisfy FDS-VIEW.DOWNLOAD-02 partial: steps 1 and 3, and the failures; the server sends it, and navigator.rs and store.rs of reqman-ui show it and save it

use reqman_api as api;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// What a PDF starts with.
const HEAD: &[u8] = b"%PDF-";
/// What the last line of a whole one says. LaTeX writes the file from its
/// start to its end, so one without this line is not finished.
const LAST: &[u8] = b"%%EOF";
/// How far from the end of the file that line begins at most, in bytes.
const TAIL: usize = 1024;

/// The PDF of the specification whose main file is `main`, if there is one.
/// `changed` is when one of the files that it is made of was last written.
pub fn look(main: &Path, changed: Option<SystemTime>) -> Option<api::Pdf> {
    let path = find(main)?;
    let mut file = File::open(&path).ok()?;
    let about = file.metadata().ok()?;
    let at = about.modified().ok()?;
    let state = match ends(&mut file, about.len()) {
        Ok((first, last)) if whole(&first, &last) => match changed {
            Some(changed) if changed > at => api::PdfState::Behind,
            _ => api::PdfState::Current,
        },
        _ => api::PdfState::Unfinished,
    };
    let built = at.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64;
    Some(api::Pdf { name: name(&path), built, state })
}

/// The whole of it, or why it cannot be had.
pub fn read(main: &Path) -> Result<Vec<u8>, String> {
    let path = find(main).ok_or("There is no PDF of this specification. LaTeX has to build it first.")?;
    let bytes = std::fs::read(&path).map_err(|e| format!("{} cannot be read: {e}", name(&path)))?;
    // LaTeX may have begun with the next one in the meantime.
    if !whole(&bytes, &bytes) {
        return Err(format!("LaTeX has not finished {}. Try again when it has.", name(&path)));
    }
    Ok(bytes)
}

/// The file beside the main one. A link that leads out of that directory is
/// not followed: what lies elsewhere is no part of the specification.
fn find(main: &Path) -> Option<PathBuf> {
    let path = main.with_extension("pdf");
    let (real, home) = (dunce::canonicalize(&path).ok()?, dunce::canonicalize(main.parent()?).ok()?);
    (real.starts_with(home) && real.is_file()).then_some(path)
}

fn name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// The first bytes of a file, and the last ones.
fn ends(file: &mut File, length: u64) -> std::io::Result<(Vec<u8>, Vec<u8>)> {
    let mut first = vec![0; HEAD.len()];
    file.read_exact(&mut first)?;
    file.seek(SeekFrom::Start(length.saturating_sub(TAIL as u64)))?;
    let mut last = Vec::new();
    file.take(TAIL as u64).read_to_end(&mut last)?;
    Ok((first, last))
}

/// Whether a file with these first and last bytes is a PDF from its start to
/// its end.
fn whole(first: &[u8], last: &[u8]) -> bool {
    let last = &last[last.len().saturating_sub(TAIL)..];
    first.starts_with(HEAD) && last.windows(LAST.len()).any(|w| w == LAST)
}

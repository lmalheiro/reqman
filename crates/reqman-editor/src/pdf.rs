//! The PDF of a specification, for whoever wants to take it along.
//!
//! It lies beside the main file, where the user's own tools leave it, and
//! where a build of the editor's puts it (`builds`). The editor hands on what
//! is there, and says how old that is.

// IMP-EDITOR.PDF-01: satisfy FDS-VIEW.DOWNLOAD-03 partial: steps 1 and 3, and the failures; the server sends it, and navigator.rs and store.rs of reqman-ui show it and save it
// IMP-EDITOR.NEWPDF-01: satisfy FDS-VIEW.BUILD-01 partial: of step 6, how the new PDF takes the place of the one before, and when another program keeps that open; builds.rs has the rest

use reqman_api as api;
use reqman_git::within;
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
    let path = find(main).ok_or("There is no PDF of this specification. Build it first.")?;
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
    let home = dunce::canonicalize(main.parent()?).ok()?;
    within(&home, &name(&path)).is_ok_and(|real| real.is_file()).then_some(path)
}

/// Where a new one goes, or why none can. A link there is followed within the
/// directory of the main file, as `find` follows it.
pub fn place(main: &Path) -> Result<PathBuf, String> {
    let path = main.with_extension("pdf");
    let home = main.parent().and_then(|dir| dunce::canonicalize(dir).ok()).unwrap_or_default();
    let to = within(&home, &name(&path)).map_err(|_| {
        format!("{} is a link that leads out of the main file's directory, where reqman writes nothing", name(&path))
    })?;
    if to.is_dir() {
        return Err(format!("{} is a directory", name(&path)));
    }
    // On Linux, nobody sees the file that this makes.
    let dir = to.parent().unwrap_or(&home);
    let taken = tempfile::tempfile_in(dir);
    taken.map_err(|e| format!("The directory of the main file takes no new {}: {e}", name(&path)))?;
    Ok(to)
}

/// Puts the PDF at `from` in the place of the one at `to`, in one step: whoever
/// opens that meanwhile gets the old one or the new one, and whole. It counts
/// as written at `at`.
pub fn put(from: &Path, to: &Path, at: SystemTime) -> std::io::Result<()> {
    let mut beside = tempfile::Builder::new();
    beside.prefix(".reqman-").suffix(".pdf");
    #[cfg(unix)]
    {
        // For whom the user's other new files are.
        use std::os::unix::fs::PermissionsExt;
        beside.permissions(std::fs::Permissions::from_mode(0o666));
    }
    let mut beside = beside.tempfile_in(to.parent().unwrap_or(to))?;
    std::io::copy(&mut File::open(from)?, &mut beside)?;
    beside.as_file().set_modified(at)?;
    if let Ok(old) = to.metadata() {
        beside.as_file().set_permissions(old.permissions())?;
    }
    beside.persist(to).map(|_| ()).map_err(|e| e.error)
}

/// Whether another program has a file open, so that Windows lets nobody put
/// another one in its place. Elsewhere, that keeps nobody from it.
#[cfg(windows)]
pub fn open_elsewhere(file: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    // It is shared with nobody, is locked in part, or is mapped into memory.
    const TAKEN: [i32; 3] = [32, 33, 1224];
    let alone = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(file);
    alone.is_err_and(|e| e.raw_os_error().is_some_and(|code| TAKEN.contains(&code)))
}

#[cfg(not(windows))]
pub fn open_elsewhere(_: &Path) -> bool {
    false
}

pub fn name(path: &Path) -> String {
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

/// Whether the PDF at a path is whole.
pub fn is_whole(path: &Path) -> bool {
    let read = || -> std::io::Result<_> {
        let mut file = File::open(path)?;
        let length = file.metadata()?.len();
        ends(&mut file, length)
    };
    read().is_ok_and(|(first, last)| whole(&first, &last))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    // IMP-TEST.NEWPDF-01: satisfy TC-VIEW.BUILDPDF-01 partial: of step 11, that the PDF waits for the program that has it open, on Windows; the time of step 1, and what keeps a PDF from its place
    #[test]
    fn a_new_pdf_takes_the_place_of_the_old_one_as_of_its_sources() {
        let dir = tempfile::tempdir().unwrap();
        let (main, new) = (dir.path().join("doc/main.tex"), dir.path().join("new"));
        std::fs::create_dir(dir.path().join("doc")).unwrap();
        std::fs::write(&main, "").unwrap();
        std::fs::write(&new, "%PDF-1.5\nnew\n%%EOF\n").unwrap();
        let to = place(&main).unwrap();
        let at = SystemTime::now() - Duration::from_secs(60);
        put(&new, &to, at).unwrap();
        assert_eq!(look(&main, Some(at)).map(|pdf| pdf.state), Some(api::PdfState::Current));
        assert_eq!(look(&main, Some(at + Duration::from_secs(1))).map(|pdf| pdf.state), Some(api::PdfState::Behind));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |file: &Path| file.metadata().unwrap().permissions().mode() & 0o777;
            assert_eq!(mode(&to), mode(&main), "who may read it");
            std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o640)).unwrap();
            put(&new, &to, at).unwrap();
            assert_eq!(mode(&to), 0o640);
        }
        put(&new, &to, at).unwrap();
        assert_eq!(std::fs::read_dir(dir.path().join("doc")).unwrap().count(), 2, "nothing else stays");
        assert!(is_whole(&to) && !is_whole(&main) && !open_elsewhere(&to));

        std::fs::remove_file(&to).unwrap();
        std::fs::create_dir(&to).unwrap();
        assert_eq!(place(&main), Err("main.pdf is a directory".to_string()));
    }

    #[test]
    #[cfg(windows)]
    fn a_pdf_that_another_program_has_open_is_known() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.pdf");
        std::fs::write(&file, "%PDF-").unwrap();
        // As a program that shows it does.
        let shows = std::fs::OpenOptions::new().read(true).share_mode(1).open(&file).unwrap();
        assert!(open_elsewhere(&file) && put(&file, &file, SystemTime::now()).is_err());
        drop(shows);
        assert!(!open_elsewhere(&file));
        // What nobody may write is not open, and does not come free.
        let mut nobody = file.metadata().unwrap().permissions();
        nobody.set_readonly(true);
        std::fs::set_permissions(&file, nobody).unwrap();
        assert!(!open_elsewhere(&file));
    }

    #[test]
    #[cfg(unix)]
    fn a_link_that_leads_out_takes_no_pdf() {
        let dir = tempfile::tempdir().unwrap();
        let doc = dir.path().join("doc");
        std::fs::create_dir(&doc).unwrap();
        std::fs::write(doc.join("main.tex"), "").unwrap();
        std::fs::write(dir.path().join("mine"), "Something of the user's.").unwrap();
        std::os::unix::fs::symlink("../mine", doc.join("main.pdf")).unwrap();
        let why = place(&doc.join("main.tex")).unwrap_err();
        assert!(why.starts_with("main.pdf is a link that leads out of"), "{why}");
        // Within the directory, it leads to where the PDF goes.
        std::fs::remove_file(doc.join("main.pdf")).unwrap();
        std::fs::create_dir(doc.join("out")).unwrap();
        std::os::unix::fs::symlink("out/main.pdf", doc.join("main.pdf")).unwrap();
        let to = place(&doc.join("main.tex")).unwrap();
        assert_eq!(to, dunce::canonicalize(&doc).unwrap().join("out/main.pdf"));
    }
}

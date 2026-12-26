//! What a build of the PDF takes of the specification, as it is now: its
//! sources, the markers in its code, and which artifact or section each line
//! belongs to.

// IMP-EDITOR.ORDER-01: satisfy FDS-VIEW.BUILD-01 partial: of step 2, the files read again; of step 4, the markers with their addresses; of the failures, whose line is whose; of the confinement, the files above the main file's directory

use super::narrative::lines;
use super::{Answer, Session, refuse};
use crate::bench::{open_to, visible};
use crate::builds::{Marker, Order, Places, Stretch};
use crate::overview::kind;
use crate::problems;
use reqman_api::Spot;
use reqman_import::source;
use std::collections::BTreeSet;
use std::ops::Range;
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

impl Session {
    /// Reads the sources again for a build of the PDF. It takes them as they
    /// were at `at`, which was before.
    pub fn order(&mut self, at: SystemTime) -> Answer<Order> {
        self.refresh();
        if let Some(why) = &self.trouble {
            return Err(refuse(format!("The sources cannot be read as they are now: {why}")));
        }
        let mut project = self.project();
        project.others = self.above(&project.directory);
        Ok(Order {
            at,
            project,
            main: self.main.clone(),
            files: self.now.files.clone(),
            markers: self.markers(),
            places: self.places(),
        })
    }

    /// The implementation markers of the code, each as the toolchain's
    /// post-processor finds it, with the address of its line.
    fn markers(&self) -> Vec<Marker> {
        let address = self.repo.as_ref().and_then(|repo| {
            let revision = repo.branch().or_else(|| repo.rev_parse("HEAD").ok())?;
            reqman_code::address(&repo.origin()?, &revision)
        });
        let marked = self.now.citations.iter().filter_map(|c| Some((c, c.marker.as_ref()?)));
        marked
            .map(|(c, marker)| Marker {
                id: marker.id.to_string(),
                target: c.cited.to_string(),
                kind: kind(marker.rel).to_string(),
                address: address.as_ref().map(|a| a.replace("{line}", &c.line.to_string()).replace("{path}", &c.file)),
                shown: match &marker.note {
                    Some(note) => format!("{} ({}:{}) -- {note}", marker.id, c.file, c.line),
                    None => format!("{} ({}:{})", marker.id, c.file, c.line),
                },
            })
            .collect()
    }

    /// Whose the lines of the sources are.
    fn places(&self) -> Places {
        let (files, st) = (&self.now.files, self.now.state());
        let mut out: Vec<Stretch> = Vec::new();
        let mut add = |file: &str, at: &Range<usize>, name: String, spot: Spot| {
            let lines = files.get(file).map(|text| lines(text, at)).unwrap_or_default();
            out.push(Stretch { file: file.to_string(), lines, name, spot });
        };
        for (key, (file, found)) in &self.now.found {
            add(file, &found.span, found.parts.id.clone(), Spot::Artifact(key.to_string()));
        }
        for (section, heading) in &self.now.imported.section_places {
            let Some(own) = self.now.own.get(heading) else { continue };
            let passages = own.passages.iter().map(|p| (&p.file, &p.span));
            for (file, at) in std::iter::once((&heading.file, &own.title)).chain(passages) {
                add(file, at, problems::in_section(section, st), Spot::Section(section.clone()));
            }
        }
        Places(out)
    }

    /// The files that the sources name above the main file's directory, such
    /// as a picture that two documents share. LaTeX may read those beside the
    /// main file, and in the directories of packages, without that.
    fn above(&self, directory: &Path) -> Vec<PathBuf> {
        let mut named: BTreeSet<PathBuf> = self.now.files.keys().map(|name| self.root.join(name)).collect();
        for text in self.now.files.values() {
            let text = source::mask_comments(text);
            named.extend(ups(&text).filter_map(|name| climb(directory, name)));
        }
        named.retain(|path| path.starts_with(&self.root) && !path.starts_with(directory));
        let mut out = Vec::new();
        for path in named {
            if let Some(at) = open_to(&self.root, &path) {
                match at.is_dir() {
                    true => out.extend(visible(&self.root, vec![at])),
                    false => out.push(at),
                }
            }
            // LaTeX finds a file without its ending, too.
            let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else { continue };
            let Some(dir) = open_to(&self.root, dir) else { continue };
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                if Path::new(&entry.file_name()).file_stem() == Some(name) {
                    out.extend(open_to(&self.root, &entry.path()).filter(|at| at.is_file()));
                }
            }
        }
        out
    }
}

/// The names in a text that begin with a step up, such as `../figures/a`.
fn ups(text: &str) -> impl Iterator<Item = &str> {
    let ends = |c: char| c.is_whitespace() || matches!(c, '{' | '}' | '[' | ']' | '(' | ')' | ',' | '=' | '"' | '\\');
    text.split(ends).filter(|name| name.starts_with("../") || name.starts_with("./.."))
}

/// Where a name leads from a directory, without a look at the disk.
fn climb(from: &Path, name: &str) -> Option<PathBuf> {
    let mut out = from.to_path_buf();
    for part in Path::new(name).components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => out.pop().then_some(())?,
            Component::Normal(part) => out.push(part),
            _ => return None,
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_above_the_document_is_found_in_its_sources() {
        let text = "\\graphicspath{{../figures/}{./pictures/}}\n\\includegraphics[width=5cm]{../../shared/a.b}\n\
                    \\input ../more % and so on\n\\newcommand{\\there}{\"../in quotes\"} 1../2 a../b";
        assert_eq!(ups(text).collect::<Vec<_>>(), ["../figures/", "../../shared/a.b", "../more", "../in"]);
        let from = Path::new("/spec/docs/one");
        assert_eq!(climb(from, "../figures/"), Some(PathBuf::from("/spec/docs/figures")));
        assert_eq!(climb(from, "./../../a.b"), Some(PathBuf::from("/spec/a.b")));
        assert_eq!(climb(Path::new("/"), "../a"), None);
    }
}

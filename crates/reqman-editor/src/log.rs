//! What LaTeX says of its work: the error that stops it, the references that
//! lead nowhere, and the pages that it has come to.
//!
//! It says so in lines that people were to read. The bench has it name an
//! error by its file and line, and write whole lines (`bench`).

use crate::problems::sentence;
use std::path::Path;

/// What stopped LaTeX, or what it passed over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    /// The file that it was reading, as it names that, and the line.
    pub place: Option<(String, u32)>,
    /// In words, without a full stop.
    pub message: String,
    /// The first word of an argument that has no end. LaTeX read on from
    /// there, and names the line where it gave up.
    pub runaway: Option<String>,
}

/// The message where LaTeX has read all there is, and looks for more on the
/// terminal that nobody sits at.
pub const ENDLESS: &str = "LaTeX has read all there is, and something in it does not end";

/// The files that hold LaTeX's own language, and in which it names an error by
/// the line: those of a project, those of a package, and those that LaTeX
/// writes for its next pass.
const KINDS: &[&str] = &[
    ".tex", ".sty", ".cls", ".fd", ".def", ".tikz", ".cfg", ".clo", ".ldf", ".aux", ".toc", ".lof", ".lot", ".out",
    ".bbl", ".ind",
];

/// The file, the line and the message of `FILE:LINE: MESSAGE`.
fn position(line: &str) -> Option<(&str, u32, &str)> {
    line.match_indices(':').find_map(|(i, _)| {
        let (number, message) = line[i + 1..].split_once(": ")?;
        Some((&line[..i], number.parse().ok()?, message.trim())).filter(|(file, ..)| !file.trim().is_empty())
    })
}

/// The errors of a log, in the order in which LaTeX met them.
pub fn faults(log: &str) -> Vec<Fault> {
    let lines: Vec<&str> = log.lines().collect();
    (0..lines.len()).filter_map(|at| fault_at(&lines, at)).collect()
}

/// The first of them.
pub fn fault(log: &str) -> Option<Fault> {
    let lines: Vec<&str> = log.lines().collect();
    (0..lines.len()).find_map(|at| fault_at(&lines, at))
}

/// The error that a line of a log begins to tell of, if it does.
fn fault_at(lines: &[&str], at: usize) -> Option<Fault> {
    let line = lines[at];
    // pdfTeX's own, as for a picture that it cannot read.
    if let Some(told) = line.strip_prefix("!pdfTeX error: ") {
        let named = told.split_once(" (file ").and_then(|(_, rest)| rest.split_once("): "));
        let message = match named {
            Some((file, why)) => format!("LaTeX stops at the file `{file}`: {}", why.trim_end_matches('.')),
            None => told.split_once(": ").map_or(told, |(_, why)| why).trim_end_matches('.').to_string(),
        };
        return Some(Fault { place: None, message, runaway: None });
    }
    let (place, message) = match position(line) {
        Some((file, number, message)) if KINDS.iter().any(|kind| file.ends_with(kind)) => {
            (Some((file.to_string(), number)), message)
        }
        _ => (None, line.strip_prefix("! ")?.trim()),
    };
    // It ends over the one before.
    if message.starts_with("==> ") {
        return None;
    }
    let message = message.trim_end_matches('.').replace("\\\\", "\\");
    // LaTeX shows how far it had read: up to what it does not know.
    let context = || lines[at + 1..].iter().find(|l| !l.trim().is_empty()).map(|l| l.trim_end()).unwrap_or_default();
    if message == "Undefined control sequence" {
        let name = context().rfind('\\').map(|p| context()[p..].trim().to_string()).unwrap_or_default();
        return Some(Fault { place, message: format!("LaTeX does not know `{name}`"), runaway: None });
    }
    // It reads what stands on its command line, and there the file is all.
    if message == "Emergency stop" && context().starts_with("<*>") {
        return Some(Fault { place, message: ENDLESS.to_string(), runaway: None });
    }
    // An argument that does not end goes on as far as LaTeX reads. It starts
    // with what LaTeX shows of it.
    let runaway = at.checked_sub(2).filter(|&i| lines[i].starts_with("Runaway ")).map(|i| lines[i + 1]);
    if let Some(text) = runaway {
        let first: String = text.trim_start_matches('{').chars().take_while(|c| !c.is_whitespace()).take(40).collect();
        let message = format!("An argument has no closing brace. {message}");
        return Some(Fault { place, message, runaway: Some(first).filter(|word| !word.is_empty()) });
    }
    Some(Fault { place, message: sentence(&message), runaway: None })
}

/// Which file LaTeX ended at, from what it said there: `PROGRAM: FILE: WHY`. It
/// had found the file, and the system did not let it open it.
pub fn refused(said: &str, root: &Path) -> Option<String> {
    let (named, _) = said.lines().rev().find(|l| !l.trim().is_empty())?.rsplit_once(": ")?;
    let file = Path::new(named.split_once(": ").map_or(named, |(_, file)| file));
    let name = file.strip_prefix(root).unwrap_or(file).display();
    file.symlink_metadata().ok()?;
    Some(format!(
        "LaTeX may not open `{name}`. The file, or what it links to, lies outside of the project, or is hidden there"
    ))
}

/// The end of a log that says nothing of an error.
pub fn last(log: &str) -> String {
    let last = log.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.trim()).unwrap_or_default();
    format!("LaTeX stopped: {last}")
}

/// What the document refers to and does not have, each once, in the order of
/// the document: the labels, and the entries of a bibliography.
pub fn undefined(log: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in log.lines().filter(|l| l.contains(" Warning: ") && l.contains(" undefined")) {
        let named = ["Reference `", "reference `", "Citation `"].iter().find_map(|word| line.split_once(word));
        let name = named.and_then(|(_, rest)| Some(rest.split_once('\'')?.0.to_string()));
        out.extend(name.filter(|name| !out.contains(name)));
    }
    out
}

/// Counts the pages that LaTeX has set, from what it prints on its way. It
/// opens a bracket for each, with the number of the page.
#[derive(Debug, Default)]
pub struct Pages {
    pub count: u32,
    /// How the line at hand begins.
    line: Vec<u8>,
    /// Whether this line shows words of the document that do not fit into a
    /// line, or that leave one too empty. They may hold brackets, too.
    words: bool,
    last: u8,
}

impl Pages {
    /// Takes what LaTeX has printed since.
    pub fn read(&mut self, bytes: &[u8]) {
        for &b in bytes {
            if b == b'\n' {
                self.words = self.line == b"Overfull " || self.line == b"Underfull";
                self.line.clear();
            } else if self.line.len() < 9 {
                self.line.push(b);
            }
            self.count += u32::from(b.is_ascii_digit() && self.last == b'[' && !self.words);
            self.last = b;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_is_read_from_the_path_of_any_system() {
        let place =
            |line: &str| position(line).map(|(file, line, message)| (file.to_string(), line, message.to_string()));
        let named = |file: &str| Some((file.to_string(), 12, "Undefined control sequence.".to_string()));
        for file in ["./docs/a.tex", "/tmp/a b/docs/a.tex", "D:/spec/docs/a.tex", "D:\\spec\\docs/a.tex"] {
            assert_eq!(place(&format!("{file}:12: Undefined control sequence.")), named(file));
        }
        assert_eq!(place("Package a Info: loaded at 12: yes"), None);
    }

    #[test]
    fn an_error_is_told_with_its_file_and_line() {
        let found = |log: &str| fault(log).unwrap();
        let unknown = found(
            "LaTeX Warning: Reference `a' on page 1 undefined on input line 3.\n\n\
             /tmp/tree/docs/a.tex:7: Undefined control sequence.\nl.7 A word and \\wrod\n                      .\n\
             !  ==> Fatal error occurred, no output PDF file produced!\n",
        );
        assert_eq!(unknown.place, Some(("/tmp/tree/docs/a.tex".to_string(), 7)));
        assert_eq!(unknown.message, "LaTeX does not know `\\wrod`");

        let open =
            found("Runaway argument?\n{Two words \\par \n./a.tex:9: Paragraph ended before \\emph  was complete.\n");
        assert_eq!((open.runaway.as_deref(), open.place), (Some("Two"), Some(("./a.tex".to_string(), 9))));

        let picture = found("!pdfTeX error: pdflatex (file ./a.png): libpng: internal error\n ==> Fatal error\n");
        let told = "LaTeX stops at the file `./a.png`: libpng: internal error";
        assert_eq!((picture.place, picture.message.as_str()), (None, told));
        assert_eq!(fault("This is pdfTeX\nOutput written on a.pdf (3 pages, 9 bytes).\n"), None);
    }

    #[test]
    fn the_errors_that_latex_goes_on_after_are_all_told() {
        let log = "./a.tex:3: Missing number, treated as zero.\n<to be read again> \n                   \\protect \n\
                   ./a.tex:5: Undefined control sequence.\nl.5 \\wrod\n          \n\
                   ! Emergency stop.\n<*> a.tex\n        \n!  ==> Fatal error occurred, no output PDF file produced!\n";
        let told: Vec<String> = faults(log).into_iter().map(|f| f.message).collect();
        assert_eq!(told, ["Missing number, treated as zero", "LaTeX does not know `\\wrod`", ENDLESS]);
        assert_eq!(fault(log), faults(log).first().cloned());
    }

    #[test]
    fn what_leads_nowhere_is_named_once() {
        let log = "LaTeX Warning: Reference `fig:a' on page 3 undefined on input line 12.\n\
                   LaTeX Warning: Hyper reference `req:ABC-X-01' on page 3 undefined on input line 13.\n\
                   LaTeX Warning: Reference `fig:a' on page 4 undefined on input line 20.\n\
                   Package natbib Warning: Citation `knuth' on page 4 undefined on input line 21.\n\
                   LaTeX Warning: There were undefined references.\n\
                   LaTeX Warning: Label `fig:b' multiply defined.\n";
        assert_eq!(undefined(log), ["fig:a", "req:ABC-X-01", "knuth"]);
    }

    #[test]
    fn the_pages_are_counted_as_latex_prints_them() {
        let printed = "LaTeX2e <2025-11-01>\n(./a.tex [Loading a file] (./a.aux) [1{/usr/a.map}] [2]\n\
                       Overfull \\hbox (12.0pt too wide) in paragraph at lines 5--6\n[]\\T1/cmr/m/n/10 As in [3] and [4]\n\
                       [3 <./a.png>]\n[4] [5.1]";
        let mut pages = Pages::default();
        // It comes in pieces.
        for piece in printed.as_bytes().chunks(7) {
            pages.read(piece);
        }
        assert_eq!(pages.count, 5);
    }
}

//! Where an artifact stands in the document: the places that the sections
//! offer, and a move from one place to another.

// IMP-IMPORT.ARRANGE-01: satisfy FDS-EDIT.ARRANGE-01 partial: steps 1 to 3, on the texts of the files; the session of reqman-editor writes them, and outline.rs of reqman-ui shows the places

use crate::narrative::{Own, after_labels, only_labels, passage, title, with_comment};
use crate::source::{Found, cut, line_start, mask_comments, put};
use crate::{Place, latex};
use std::collections::BTreeMap;
use std::ops::Range;

const HEADINGS: [&str; 4] = ["chapter", "section", "subsection", "subsubsection"];

// IMP-IMPORT.ELSEWHERE-01: satisfy FDS-INTEROP.ELSEWHERE-01 partial: step 1 on the names of the inputs; names.rs of reqman-git follows the links behind them
/// The path of a file that a document inputs, whose main file is `main`: from
/// the project's directory, as that of the main file. None for a name that
/// leads out of that directory, to another drive, or to another machine, as
/// `//host/share/file` does on Windows: whoever wrote the document could have
/// reqman look there.
pub(crate) fn input_path(main: &str, name: &str) -> Option<String> {
    let name = if name.ends_with(".tex") { name.to_string() } else { format!("{name}.tex") };
    if name.starts_with(['/', '\\']) || name.as_bytes().get(1) == Some(&b':') {
        return None;
    }
    let mut parts: Vec<&str> = main.split('/').collect();
    parts.pop();
    for part in name.split('/') {
        match part {
            "" | "." => {}
            ".." => drop(parts.pop()?),
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// What each section has of its own in the files, by the place of its heading.
/// The text of a section goes on in the files that it inputs, so that of a
/// chapter whose sections are in a file of their own ends in that file, before
/// the first of them: there goes an artifact that is added at its end.
pub fn sections(main: &str, files: &BTreeMap<String, String>) -> BTreeMap<Place, Own> {
    let mut walk = Walk { main, files, open: None, sections: BTreeMap::new() };
    walk.read(main);
    walk.close();
    walk.sections
}

/// A reading of a document from heading to heading.
struct Walk<'a> {
    main: &'a str,
    files: &'a BTreeMap<String, String>,
    open: Option<Under>,
    sections: BTreeMap<Place, Own>,
}

/// The text under a heading, as far as it is read.
struct Under {
    heading: Place,
    own: Own,
    /// Whether it says anything yet.
    says: bool,
    /// Whether it holds an artifact or a passage yet.
    begun: bool,
}

impl Walk<'_> {
    fn close(&mut self) {
        if let Some(under) = self.open.take() {
            self.sections.insert(under.heading, under.own);
        }
    }

    /// Takes a stretch of a file into the text under the last heading.
    fn stretch(&mut self, file: &str, text: &str, masked: &str, at: Range<usize>) {
        let words = masked[at.clone()].trim_end();
        if let (Some(under), false) = (&mut self.open, words.trim().is_empty()) {
            under.own.end = (file.to_string(), with_comment(text, at.start + words.len()));
            under.says |= !only_labels(words);
        }
    }

    /// Takes what stands between two of the lines that frame a section.
    fn between(&mut self, file: &str, text: &str, masked: &str, at: Range<usize>) {
        if let (Some(under), Some(p)) = (&mut self.open, passage(file, text, masked, at)) {
            under.own.passages.push(p);
            under.begun = true;
        }
    }

    /// Reads a file of the document. The answer is whether the document goes on
    /// after it.
    fn read(&mut self, file: &str) -> bool {
        const BEGIN: &str = "\\begin{document}";
        let Some(text) = self.files.get(file) else { return true };
        let masked = mask_comments(text);
        let mut from = match masked.find(BEGIN) {
            Some(p) if file == self.main => p + BEGIN.len(),
            _ => 0,
        };
        // Where the passage starts that is being read.
        let mut own = from;
        let (mut line, mut counted) = (1, 0);
        let mut i = from;
        while let Some(p) = masked[i..].find('\\') {
            let at = i + p;
            let Some((name, after)) = latex::macro_at(&masked, at) else { break };
            i = after.max(at + 1);
            let environment = || latex::arg(&masked, after).map(|(e, _)| e.trim());
            match name {
                name if HEADINGS.contains(&name) => {
                    self.stretch(file, text, &masked, from..at);
                    self.between(file, text, &masked, own..at);
                    self.close();
                    let end = if masked[after..].starts_with('*') { after + 1 } else { after };
                    let end = latex::opt_arg(&masked, end).map_or(end, |(_, e)| e);
                    let (inner, end) = latex::arg(&masked, end).unwrap_or(("", end));
                    line = latex::line_at(&text[counted..], at - counted, line);
                    counted = at;
                    let named = after_labels(&masked, end);
                    self.open = Some(Under {
                        heading: Place { file: file.to_string(), line },
                        own: Own {
                            end: (file.to_string(), with_comment(text, end)),
                            title: title(&masked, inner, end),
                            passages: Vec::new(),
                            start: (file.to_string(), with_comment(text, named)),
                        },
                        says: false,
                        begun: false,
                    });
                    (from, i, own) = (end, end, named);
                }
                "appendix" => {
                    self.stretch(file, text, &masked, from..at);
                    self.between(file, text, &masked, own..at);
                    self.close();
                    (from, own) = (i, i);
                }
                "input" | "include" => {
                    let Some((name, end)) = latex::arg(&masked, after) else { continue };
                    self.stretch(file, text, &masked, from..at);
                    self.between(file, text, &masked, own..at);
                    (from, i, own) = (end, end, end);
                    let then = (file.to_string(), with_comment(text, end));
                    if input_path(self.main, name.trim()).is_some_and(|path| !self.input(&path, then)) {
                        return false;
                    }
                }
                "begin" if environment() == Some("requirement") => {
                    self.between(file, text, &masked, own..at);
                    i = latex::environment(&masked, at, "requirement").map_or(i, |(_, _, end)| end);
                    own = i;
                    if let Some(under) = &mut self.open {
                        under.begun = true;
                    }
                }
                "end" if environment() == Some("document") => {
                    self.stretch(file, text, &masked, from..at);
                    self.between(file, text, &masked, own..at);
                    return false;
                }
                _ => {}
            }
        }
        self.stretch(file, text, &masked, from..masked.len());
        self.between(file, text, &masked, own..masked.len());
        true
    }

    /// Reads a file where another one inputs it, which goes on at `then`.
    fn input(&mut self, file: &str, then: (String, usize)) -> bool {
        if let Some(under) = self.open.as_mut().filter(|u| !u.begun)
            && let Some(text) = self.files.get(file)
        {
            under.own.start = (file.to_string(), first(text));
        }
        match &mut self.open {
            // The text goes on in the file: it is all that the heading has, or
            // it holds artifacts or sections.
            Some(under) if !under.says || self.files.get(file).is_some_and(|text| holds_parts(text)) => {
                let text = self.files.get(file).map_or("", String::as_str);
                under.own.end = (file.to_string(), first(text));
            }
            // A piece of the text, such as a figure.
            Some(_) => {
                let goes_on = self.read(file);
                if let Some(under) = &mut self.open {
                    under.own.end = then;
                }
                return goes_on;
            }
            None => {}
        }
        self.read(file)
    }
}

/// Whether a file holds a part of the document's structure.
fn holds_parts(text: &str) -> bool {
    let masked = mask_comments(text);
    masked.match_indices('\\').any(|(at, _)| match latex::macro_at(&masked, at) {
        Some(("begin", after)) => latex::arg(&masked, after).is_some_and(|(e, _)| e.trim() == "requirement"),
        Some((name, _)) => HEADINGS.contains(&name) || name == "input" || name == "include",
        None => false,
    })
}

/// Where an artifact goes that comes before all that a file says: under the
/// comment that opens the file.
fn first(text: &str) -> usize {
    let comment = text.split_inclusive('\n').take_while(|line| line.trim_start().starts_with('%'));
    text[..comment.map(str::len).sum::<usize>()].trim_end().len()
}

/// The lines that go with an environment when it moves: its own, the comment
/// right above it, unless that opens the file, and the one that ends its last
/// line.
fn lines_of(text: &str, found: &Found) -> Range<usize> {
    let own = found.span.start - line_start(text, found.span.start).map_or(0, str::len);
    let above = text[..own].split_inclusive('\n').rev().take_while(|line| line.trim_start().starts_with('%'));
    let start = match own - above.map(str::len).sum::<usize>() {
        0 => own,
        start => start,
    };
    start..with_comment(text, found.span.end)
}

/// Where an environment goes that is to stand right before this one.
pub fn before(text: &str, found: &Found) -> usize {
    text[..lines_of(text, found).start].trim_end().len()
}

/// Where an environment goes that is to stand right after this one.
pub fn after(text: &str, found: &Found) -> usize {
    lines_of(text, found).end
}

/// The file's text with an environment moved to the position `at`, or None if
/// it stands there already. Its lines keep their bytes.
pub fn shift(text: &str, found: &Found, at: usize) -> Option<String> {
    let lines = lines_of(text, found);
    let masked = mask_comments(text);
    if at < lines.start {
        let moves = !masked[at..lines.start].trim().is_empty();
        moves.then(|| put(&cut(text, &lines), at, &text[lines.clone()]))
    } else {
        let moves = at > lines.end && !masked[lines.end..at].trim().is_empty();
        moves.then(|| cut(&put(text, at, &text[lines.clone()]), &lines))
    }
}

/// The texts of two files, with an environment moved from the first to the
/// position `at` of the second. Its lines keep their bytes.
pub fn transfer(from: &str, found: &Found, to: &str, at: usize) -> (String, String) {
    let lines = lines_of(from, found);
    (cut(from, &lines), put(to, at, &from[lines.clone()]))
}

#[cfg(test)]
mod tests {
    // IMP-TEST.PLACES-01: satisfy TC-EDIT.PLACE-01 partial: steps 1 and 5, on texts alone

    use super::*;
    use crate::source::{Layout, Parts, find, insert};

    /// A document in which each section lies in another way.
    fn document() -> BTreeMap<String, String> {
        let main = r"\titleformat{\chapter}{\Large}
\begin{document}
\maketitle
\chapter{Plain} % its text is here
\label{ch:plain}
Words. % the last ones

% ---- the next one
\chapter{Parts}
\label{ch:parts}

\input{parts}

\chapter{Words}
\input{words}
\chapter{Nothing yet}
\input{empty}

\chapter{Figure}
See below.
\input{figure}

\chapter{Two}
\input{two-a}
\input{two-b}
\section*{Last}
\appendix
More words.
\end{document}
";
        let parts = r"% What the parts are.
% By their domains.
\section{First}
\begin{requirement}{ABC-A-01}{A}
\end{requirement} % done

\section[Short]{Second, \emph{with} braces}
";
        let two = r"\begin{requirement}{ABC-B-01}{B}
\section{Not one}
\end{requirement}
";
        let texts = [
            ("doc/main.tex", main),
            ("doc/parts.tex", parts),
            ("doc/words.tex", "Only words.\n"),
            ("doc/empty.tex", "% Nothing.\n"),
            ("doc/figure.tex", "\\begin{figure}\\end{figure}\n"),
            ("doc/two-a.tex", two),
            ("doc/two-b.tex", "\\section{Under two}\nWords.\n"),
        ];
        texts.map(|(path, text)| (path.to_string(), text.to_string())).into()
    }

    #[test]
    fn a_section_ends_where_its_last_words_are() {
        let files = document();
        let sections = sections("doc/main.tex", &files);
        // What stands before each end, in its file, back to the line's start.
        let ends: Vec<(&str, u32, &str, &str)> = sections
            .iter()
            .map(|(heading, own)| {
                let (file, at) = &own.end;
                let last = files[file].get(..*at).unwrap().rsplit('\n').next().unwrap();
                (heading.file.as_str(), heading.line, file.as_str(), last)
            })
            .collect();
        assert_eq!(
            ends,
            [
                ("doc/main.tex", 4, "doc/main.tex", "Words. % the last ones"),
                // The sections are in another file: before the first of them.
                ("doc/main.tex", 9, "doc/parts.tex", "% By their domains."),
                ("doc/main.tex", 14, "doc/words.tex", "Only words."),
                ("doc/main.tex", 16, "doc/empty.tex", "% Nothing."),
                ("doc/main.tex", 19, "doc/main.tex", "\\input{figure}"),
                ("doc/main.tex", 23, "doc/two-b.tex", ""),
                ("doc/main.tex", 26, "doc/main.tex", "\\section*{Last}"),
                ("doc/parts.tex", 3, "doc/parts.tex", "\\end{requirement} % done"),
                ("doc/parts.tex", 7, "doc/parts.tex", "\\section[Short]{Second, \\emph{with} braces}"),
                ("doc/two-b.tex", 1, "doc/two-b.tex", "Words."),
            ]
        );
        // Its own words may stand in a file that it inputs.
        let figure = &sections[&Place { file: "doc/main.tex".into(), line: 19 }].passages;
        let files: Vec<&str> = figure.iter().map(|p| p.file.as_str()).collect();
        assert_eq!(files, ["doc/main.tex", "doc/figure.tex"]);
    }

    const FILE: &str = "% What this file holds.
\\begin{requirement}{ABC-A-01}{A}
\\end{requirement} % a

\\section{S}
Words.

  % Why b.
  % And why.
  \\begin{requirement}{ABC-B-01}{B}
    It is  so.
  \\end{requirement}

% ---- the last one

\\begin{requirement}{ABC-C-01}{C}
\\end{requirement}
";

    fn order(text: &str) -> Vec<String> {
        find(text).unwrap().into_iter().map(|f| f.parts.id).collect()
    }

    #[test]
    fn an_artifact_moves_with_its_own_lines() {
        let found = find(FILE).unwrap();
        let [a, b, c] = found.as_slice() else { panic!() };
        let own =
            "  % Why b.\n  % And why.\n  \\begin{requirement}{ABC-B-01}{B}\n    It is  so.\n  \\end{requirement}\n";

        let first = shift(FILE, b, before(FILE, a)).unwrap();
        assert_eq!(order(&first), ["ABC-B-01", "ABC-A-01", "ABC-C-01"]);
        assert_eq!(
            first,
            format!("% What this file holds.\n\n{own}\n{}", &FILE.replace(&format!("{own}\n"), "")[24..])
        );

        let last = shift(FILE, b, after(FILE, c)).unwrap();
        assert_eq!(last, format!("{}\n{own}", FILE.replace(&format!("{own}\n"), "")));

        // The comment that opens the file stays, and the one that ends the
        // artifact's last line goes.
        let down = shift(FILE, a, after(FILE, b)).unwrap();
        assert_eq!(order(&down), ["ABC-B-01", "ABC-A-01", "ABC-C-01"]);
        assert!(down.starts_with("% What this file holds.\n\n\\section{S}"), "{down}");
        assert!(down.contains("{ABC-A-01}{A}\n\\end{requirement} % a\n\n% ---- the last one\n"), "{down}");

        // Moved about, no line is lost. A comment that stands apart stays.
        let found = find(&last).unwrap();
        let back = shift(&last, &found[2], before(&last, &found[1])).unwrap();
        assert_eq!(order(&back), order(FILE));
        assert!(back.contains("% ---- the last one\n\n  % Why b."), "{back}");
        let lines = |text: &str| {
            let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
            lines.sort();
            lines
        };
        assert_eq!(lines(&back), lines(FILE));
    }

    #[test]
    fn a_new_artifact_parts_no_other_from_its_comment() {
        let new = Parts { id: "ABC-N-01".into(), title: "N".into(), body: "New.".into(), ..Default::default() };
        let own = "\n\n  % Why b.\n  % And why.\n  \\begin{requirement}{ABC-B-01}{B}\n";
        let b = &find(FILE).unwrap()[1];
        for (at, among) in [(before(FILE, b), 1), (after(FILE, b), 2)] {
            let text = insert(FILE, at, &new, &Layout::default());
            assert_eq!(order(&text)[among], "ABC-N-01", "{text}");
            assert!(text.contains(own), "{text}");
        }
    }

    #[test]
    fn an_artifact_that_stands_there_already_does_not_move() {
        let found = find(FILE).unwrap();
        for (i, at) in [(2, after(FILE, &found[1])), (1, before(FILE, &found[2]))] {
            assert_eq!(shift(FILE, &found[i], at), None);
        }
        for f in &found {
            assert_eq!(shift(FILE, f, before(FILE, f)), None);
            assert_eq!(shift(FILE, f, after(FILE, f)), None);
        }
    }

    #[test]
    fn an_artifact_moves_to_another_file() {
        let found = find(FILE).unwrap();
        let (from, to) = transfer(FILE, &found[1], "\\section{T}\nWords.\n\\section{U}\n", 18);
        assert_eq!(order(&from), ["ABC-A-01", "ABC-C-01"]);
        assert_eq!(
            to,
            "\\section{T}\nWords.\n\n  % Why b.\n  % And why.\n  \\begin{requirement}{ABC-B-01}{B}\n    It is  so.\n  \
             \\end{requirement}\n\n\\section{U}\n"
        );
        // The last artifact of a file, and the first of another.
        let alone = "\\begin{requirement}{ABC-D-01}{D}\n\\end{requirement}\n";
        let (from, to) = transfer(alone, &find(alone).unwrap()[0], "", 0);
        assert_eq!((from.trim(), to.as_str()), ("", alone));
    }
}

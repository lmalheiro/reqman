//! The text that a section has of its own: the title in its heading, and its
//! passages, which are what stands between the lines that frame it. An edit
//! rewrites one of them in place.

// IMP-IMPORT.NARRATIVE-01: satisfy FDS-EDIT.NARRATIVE-01 partial: steps 1, 5 and 6 on the texts of the files, with the invariants; arrange.rs reads the frame, and the session of reqman-editor checks and writes the edit

use crate::latex;
use crate::source::{Stop, Within, content, cut, fold, line_start, mask_comments, put, stops};
use std::collections::BTreeMap;
use std::ops::Range;

/// What a section has of its own in the files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Own {
    /// Where an artifact goes that is added at its end: the file, and the
    /// position in it.
    pub end: (String, usize),
    /// The title, in the file of the heading, without the braces around it.
    pub title: Range<usize>,
    /// In the order of the document.
    pub passages: Vec<Passage>,
    /// Where the first words go of a section that has no passage.
    pub start: (String, usize),
}

impl Own {
    /// What LaTeX stops at in the title and in the passages of a section whose
    /// heading stands in the file `home`, each with its file. A passage that
    /// is no text of its own is left out: what opens in it closes elsewhere.
    pub fn stops(&self, home: &str, files: &BTreeMap<String, String>) -> Vec<(String, Stop)> {
        let passages = self.passages.iter().filter(|p| p.whole).map(|p| (p.file.as_str(), p.span.clone()));
        let texts = std::iter::once((home, self.title.clone())).chain(passages);
        let found = texts.filter_map(|(file, at)| Some((file, stops(files.get(file)?, at, Within::Section))));
        found.flat_map(|(file, all)| all.into_iter().map(|s| (file.to_string(), s))).collect()
    }
}

/// A run of lines between two of those that frame a section: its heading, its
/// artifacts, the inputs of other files, and the headings of its subsections.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passage {
    pub file: String,
    /// From its first character that is no space to its last one, with the
    /// comment that ends its last line.
    pub span: Range<usize>,
    /// Whether what opens in it closes in it. A part of a list that an
    /// artifact stands in is no text of its own.
    pub whole: bool,
}

/// The passage of a file that lies in a range, if that says anything.
pub(crate) fn passage(file: &str, text: &str, masked: &str, at: Range<usize>) -> Option<Passage> {
    let held = &masked[at.clone()];
    if held.trim().is_empty() || only_labels(held) {
        return None;
    }
    let start = at.start + held.len() - held.trim_start().len();
    let end = with_comment(text, at.start + held.trim_end().len());
    Some(Passage { file: file.to_string(), span: start..end, whole: closes(&masked[start..end]) })
}

/// The end of the line of `at` if a comment ends that line, and otherwise
/// `at`.
pub(crate) fn with_comment(text: &str, at: usize) -> usize {
    let rest = text[at..].split('\n').next().unwrap_or_default();
    if rest.trim_start().starts_with('%') { at + rest.trim_end().len() } else { at }
}

/// The position after the labels that name what stands right before `at`.
pub(crate) fn after_labels(masked: &str, mut at: usize) -> usize {
    loop {
        let rest = &masked[at..];
        let next = at + rest.len() - rest.trim_start().len();
        let Some(("label", after)) = latex::macro_at(masked, next) else { return at };
        let Some((_, end)) = latex::arg(masked, after) else { return at };
        at = end;
    }
}

/// Whether a passage says nothing but what others may call the heading above
/// it.
pub(crate) fn only_labels(masked: &str) -> bool {
    masked[after_labels(masked, 0)..].trim().is_empty()
}

/// Whether each environment and each brace that a text opens closes in it,
/// and none closes that it did not open.
fn closes(masked: &str) -> bool {
    let bytes = masked.as_bytes();
    let mut open: Vec<Option<&str>> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                let Some((name, after)) = latex::macro_at(masked, i) else { return false };
                i = after;
                if !matches!(name, "begin" | "end") {
                    continue;
                }
                let Some((env, end)) = latex::arg(masked, after) else { return false };
                i = end;
                if name == "end" {
                    if open.pop() != Some(Some(env)) {
                        return false;
                    }
                } else if verbatim(env) {
                    let Some(p) = masked[end..].find(&format!("\\end{{{env}}}")) else { return false };
                    i = end + p + "\\end{}".len() + env.len();
                } else {
                    open.push(Some(env));
                }
                continue;
            }
            b'{' => open.push(None),
            b'}' if open.pop() != Some(None) => return false,
            _ => {}
        }
        i += 1;
    }
    open.is_empty()
}

/// Whether an environment shows its text as it is written.
pub(crate) fn verbatim(env: &str) -> bool {
    matches!(env.trim_end_matches('*'), "verbatim" | "lstlisting")
}

/// The file's text with other words in the place of a passage. Its long lines
/// are folded, as those of a body are, but for what shows as it is written. A
/// passage without words goes, with one of the blank lines around it.
pub fn rewrite(text: &str, span: &Range<usize>, words: &str) -> String {
    let old = &text[span.clone()];
    let words = as_written(words.trim(), old, text);
    if words == old {
        return text.to_string();
    }
    if words.is_empty() {
        return cut(text, &(line_start(text, span.start).map_or(span.start, |l| span.start - l.len())..span.end));
    }
    let shows = mask_comments(&words).match_indices("\\begin").any(|(at, m)| {
        latex::arg(&words, at + m.len()).is_some_and(|(env, _)| verbatim(env))
    });
    let words = if shows { words } else { fold(&words, old, "") };
    format!("{}{words}{}", &text[..span.start], &text[span.end..])
}

/// The file's text with the first words of a section after the position `at`.
pub fn begin(text: &str, at: usize, words: &str) -> String {
    let words = words.trim();
    if words.is_empty() { text.to_string() } else { put(text, at, &rewrite("", &(0..0), &as_written(words, "", text))) }
}

/// The file's text with another title in a heading.
pub fn retitle(text: &str, title: &Range<usize>, words: &str) -> String {
    format!("{}{}{}", &text[..title.start], words.trim(), &text[title.end..])
}

/// Words with the line ends of the file that they go to: a browser knows only
/// one kind.
fn as_written(words: &str, old: &str, text: &str) -> String {
    let words = words.replace("\r\n", "\n");
    let place = if old.contains('\n') { old } else { text };
    if place.contains("\r\n") { words.replace('\n', "\r\n") } else { words }
}

/// The range of the argument of a heading, whose braces end at `end`.
pub(crate) fn title(masked: &str, inner: &str, end: usize) -> Range<usize> {
    content(masked, inner, end)
}

#[cfg(test)]
mod tests {
    // IMP-TEST.PASSAGES-01: satisfy TC-EDIT.NARRATIVE-01 partial: the passages of step 1, and steps 4 and 5 on texts alone

    use super::*;
    use crate::arrange::sections;
    use std::collections::BTreeMap;

    const MAIN: &str = "\\begin{document}\n\\chapter[Short]{Its \\emph{title}} % why\n\\label{ch:a}\\label{ch:b}\n\n\
% A comment of its own.\nFirst words, % on two\nlines. % the end\n\n\
\\begin{requirement}{ABC-A-01}{A}\nIt shall.\n\\end{requirement}\n\n\
\\begin{itemize}\n  \\item One.\n\n\
\\begin{requirement}{ABC-B-01}{B}\n\\end{requirement}\n\
\\end{itemize}\n\n  \\begin{figure}\n    x\n  \\end{figure}\n\n\
\\section{Empty}\n\\label{sec:empty}\n\\section{In another}\n\\input{part}\n\\end{document}\n";
    const PART: &str = "% The part.\n\nWords there: \\begin{verbatim}\n\\begin{x} }\n\\end{verbatim}\n";

    fn read(main: &str) -> Vec<Own> {
        let files = BTreeMap::from([("main.tex".to_string(), main.to_string()), ("part.tex".into(), PART.into())]);
        let mut own: Vec<_> = sections("main.tex", &files).into_iter().collect();
        own.sort_by_key(|(place, _)| place.line);
        own.into_iter().map(|(_, own)| own).collect()
    }

    fn words(own: &Own) -> Vec<(&str, bool)> {
        let text = |file: &str| if file == "main.tex" { MAIN } else { PART };
        own.passages.iter().map(|p| (&text(&p.file)[p.span.clone()], p.whole)).collect()
    }

    #[test]
    fn a_passage_stands_between_what_frames_a_section() {
        let own = read(MAIN);
        assert_eq!(&MAIN[own[0].title.clone()], "Its \\emph{title}");
        assert_eq!(
            words(&own[0]),
            [
                ("First words, % on two\nlines. % the end", true),
                ("\\begin{itemize}\n  \\item One.", false),
                ("\\end{itemize}\n\n  \\begin{figure}\n    x\n  \\end{figure}", false),
            ]
        );
        assert_eq!(words(&own[1]), []);
        assert!(MAIN[..own[1].start.1].ends_with("\\label{sec:empty}"));
        assert_eq!(words(&own[2]), [("Words there: \\begin{verbatim}\n\\begin{x} }\n\\end{verbatim}", true)]);
    }

    #[test]
    fn an_edit_changes_its_own_lines_alone() {
        let own = &read(MAIN)[0];
        let span = &own.passages[0].span;
        assert_eq!(rewrite(MAIN, span, &format!("\n{}\n", &MAIN[span.clone()])), MAIN);
        let edited = rewrite(MAIN, span, "Other words.");
        assert_eq!(edited, MAIN.replace("First words, % on two\nlines. % the end", "Other words."));
        let gone = rewrite(MAIN, span, " \n");
        assert!(gone.contains("% A comment of its own.\n\n\\begin{requirement}{ABC-A-01}"), "{gone}");
        let long = "word ".repeat(30);
        assert!(rewrite(MAIN, span, &long).lines().all(|l| l.len() <= 78));
        // What shows as it is written keeps its lines.
        let shown = format!("\\begin{{verbatim}}\n{long}\n\\end{{verbatim}}");
        assert!(rewrite(MAIN, span, &shown).contains(&long));
        let title = retitle(MAIN, &own.title, "Another");
        assert_eq!(title, MAIN.replace("Its \\emph{title}", "Another"));
    }

    #[test]
    fn a_section_without_words_takes_its_first_ones() {
        let empty = &read(MAIN)[1];
        let text = begin(MAIN, empty.start.1, "New words.\n");
        assert_eq!(text, MAIN.replace("{sec:empty}\n", "{sec:empty}\n\nNew words.\n\n"));
        let own = &read(&text)[1];
        assert_eq!(&text[own.passages[0].span.clone()], "New words.");
    }

    #[test]
    fn the_lines_end_as_the_file_has_them() {
        let main = MAIN.replace('\n', "\r\n");
        let own = &read(&main)[0];
        let span = &own.passages[0].span;
        let as_shown = main[span.clone()].replace("\r\n", "\n");
        assert_eq!(rewrite(&main, span, &as_shown), main);
        let edited = rewrite(&main, span, "One.\nTwo.");
        assert!(edited.contains("One.\r\nTwo.\r\n\r\n\\begin{requirement}"), "{edited}");
    }
}

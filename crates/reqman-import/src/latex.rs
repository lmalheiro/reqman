//! Lexical helpers over LaTeX source: comments, arguments and environments.

/// A marker left where a comment ended a line: LaTeX joins the two lines
/// without a space, as the converter does.
pub const JOIN: char = '\u{1}';

/// A line break, `\\`, which reads as a space.
pub const BREAK: char = '\u{2}';

/// Removes comments, keeping every line, so that positions keep their line
/// numbers. A comment that ends a line leaves `JOIN` in its place.
pub fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (n, line) in text.split('\n').enumerate() {
        if n > 0 {
            out.push('\n');
        }
        let bytes = line.as_bytes();
        let mut cut = None;
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' {
                let mut backslashes = 0;
                let mut j = i;
                while j > 0 && bytes[j - 1] == b'\\' {
                    backslashes += 1;
                    j -= 1;
                }
                if backslashes % 2 == 0 {
                    cut = Some(i);
                    break;
                }
            }
            i += 1;
        }
        match cut {
            Some(i) => {
                out.push_str(&line[..i]);
                out.push(JOIN);
            }
            None => out.push_str(line),
        }
    }
    out
}

/// The 1-based line of a byte offset, counted from `base`.
pub fn line_at(text: &str, offset: usize, base: u32) -> u32 {
    base + text[..offset.min(text.len())].bytes().filter(|&b| b == b'\n').count() as u32
}

/// Where each line of a text starts, to find the line of any offset.
pub struct Lines(Vec<usize>);

impl Lines {
    pub fn new(text: &str) -> Lines {
        let ends = text.bytes().enumerate().filter(|(_, b)| *b == b'\n').map(|(i, _)| i + 1);
        Lines(std::iter::once(0).chain(ends).collect())
    }

    /// The line of an offset, counted from 1.
    pub fn at(&self, offset: usize) -> u32 {
        self.0.partition_point(|&start| start <= offset) as u32
    }
}

fn skip_space(text: &str, mut i: usize) -> usize {
    let bytes = text.as_bytes();
    while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == JOIN as u8) {
        i += 1;
    }
    i
}

/// The index of the brace that closes the one at `open`.
pub fn matching_brace(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// A mandatory argument `{...}` at `i`, after spaces: its content, and the
/// position after it.
pub fn arg(text: &str, i: usize) -> Option<(&str, usize)> {
    let i = skip_space(text, i);
    if text.as_bytes().get(i) != Some(&b'{') {
        return None;
    }
    let close = matching_brace(text, i)?;
    Some((&text[i + 1..close], close + 1))
}

/// The packages that a preamble loads with `\usepackage` or
/// `\RequirePackage`, by their names alone: `tools/reqman` is `reqman`. What
/// stands after `\begin{document}` loads none.
pub fn packages(text: &str) -> Vec<String> {
    let masked = crate::source::mask_comments(text);
    let end = masked.find("\\begin{document}").unwrap_or(masked.len());
    let masked = &masked[..end];
    let mut out: Vec<String> = Vec::new();
    for command in ["\\usepackage", "\\RequirePackage"] {
        for (at, _) in masked.match_indices(command) {
            let mut i = at + command.len();
            if masked[i..].starts_with(|c: char| c.is_ascii_alphabetic()) {
                continue;
            }
            while let Some((_, e)) = opt_arg(masked, i) {
                i = e;
            }
            let Some((names, _)) = arg(masked, i) else { continue };
            for name in names.split(',').map(str::trim).filter(|n| !n.is_empty()) {
                let name = name.rsplit('/').next().unwrap_or(name).to_string();
                if !out.contains(&name) {
                    out.push(name);
                }
            }
        }
    }
    out
}

/// An optional argument `[...]` at `i`, after spaces, with nested brackets.
pub fn opt_arg(text: &str, i: usize) -> Option<(&str, usize)> {
    let j = skip_space(text, i);
    let bytes = text.as_bytes();
    if bytes.get(j) != Some(&b'[') {
        return None;
    }
    let mut depth = 0usize;
    let mut braces = 0usize;
    let mut k = j;
    while k < bytes.len() {
        match bytes[k] {
            b'\\' => k += 1,
            b'{' => braces += 1,
            b'}' => braces = braces.saturating_sub(1),
            b'[' if braces == 0 => depth += 1,
            b']' if braces == 0 => {
                depth -= 1;
                if depth == 0 {
                    return Some((&text[j + 1..k], k + 1));
                }
            }
            _ => {}
        }
        k += 1;
    }
    None
}

/// The name of the macro at `i` (which holds a backslash), and the position
/// after it. A macro whose name is one symbol, such as `\%`, has that symbol
/// as its name.
pub fn macro_at(text: &str, i: usize) -> Option<(&str, usize)> {
    let bytes = text.as_bytes();
    if bytes.get(i) != Some(&b'\\') {
        return None;
    }
    let start = i + 1;
    let mut j = start;
    while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
        j += 1;
    }
    if j == start {
        let c = text[start..].chars().next()?;
        return Some((&text[start..start + c.len_utf8()], start + c.len_utf8()));
    }
    Some((&text[start..j], j))
}

/// The range of the environment that starts with `\begin{name}` at `begin`:
/// the start of its content, the end of its content, and the position after
/// its `\end{name}`. Nested environments of the same name are counted.
pub fn environment(text: &str, begin: usize, name: &str) -> Option<(usize, usize, usize)> {
    let open = format!("\\begin{{{name}}}");
    let close = format!("\\end{{{name}}}");
    let content = begin + open.len();
    let mut depth = 1usize;
    let mut i = content;
    loop {
        let next_open = text[i..].find(&open).map(|p| p + i);
        let next_close = text[i..].find(&close).map(|p| p + i)?;
        match next_open {
            Some(o) if o < next_close => {
                depth += 1;
                i = o + open.len();
            }
            _ => {
                depth -= 1;
                if depth == 0 {
                    return Some((content, next_close, next_close + close.len()));
                }
                i = next_close + close.len();
            }
        }
    }
}

/// Splits on `sep`, which is ASCII, at brace depth zero, outside `\sep`.
pub fn split_top(text: &str, sep: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    // `i` may stand within a letter of several bytes, where the text itself
    // cannot be cut.
    let sep_at = |i: usize| bytes[i..].starts_with(sep.as_bytes());
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut last = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                if sep_at(i) && sep.starts_with('\\') && depth == 0 {
                    out.push(text[last..i].to_string());
                    i += sep.len();
                    last = i;
                    continue;
                }
                i += 2;
                continue;
            }
            b'{' => depth += 1,
            b'}' => depth = depth.saturating_sub(1),
            _ => {
                if depth == 0 && sep_at(i) {
                    out.push(text[last..i].to_string());
                    i += sep.len();
                    last = i;
                    continue;
                }
            }
        }
        i += 1;
    }
    out.push(text[last..].to_string());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packages_are_named_without_their_directory() {
        let preamble = "\\usepackage[T1]{fontenc}\n% \\usepackage{old}\n\\usepackage{tools/reqman, reqman-uml}\n\
                        \\IfFileExists{lmodern.sty}{\\usepackage{lmodern}}{}\n\\RequirePackage{xcolor}\\usepackagex{no}\n\
                        \\begin{document}\\usepackage{late}";
        assert_eq!(packages(preamble), ["fontenc", "reqman", "reqman-uml", "lmodern", "xcolor"]);
    }

    #[test]
    fn comments_keep_lines() {
        let t = strip_comments("a % note\nb \\% c\n% whole\nd");
        assert_eq!(t, format!("a {JOIN}\nb \\% c\n{JOIN}\nd"));
    }

    #[test]
    fn lines_are_found_by_offset() {
        let t = "ab\n\ncd\n";
        let lines = Lines::new(t);
        for i in 0..=t.len() {
            assert_eq!(lines.at(i), line_at(t, i, 1), "{i}");
        }
    }

    #[test]
    fn arguments_and_environments() {
        let t = "\\x{a{b}c}[o[p]]{d}";
        let (a, i) = arg(t, 2).unwrap();
        assert_eq!(a, "a{b}c");
        let (o, i) = opt_arg(t, i).unwrap();
        assert_eq!(o, "o[p]");
        assert_eq!(arg(t, i).unwrap().0, "d");
        let e = "\\begin{itemize}\\begin{itemize}x\\end{itemize}y\\end{itemize}z";
        let (c, ce, after) = environment(e, 0, "itemize").unwrap();
        assert_eq!(&e[c..ce], "\\begin{itemize}x\\end{itemize}y");
        assert_eq!(&e[after..], "z");
    }

    #[test]
    fn split_rows_and_cells() {
        let rows = split_top("a & b \\\\ c \\& d & {e & f} \\\\", "\\\\");
        assert_eq!(rows.len(), 3);
        let cells = split_top(&rows[1], "&");
        assert_eq!(cells.len(), 2);
    }

    #[test]
    fn a_letter_of_several_bytes_splits_nothing() {
        assert_eq!(split_top("São & 日本 & {é & ã}", "&"), ["São ", " 日本 ", " {é & ã}"]);
        assert_eq!(split_top(r"ação \\é \\", r"\\"), ["ação ", "é ", ""]);
        // After a backslash too, where such a letter names no macro.
        assert_eq!(split_top(r"a\é & \ã\\ b", "&"), [r"a\é ", r" \ã\\ b"]);
        assert_eq!(split_top(r"\ã\\ b", r"\\"), [r"\ã", " b"]);
    }
}

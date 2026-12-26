//! Merging three texts line by line, as `git merge-file` does it. The texts
//! come from the caller, and lie in a directory of their own for as long as
//! Git reads them, outside of every repository.

// IMP-GIT.MERGE-01: satisfy FDS-AGENT.SKILLINSTALL-01 partial: of step 4, the merge of an installed text with the new one, and the passages where it stays although the new one differs

use crate::reading;

/// A text into which the changes of another have been merged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Merged {
    pub text: String,
    /// Where both sides differ from the text that they come from, and from
    /// each other. `ours` stays there.
    pub clashes: Vec<Clash>,
}

/// A passage that stayed, although the other side has another in its place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Clash {
    /// The number of its first line in the merged text.
    pub line: usize,
    /// How many lines it has: none where `ours` took it out.
    pub lines: usize,
    /// What the other side has there: nothing where that took it out.
    pub theirs: String,
}

/// Merges into `ours` what `theirs` has changed since `base`. The lines of all
/// three end with `\n` alone, and so do those of the result.
pub fn merge(ours: &str, base: &str, theirs: &str) -> Result<Merged, String> {
    let dir = tempfile::Builder::new().prefix("reqman-merge-").tempdir().map_err(|e| e.to_string())?;
    let at = dunce::canonicalize(dir.path()).map_err(|e| format!("{}: {e}", dir.path().display()))?;
    for (name, text) in [("ours", ours), ("base", base), ("theirs", theirs)] {
        let ended = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
        std::fs::write(at.join(name), format!("{text}{ended}")).map_err(|e| format!("{name}: {e}"))?;
    }
    // Longer than any that a text could hold itself.
    let signs = |line: &str| line.bytes().take_while(|b| b"<=>".contains(b)).count();
    let longest = [ours, base, theirs].into_iter().flat_map(str::lines).map(signs).max().unwrap_or(0);
    let size = longest.max(7) + 1;
    let out = reading(&at)
        // No directory above is asked whether it is a repository.
        .env("GIT_CEILING_DIRECTORIES", at.parent().unwrap_or(&at))
        // The user may have chosen marks with a third passage.
        .args(["-c", "merge.conflictStyle=merge", "merge-file", "-p", "-q", &format!("--marker-size={size}")])
        .args(["ours", "base", "theirs"])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    // It ends with the number of the clashes, or, if it failed, beyond 127.
    if !out.status.code().is_some_and(|code| code < 128) {
        return Err(format!("git merge-file: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(settled(&String::from_utf8_lossy(&out.stdout), size))
}

/// Settles what Git marked for `ours`, with marks of `size` signs.
fn settled(marked: &str, size: usize) -> Merged {
    #[derive(PartialEq)]
    enum Of {
        Both,
        Ours,
        Theirs,
    }
    let [from, between, to] = ["<", "=", ">"].map(|sign| sign.repeat(size));
    let (mut out, mut of, mut line) = (Merged::default(), Of::Both, 1);
    for text in marked.split_inclusive('\n') {
        if text.starts_with(&from) {
            out.clashes.push(Clash { line, ..Default::default() });
            of = Of::Ours;
        } else if text.starts_with(&between) {
            of = Of::Theirs;
        } else if text.starts_with(&to) {
            of = Of::Both;
        } else if let (Of::Theirs, Some(clash)) = (&of, out.clashes.last_mut()) {
            clash.theirs.push_str(text);
        } else {
            out.text.push_str(text);
            line += 1;
            if let (Of::Ours, Some(clash)) = (&of, out.clashes.last_mut()) {
                clash.lines += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\n";

    fn merged(ours: &str, theirs: &str) -> Merged {
        merge(ours, BASE, theirs).unwrap()
    }

    #[test]
    fn what_each_side_changed_is_in_the_merged_text() {
        let theirs = BASE.replace("six", "6").replace("one\n", "");
        assert_eq!(merged(BASE, &theirs), Merged { text: theirs.clone(), clashes: Vec::new() });
        let ours = BASE.replace("three", "3").replace("seven\n", "seven\neight\n");
        assert_eq!(merged(&ours, BASE).text, ours);
        assert_eq!(merged(&ours, &ours), Merged { text: ours.clone(), clashes: Vec::new() });
        let both = merged(&BASE.replace("three", "3"), &theirs);
        assert_eq!(both, Merged { text: "two\n3\nfour\nfive\n6\nseven\n".into(), clashes: Vec::new() });
    }

    #[test]
    fn ours_stays_where_both_sides_changed_the_same_lines() {
        let out = merged(&BASE.replace("three", "3a\n3b"), &BASE.replace("three", "III").replace("seven", "7"));
        assert_eq!(out.text, "one\ntwo\n3a\n3b\nfour\nfive\nsix\n7\n");
        assert_eq!(out.clashes, [Clash { line: 3, lines: 2, theirs: "III\n".into() }]);
        let taken_out = merged(&BASE.replace("three\n", ""), &BASE.replace("three", "III"));
        assert_eq!(taken_out.text, BASE.replace("three\n", ""));
        assert_eq!(taken_out.clashes, [Clash { line: 3, lines: 0, theirs: "III\n".into() }]);
        let gone = merged(&BASE.replace("three", "3"), &BASE.replace("three\n", ""));
        assert_eq!(gone.clashes, [Clash { line: 3, lines: 1, theirs: String::new() }]);
        // A second merge with the same text finds nothing else to do.
        let again = merged(&out.text, &BASE.replace("three", "III").replace("seven", "7"));
        assert_eq!(again, out);
    }

    #[test]
    fn a_text_that_looks_like_the_marks_of_git_is_a_text() {
        let base = "a\n<<<<<<< ours\nb\n=======\nc\n>>>>>>> theirs\nd\n";
        let out = merge(&base.replace("b\n", "B\n"), base, &base.replace("b\n", "β\n").replace("d\n", "D\n")).unwrap();
        assert_eq!(out.text, base.replace("b\n", "B\n").replace("d\n", "D\n"));
        assert_eq!(out.clashes, [Clash { line: 3, lines: 1, theirs: "β\n".into() }]);
        let unended = merge("a\nb", "a\nb\n", "a\nb\nc\n").unwrap();
        assert_eq!(unended.text, "a\nb\nc\n");
        assert_eq!(merge("", "", "").unwrap(), Merged::default());
    }
}

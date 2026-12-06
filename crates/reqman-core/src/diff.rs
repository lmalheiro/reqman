//! The differences between two versions of a text, word by word
//! (FRE-MODEL.DIFF-01).

// IMP-CORE.DIFF-01: trace FRE-MODEL.DIFF-01 word differences between two versions, each passage at its place

use similar::{ChangeTag, TextDiff};

/// The two texts merged, each removed passage written `[-like this-]` and
/// each added one `{+like this+}`, at its place.
pub fn word_diff(old: &str, new: &str) -> String {
    let diff = TextDiff::from_words(old, new);
    let mut out = String::new();
    let mut open: Option<ChangeTag> = None;
    let close = |out: &mut String, tag: Option<ChangeTag>| match tag {
        Some(ChangeTag::Delete) => out.push_str("-]"),
        Some(ChangeTag::Insert) => out.push_str("+}"),
        _ => {}
    };
    for change in diff.iter_all_changes() {
        let tag = change.tag();
        if open != Some(tag) {
            close(&mut out, open);
            match tag {
                ChangeTag::Delete => out.push_str("[-"),
                ChangeTag::Insert => out.push_str("{+"),
                ChangeTag::Equal => {}
            }
            open = Some(tag);
        }
        out.push_str(change.value());
    }
    close(&mut out, open);
    out
}

/// The passages that one text holds and the other does not, each with its
/// sign.
pub fn changed_passages(old: &str, new: &str) -> Vec<String> {
    let diff = TextDiff::from_words(old, new);
    let mut out: Vec<String> = Vec::new();
    let mut current: Option<(ChangeTag, String)> = None;
    for change in diff.iter_all_changes() {
        let tag = change.tag();
        match &mut current {
            Some((t, text)) if *t == tag => text.push_str(change.value()),
            _ => {
                if let Some((t, text)) = current.take() {
                    if t != ChangeTag::Equal && !text.trim().is_empty() {
                        let sign = if t == ChangeTag::Delete { '-' } else { '+' };
                        out.push(format!("{sign} {}", text.trim()));
                    }
                }
                current = Some((tag, change.value().to_string()));
            }
        }
    }
    if let Some((t, text)) = current {
        if t != ChangeTag::Equal && !text.trim().is_empty() {
            let sign = if t == ChangeTag::Delete { '-' } else { '+' };
            out.push(format!("{sign} {}", text.trim()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_removed_and_added() {
        let d = word_diff("reqman shall keep the lines.", "reqman shall keep every line.");
        assert_eq!(d, "reqman shall keep [-the-]{+every+} [-lines.-]{+line.+}");
        let p = changed_passages("a b c", "a x c");
        assert_eq!(p, vec!["- b", "+ x"]);
    }
}

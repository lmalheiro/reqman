//! The differences between two versions of a text, word by word
//! (FRE-MODEL.DIFF-01).

// IMP-CORE.DIFF-01: trace FRE-MODEL.DIFF-01 word differences between two versions, each passage at its place

use similar::{ChangeTag, TextDiff};

/// What became of a passage between two versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passage {
    Same,
    Removed,
    Added,
}

/// The two texts merged, as passages in their order.
pub fn passages(old: &str, new: &str) -> Vec<(Passage, String)> {
    let mut out: Vec<(Passage, String)> = Vec::new();
    for change in TextDiff::from_words(old, new).iter_all_changes() {
        let kind = match change.tag() {
            ChangeTag::Equal => Passage::Same,
            ChangeTag::Delete => Passage::Removed,
            ChangeTag::Insert => Passage::Added,
        };
        match out.last_mut() {
            Some((k, text)) if *k == kind => text.push_str(change.value()),
            _ => out.push((kind, change.value().to_string())),
        }
    }
    out
}

/// The two texts merged, each removed passage written `[-like this-]` and
/// each added one `{+like this+}`, at its place.
pub fn word_diff(old: &str, new: &str) -> String {
    passages(old, new)
        .into_iter()
        .map(|(kind, text)| match kind {
            Passage::Same => text,
            Passage::Removed => format!("[-{text}-]"),
            Passage::Added => format!("{{+{text}+}}"),
        })
        .collect()
}

/// The passages that one text holds and the other does not, each with its
/// sign.
pub fn changed_passages(old: &str, new: &str) -> Vec<String> {
    passages(old, new)
        .into_iter()
        .filter(|(kind, text)| *kind != Passage::Same && !text.trim().is_empty())
        .map(|(kind, text)| {
            let sign = if kind == Passage::Removed { '-' } else { '+' };
            format!("{sign} {}", text.trim())
        })
        .collect()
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

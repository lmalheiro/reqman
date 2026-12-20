//! Identifiers, keys and versions.
//!
//! An identifier is `PREFIX-SUBID-VERSION`, parsed by the grammar of
//! FRE-MODEL.GRAMMAR-02: a prefix of capital letters, a SUBID of names of
//! capital letters and digits joined by dots, and a version that is a positive
//! number with one spelling. The key is the identifier without its version.

// IMP-CORE.IDENT-01: satisfy SDS-MODEL.CORE-02 the ident module: identifiers, keys and versions

use std::fmt;
use std::str::FromStr;

/// An artifact's key: its type prefix and its SUBID.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {
    pub prefix: String,
    pub subid: String,
}

/// An artifact's identifier: its key and its version.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ident {
    pub key: Key,
    pub version: u32,
}

/// Why a text is not an identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentError {
    /// Not three parts joined by hyphens.
    Parts,
    /// The prefix is empty, or holds something other than capital letters.
    Prefix,
    /// A name of the SUBID is empty, or holds something other than capital
    /// letters and digits.
    Name,
    /// The version is not a positive number written with two digits, or with
    /// more digits and no leading zero.
    Version,
}

impl fmt::Display for IdentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IdentError::Parts => "an identifier is three parts joined by hyphens",
            IdentError::Prefix => "a type prefix is one or more of the capital letters A to Z",
            IdentError::Name => {
                "each name of a SUBID is one or more of the capital letters A to Z and the digits 0 to 9"
            }
            IdentError::Version => {
                "a version is a positive number of two digits, or of more digits without a leading zero"
            }
        })
    }
}

impl std::error::Error for IdentError {}

fn check_prefix(prefix: &str) -> Result<(), IdentError> {
    if prefix.is_empty() || !prefix.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(IdentError::Prefix);
    }
    Ok(())
}

fn check_subid(subid: &str) -> Result<(), IdentError> {
    for name in subid.split('.') {
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return Err(IdentError::Name);
        }
    }
    Ok(())
}

fn parse_version(text: &str) -> Result<u32, IdentError> {
    if text.len() < 2 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(IdentError::Version);
    }
    if text.len() > 2 && text.starts_with('0') {
        return Err(IdentError::Version);
    }
    let n: u32 = text.parse().map_err(|_| IdentError::Version)?;
    if n == 0 {
        return Err(IdentError::Version);
    }
    Ok(n)
}

impl Key {
    pub fn new(prefix: impl Into<String>, subid: impl Into<String>) -> Self {
        Key {
            prefix: prefix.into(),
            subid: subid.into(),
        }
    }

    /// Parses `PREFIX-SUBID`.
    pub fn parse(text: &str) -> Result<Key, IdentError> {
        let (prefix, subid) = text.split_once('-').ok_or(IdentError::Parts)?;
        if subid.contains('-') {
            return Err(IdentError::Parts);
        }
        check_prefix(prefix)?;
        check_subid(subid)?;
        Ok(Key::new(prefix, subid))
    }

    /// The artifact's domain: the first name of its SUBID.
    pub fn domain(&self) -> &str {
        self.subid.split('.').next().unwrap_or(&self.subid)
    }

    pub fn with_version(&self, version: u32) -> Ident {
        Ident {
            key: self.clone(),
            version,
        }
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.prefix, self.subid)
    }
}

impl FromStr for Key {
    type Err = IdentError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Key::parse(s)
    }
}

impl Ident {
    /// Parses an identifier by the grammar of FRE-MODEL.GRAMMAR-02.
    pub fn parse(text: &str) -> Result<Ident, IdentError> {
        let mut parts = text.split('-');
        let (Some(prefix), Some(subid), Some(version), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(IdentError::Parts);
        };
        check_prefix(prefix)?;
        check_subid(subid)?;
        let version = parse_version(version)?;
        Ok(Ident {
            key: Key::new(prefix, subid),
            version,
        })
    }

    /// The next version: one more, written with at least two digits
    /// (FRE-MODEL.NEXTVERSION-01).
    pub fn next(&self) -> Ident {
        Ident {
            key: self.key.clone(),
            version: self.version + 1,
        }
    }

    pub fn domain(&self) -> &str {
        self.key.domain()
    }
}

impl fmt::Display for Ident {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{:02}", self.key, self.version)
    }
}

impl FromStr for Ident {
    type Err = IdentError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ident::parse(s)
    }
}

/// An identifier found in a text, with its byte span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub start: usize,
    pub end: usize,
    pub ident: Ident,
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Finds every identifier in `text`: a run of capital letters, a hyphen,
/// names joined by dots, a hyphen and a version, standing apart from the
/// letters, digits, hyphens and underscores around it. A candidate that has
/// the shape but breaks the grammar is left out.
pub fn find_idents(text: &str) -> Vec<Found> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let starts_here = bytes[i].is_ascii_uppercase()
            && (i == 0 || !(is_word_byte(bytes[i - 1]) || bytes[i - 1] == b'-' || bytes[i - 1] == b'.'));
        if !starts_here {
            i += 1;
            continue;
        }
        // Prefix.
        let mut j = i;
        while j < bytes.len() && bytes[j].is_ascii_uppercase() {
            j += 1;
        }
        if j >= bytes.len() || bytes[j] != b'-' {
            i = j.max(i + 1);
            continue;
        }
        // SUBID.
        let subid_start = j + 1;
        let mut k = subid_start;
        while k < bytes.len()
            && (bytes[k].is_ascii_uppercase() || bytes[k].is_ascii_digit() || bytes[k] == b'.')
        {
            k += 1;
        }
        if k == subid_start || k >= bytes.len() || bytes[k] != b'-' {
            i = j.max(i + 1);
            continue;
        }
        // Version.
        let version_start = k + 1;
        let mut m = version_start;
        while m < bytes.len() && bytes[m].is_ascii_digit() {
            m += 1;
        }
        let ends_apart = m >= bytes.len() || !(is_word_byte(bytes[m]) || bytes[m] == b'-');
        if m > version_start && ends_apart {
            if let Ok(ident) = Ident::parse(&text[i..m]) {
                found.push(Found {
                    start: i,
                    end: m,
                    ident,
                });
            }
        }
        i = m.max(i + 1);
    }
    found
}

/// `text` with each identifier in it reduced to its key, so that two texts
/// that cite the same artifacts at other versions read alike.
pub fn without_versions(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for f in find_idents(text) {
        out.push_str(&text[last..f.start]);
        out.push_str(&f.ident.key.to_string());
        last = f.end;
    }
    out.push_str(&text[last..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // IMP-TEST.IDENT-01: satisfy TC-MODEL.IDENT-02 parsing, refusal and next version; the refused forms are in tests/data/identifiers.txt

    #[test]
    fn next_version_keeps_two_digits() {
        let id = Key::new("ABC", "X").with_version(9);
        assert_eq!(id.next().to_string(), "ABC-X-10");
        assert_eq!(Key::new("ABC", "X").with_version(1).to_string(), "ABC-X-01");
        assert_eq!(Key::new("ABC", "X").with_version(99).next().to_string(), "ABC-X-100");
    }

    #[test]
    fn domain_is_the_first_name() {
        let id = Ident::parse("ABC-DOM.PART.NAME-03").unwrap();
        assert_eq!(id.domain(), "DOM");
        assert_eq!(id.key.to_string(), "ABC-DOM.PART.NAME");
    }

    #[test]
    fn finds_identifiers_in_prose() {
        let text = "See ABC-X.Y-01, (ABC-Z-02) and not abc-x-01 nor ABC-X-1 or xABC-X-01.";
        let found: Vec<String> = find_idents(text)
            .into_iter()
            .map(|f| f.ident.to_string())
            .collect();
        assert_eq!(found, vec!["ABC-X.Y-01", "ABC-Z-02"]);
        assert_eq!(without_versions("(ABC-Z-02), ABC-Q-11."), "(ABC-Z), ABC-Q.");
    }
}

//! Records: what a specification holds besides its text, each written once
//! and never changed (ADR-MODEL.RECORDS-01). This release reads reviews of
//! suspect artifacts, the approvals of agents' reviews, and the records of
//! conflicts.

// IMP-CORE.RECORDS-01: satisfy FDS-MODEL.OPENITEMS-02 partial: records read as files, reviews and their approvals; findings and threads are left for later

use crate::ident::Ident;
use std::collections::BTreeMap;

/// The kinds of record that confirm, dismiss or resolve a conflict, which
/// only a human user writes (FRE-CONFLICT.HUMAN-01).
pub const CONFLICT_DECISIONS: [&str; 3] = ["confirmation", "dismissal", "resolution"];

/// A record: its kind, its identifier, a ULID, and its fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub kind: String,
    pub id: String,
    pub fields: BTreeMap<String, String>,
}

impl Record {
    pub fn get(&self, field: &str) -> Option<&str> {
        self.fields.get(field).map(String::as_str)
    }
}

/// Parses a record's file: a YAML mapping of text fields.
pub fn parse_record(kind: &str, id: &str, text: &str) -> Result<Record, String> {
    let map: BTreeMap<String, serde_yaml::Value> =
        serde_yaml::from_str(text).map_err(|e| format!("{e}"))?;
    let mut fields = BTreeMap::new();
    for (k, v) in map {
        let v = match v {
            serde_yaml::Value::String(s) => s,
            serde_yaml::Value::Number(n) => n.to_string(),
            serde_yaml::Value::Bool(b) => b.to_string(),
            serde_yaml::Value::Null => continue,
            _ => return Err(format!("the field `{k}` must be text")),
        };
        fields.insert(k, v);
    }
    Ok(Record {
        kind: kind.to_string(),
        id: id.to_string(),
        fields,
    })
}

/// Writes a record's file, its fields in the order given.
pub fn write_record(fields: &[(&str, String)]) -> String {
    let mut out = String::new();
    for (k, v) in fields {
        out.push_str(&format!("{k}: {}\n", crate::format::yaml_scalar(v)));
    }
    out
}

/// A review of a suspect dependent (FRE-IMPACT.REVIEWREC-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pub id: String,
    /// The dependent, at the version reviewed.
    pub dependent: Ident,
    /// The alteration answered: the altered artifact at the version that the
    /// alteration produced, or at its last version if it was removed.
    pub answers: Ident,
    /// `holds`, or `revised`.
    pub verdict: String,
    pub reviewer: String,
    pub time: String,
    /// The agent that wrote the review, if an agent did.
    pub agent: Option<String>,
}

impl Review {
    pub fn from_record(r: &Record) -> Result<Review, String> {
        let field = |name: &str| {
            r.get(name)
                .map(str::to_string)
                .ok_or_else(|| format!("a review needs `{name}`"))
        };
        let dependent = Ident::parse(&field("dependent")?).map_err(|e| e.to_string())?;
        let answers = Ident::parse(&field("answers")?).map_err(|e| e.to_string())?;
        let verdict = field("verdict")?;
        if verdict != "holds" && verdict != "revised" {
            return Err("a review's verdict is `holds` or `revised`".to_string());
        }
        Ok(Review {
            id: r.id.clone(),
            dependent,
            answers,
            verdict,
            reviewer: field("reviewer")?,
            time: field("time")?,
            agent: r.get("agent").map(str::to_string),
        })
    }
}

/// The approval of an agent's review by a human user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    pub id: String,
    /// The record approved.
    pub follows: String,
    pub approver: String,
    pub time: String,
}

impl Approval {
    pub fn from_record(r: &Record) -> Result<Approval, String> {
        let field = |name: &str| {
            r.get(name)
                .map(str::to_string)
                .ok_or_else(|| format!("an approval needs `{name}`"))
        };
        Ok(Approval {
            id: r.id.clone(),
            follows: field("follows")?,
            approver: field("approver")?,
            time: field("time")?,
        })
    }
}

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// A record's identifier: a ULID made of the time of writing, in
/// milliseconds, and 80 random bits, so that records written on two branches
/// never share a name and their names sort by time (SDS-INTEROP.LAYOUT-01).
/// The caller supplies the time and the randomness, which the core library
/// cannot read.
pub fn ulid(time_ms: u64, random: u128) -> String {
    let value: u128 = ((time_ms as u128 & ((1 << 48) - 1)) << 80) | (random & ((1 << 80) - 1));
    let mut out = [0u8; 26];
    for (i, slot) in out.iter_mut().enumerate() {
        let shift = 5 * (25 - i);
        *slot = CROCKFORD[((value >> shift) & 31) as usize];
    }
    String::from_utf8(out.to_vec()).expect("ASCII")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ulids_sort_by_time() {
        let a = ulid(1_700_000_000_000, 123);
        let b = ulid(1_700_000_000_001, 0);
        assert_eq!(a.len(), 26);
        assert!(a < b);
    }

    #[test]
    fn review_round_trip() {
        let text = write_record(&[
            ("dependent", "ABC-X-02".to_string()),
            ("answers", "DEF-Y-03".to_string()),
            ("verdict", "holds".to_string()),
            ("reviewer", "Ann <ann@example.org>".to_string()),
            ("time", "2026-12-06T10:00:00Z".to_string()),
        ]);
        let r = parse_record("review", "01ABC", &text).unwrap();
        let review = Review::from_record(&r).unwrap();
        assert_eq!(review.answers.to_string(), "DEF-Y-03");
        assert!(review.agent.is_none());
    }
}

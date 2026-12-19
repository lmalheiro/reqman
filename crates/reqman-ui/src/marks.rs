//! What stands out about an artifact. Each mark is a shape and a word, so
//! that none rests on its colour alone (FRE-VIEW.NOCOLOUR-01).

// IMP-UI.MARKS-01: satisfy FRE-VIEW.NOCOLOUR-01

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    /// It breaches a rule.
    Breach,
    /// It has an obligation that nothing meets yet.
    Unmet,
    New,
    /// Its title or its body changed: it has a new version.
    Altered,
    /// Its status, relationships or obligations changed.
    Edited,
    /// It depends on an artifact that changed.
    Affected,
    /// It conflicts with another.
    Conflict,
    /// It has this status.
    Status(String),
}

/// The colour of a mark, by what it asks of its reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Critical,
    Serious,
    Warning,
    Good,
    Plain,
}

impl Mark {
    /// The marks that the graph and the lists show, the most pressing first.
    pub const SHOWN: [Mark; 7] =
        [Mark::Breach, Mark::Conflict, Mark::Affected, Mark::New, Mark::Altered, Mark::Edited, Mark::Unmet];

    pub fn shape(&self) -> &'static str {
        match self {
            Mark::Breach => "▲",
            Mark::Conflict => "✕",
            Mark::Affected => "◆",
            Mark::New => "✚",
            Mark::Altered => "●",
            Mark::Edited => "◐",
            Mark::Unmet => "○",
            Mark::Status(_) => "",
        }
    }

    pub fn word(&self) -> &str {
        match self {
            Mark::Breach => "breach",
            Mark::Conflict => "in conflict",
            Mark::Affected => "affected",
            Mark::New => "new",
            Mark::Altered => "altered",
            Mark::Edited => "edited",
            Mark::Unmet => "uncovered",
            Mark::Status(s) => s,
        }
    }

    /// What the mark says, in a sentence.
    pub fn meaning(&self) -> &'static str {
        match self {
            Mark::Breach => "It breaches a rule of the model.",
            Mark::Conflict => "It conflicts with another artifact.",
            Mark::Affected => "An artifact that it depends on changed, so it may have to follow.",
            Mark::New => "The main line does not hold it yet.",
            Mark::Altered => "Its title or its text changed, so it has a new version.",
            Mark::Edited => "Its status, relationships or obligations changed.",
            Mark::Unmet => "It has a coverage obligation that nothing meets yet.",
            Mark::Status(_) => "",
        }
    }

    pub fn tone(&self) -> Tone {
        match self {
            Mark::Breach => Tone::Critical,
            Mark::Conflict => Tone::Serious,
            Mark::Affected => Tone::Warning,
            Mark::New | Mark::Altered | Mark::Edited => Tone::Good,
            Mark::Unmet | Mark::Status(_) => Tone::Plain,
        }
    }
}

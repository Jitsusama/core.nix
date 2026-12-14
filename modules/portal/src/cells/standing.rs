//! How a cell stands, in the node's own words, and the word each
//! standing is said by where a row or a line says it.

/// How a cell stands, in the node's own words (mycelium's PROTOCOL.md,
/// the `cell` kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    NeedsYou,
    Stuck,
    Moving,
    Quiet,
    Dormant,
    /// The node says no standing, or one the portal doesn't know.
    Unsaid,
}

impl Standing {
    pub fn of(said: Option<&str>) -> Self {
        match said {
            Some("needs-you") => Self::NeedsYou,
            Some("stuck") => Self::Stuck,
            Some("moving") => Self::Moving,
            Some("quiet") => Self::Quiet,
            Some("dormant") => Self::Dormant,
            _ => Self::Unsaid,
        }
    }

    /// The word the line says it in; none where the node said none.
    pub fn word(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unsaid => "",
        }
    }
}

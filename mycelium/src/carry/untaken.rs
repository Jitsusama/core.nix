//! Why a carry's starts weren't found taken, and how a carry's find
//! says so.
//!
//! The find's line says it whole, naming the quest and the machine,
//! since it may be the only line a reader has. Where a refusal is
//! framed by words that already name both
//! ([`through`](super::through) frames the step that failed), the
//! line's opening is left out behind the frame ([`behind_a_frame`]),
//! so the quest is not said twice.

/// Why a carry's starts weren't found taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Untaken {
    /// This machine's node would refuse them, as it says.
    Refused(String),
    /// This machine's node couldn't say, as said: one too old to know
    /// the ask, or one that didn't answer.
    Unasked(String),
}

impl Untaken {
    /// The find's line for a carry of `quest` from `here` to `to`
    /// whose starts weren't found taken. A node that couldn't say is
    /// named by its machine, `here`, since the line may be read on
    /// another machine than the one whose node was asked.
    pub(super) fn said(&self, quest: &str, here: &str, to: &str) -> String {
        match self {
            Self::Refused(why) => format!("{}{why}", refused_opens(quest, to)),
            Self::Unasked(why) => format!(
                "{}{here}'s node couldn't say whether {to} would start its sessions: {why}",
                unasked_opens(quest)
            ),
        }
    }
}

/// How the line of a find the node refused opens.
fn refused_opens(quest: &str, to: &str) -> String {
    format!("{quest} isn't carried to {to} now: ")
}

/// How the line of a find the node couldn't judge opens.
fn unasked_opens(quest: &str) -> String {
    format!("{quest} isn't carried, since ")
}

/// `said`, the last line of a carry of `quest` to `to` that failed,
/// as it reads behind a frame that names both: without its opening
/// where it opens as a find's line of starts not found taken does
/// ([`Untaken::said`]), and whole where it opens any other way. A
/// line is known for such a find's by its opening alone, whatever
/// step said it. Only an opening is left out, so a line that quotes
/// those words further in stays whole.
pub(super) fn behind_a_frame<'a>(said: &'a str, quest: &str, to: &str) -> &'a str {
    [refused_opens(quest, to), unasked_opens(quest)]
        .iter()
        .find_map(|opens| said.strip_prefix(opens.as_str()))
        .unwrap_or(said)
}

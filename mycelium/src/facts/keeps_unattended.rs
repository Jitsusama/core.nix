//! Whether a machine's node keeps a start as one nobody attends, as
//! the program that would begin the start says it by its build.

use serde::Serialize;

/// Whether a machine's node keeps a start that says nobody attends
/// its session ([`crate::wire::Start::unattended`]) as one nobody
/// attends. The program that measures the machine says it by its
/// own build: the node of its own record, and a link's end where it
/// measures alone. It crosses as `true`, and not at all where it
/// isn't told.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(into = "bool")]
pub enum KeepsUnattended {
    /// Not told: a node from before the word, or a record that has
    /// said nothing of it since.
    #[default]
    Untold,
    /// Its node keeps such a start as one nobody attends.
    Kept,
}

impl KeepsUnattended {
    /// Whether it isn't told, so is left off a machine's record.
    #[must_use]
    pub fn is_untold(&self) -> bool {
        *self == Self::Untold
    }

    /// The word as another machine's node said it, or untold where
    /// it is anything but `true`, so that a newer node's word costs
    /// its record only this, never the whole machine, and no node
    /// is taken to keep the word on a word that can't be read.
    ///
    /// # Errors
    ///
    /// Fails only where the reader that hands the word does, as on
    /// text that is no JSON.
    pub fn or_untold<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        Ok(
            match crate::heard::misread::word("keeps_unattended", said)? {
                serde_json::Value::Bool(true) => Self::Kept,
                serde_json::Value::Bool(false) => Self::Untold,
                other => {
                    crate::heard::misread::lost("keeps_unattended", &other);
                    Self::Untold
                }
            },
        )
    }
}

impl From<KeepsUnattended> for bool {
    fn from(said: KeepsUnattended) -> Self {
        said == KeepsUnattended::Kept
    }
}

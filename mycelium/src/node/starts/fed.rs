//! What the node was fed that it asked a start for by itself: a cell
//! for a desk that held a change and had none.

use serde::{Deserialize, Serialize};

/// The feeding a start was asked for, where the node asked it by
/// itself for a desk that had no cell: the change its first words are
/// of, as its receptor said it. No ask says it, at either socket, so
/// a line that keeps it is of a start the node asked itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fed {
    /// The receptor that said the change, by its source's name.
    pub source: String,
    /// The change, as a quest's alias names it.
    pub change: String,
    /// Why it was among the receptor's items, as the person's table
    /// writes a desk's reason.
    pub reason: String,
    /// When the receptor first read it as it stood.
    pub since: String,
    /// The ground its desk held it on, as a feeding's first line
    /// says it after `ground: `.
    pub ground: String,
}

impl Fed {
    /// What a line says its start was fed, or none where this build
    /// can't read it, which costs the line that alone.
    ///
    /// # Errors
    ///
    /// Only where what is said is held by no read at all.
    pub fn or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        let said = crate::heard::word(said)?;
        Ok(serde_json::from_value(said).ok())
    }
}

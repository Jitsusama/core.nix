//! The lines a start says its session took on the machine it
//! leaves, and how that word is read off the wire.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The most lines a start says settled: as many as a node keeps
/// settled beside its holds, so no honest start says more.
pub const SETTLED_MOST: usize = 1024;

/// What a [`super::Start`] says of the lines its session took on the
/// machine it leaves (`settled`), the word of the node that relays
/// the start and never its asker's: on the wire the id of each,
/// oldest first, and left out where it says none. The node the
/// session lands on wakes it for none of them, so the word may only
/// ever cost a session a wake: it holds lines' ids and nothing that
/// names a session, and is read as a far node's. A list keeps what
/// is shaped as a line's id, the last [`SETTLED_MOST`] of those, and
/// passes over the rest; a word that is no list says none. Neither
/// costs the start anything else, since a session arrives by it.
#[derive(Debug, Clone, Default)]
pub struct LinesSettled {
    /// Each line's id, oldest first.
    lines: Vec<String>,
    /// How many words it was said with were passed over as it was
    /// read: said by whoever takes the lines, never written.
    passed_over: usize,
}

impl LinesSettled {
    /// These `lines`, held to the shape and the count a word read
    /// off the wire is.
    #[must_use]
    pub fn of(lines: impl IntoIterator<Item = String>) -> Self {
        Self::shaped(lines.into_iter().map(Value::String).collect())
    }

    /// Each line's id, oldest first.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// How many of the words it was said with were passed over: no
    /// line's id, or older than the last [`SETTLED_MOST`].
    #[must_use]
    pub fn passed_over(&self) -> usize {
        self.passed_over
    }

    /// Whether it says no line, so is left off the wire.
    pub(super) fn unsaid(&self) -> bool {
        self.lines.is_empty()
    }

    /// What a list of `words` says: those shaped as a line's id, as
    /// the one reading of that shape has it
    /// ([`crate::store::folders::id_parts`]), the last
    /// [`SETTLED_MOST`] of them.
    fn shaped(words: Vec<Value>) -> Self {
        let said = words.len();
        let shaped = |word: Value| match word {
            Value::String(id) if crate::store::folders::id_parts(&id).is_some() => Some(id),
            _ => None,
        };
        let mut lines: Vec<String> = words.into_iter().filter_map(shaped).collect();
        let older = lines.len().saturating_sub(SETTLED_MOST);
        lines.drain(..older);
        Self {
            passed_over: said - lines.len(),
            lines,
        }
    }
}

impl PartialEq for LinesSettled {
    /// Two say the same where they say the same lines: what was
    /// passed over reading one is no word of it.
    fn eq(&self, other: &Self) -> bool {
        self.lines == other.lines
    }
}

impl Eq for LinesSettled {}

impl Serialize for LinesSettled {
    fn serialize<S: serde::Serializer>(&self, written: S) -> Result<S::Ok, S::Error> {
        written.collect_seq(&self.lines)
    }
}

impl<'de> Deserialize<'de> for LinesSettled {
    /// Reads a list as the lines in it and anything else as none, so
    /// a word of a shape this build doesn't know costs the start
    /// that word alone.
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        Ok(match crate::heard::word(said)? {
            Value::Array(words) => Self::shaped(words),
            _ => Self::default(),
        })
    }
}

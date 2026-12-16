//! What a client asks its node to send: a session's line, or a line
//! a program that is no session has its node say.

use serde::{Deserialize, Serialize};

use super::Draft;

/// What a client asks its node to send: a draft, sent as a session
/// would send it, or into another realm by a flow when it names one,
/// which is answered in [`super::Answer`]'s shape, since a flow may
/// refuse it; and, where a program that is no session says it, that
/// program's label. Such a line is the node's to say under its own
/// name, so its draft names no sender. On the wire the label is one
/// more key of the draft's object, `program`, left out where there
/// is none, so a send with none is written as it was before the key.
/// A label is 1 to [`Saying::LABEL_MOST`] of `a` to `z`, `0` to `9`
/// and `-`; one longer is refused whole, never cut
/// ([`Saying::label`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saying {
    /// The draft.
    #[serde(flatten)]
    pub draft: Draft,
    /// The label of the program that says it, where one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
}

impl Saying {
    /// How long a program's label may be.
    pub const LABEL_MOST: usize = 32;

    /// `said` where it is a program's label, or why it is none, in
    /// words that quote no more of it than a label could hold and
    /// one letter.
    ///
    /// # Errors
    ///
    /// Where `said` is empty, longer than [`Self::LABEL_MOST`] or
    /// holds anything but `a` to `z`, `0` to `9` and `-`.
    pub fn label(said: &str) -> Result<&str, String> {
        let letter = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
        if (1..=Self::LABEL_MOST).contains(&said.len()) && said.bytes().all(letter) {
            return Ok(said);
        }
        let shown: String = said.chars().take(Self::LABEL_MOST + 1).collect();
        Err(format!(
            "a program's label is 1 to {} of a-z, 0-9 and -, which {shown:?} isn't; say one \
             that is",
            Self::LABEL_MOST
        ))
    }

    /// Whether it is for another realm than `realm`, to be sent
    /// across by a flow: a program's line never is, since it is said
    /// under this node's name.
    #[must_use]
    pub fn crosses(&self, realm: &str) -> bool {
        self.program.is_none() && self.draft.realm.as_deref().is_some_and(|its| its != realm)
    }
}

impl From<Draft> for Saying {
    fn from(draft: Draft) -> Self {
        Self {
            draft,
            program: None,
        }
    }
}

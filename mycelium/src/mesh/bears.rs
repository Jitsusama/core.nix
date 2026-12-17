//! What a message says it bears: words that are none of its
//! sender's own to send as it likes, which the judge of what leaves
//! a machine is asked of before a link carries them.
//!
//! A harness sets the word itself on its own road for such words,
//! never from what a model wrote. The one word known is a line a
//! person typed, sent on as a need. A message that says something
//! else under the key is refused where it is said and stays where
//! it is kept, never carried as if it bore nothing: a node from
//! before a word was known would otherwise send on what a later
//! node holds back.

use serde_json::Value;

/// What a message says under [`crate::mesh::BEARS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bears {
    /// Nothing: the key is absent or null.
    Nothing,
    /// A line its person typed ([`crate::mesh::TYPED_LINE`]).
    TypedLine,
    /// Something this node doesn't know.
    Unknown,
}

/// What a message bears, by what it `said` under
/// [`crate::mesh::BEARS`].
#[must_use]
pub fn bears(said: Option<&Value>) -> Bears {
    match said {
        None | Some(Value::Null) => Bears::Nothing,
        Some(Value::String(word)) if word == crate::mesh::TYPED_LINE => Bears::TypedLine,
        Some(_) => Bears::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_message_bears_only_the_one_word_known_and_any_other_is_unknown() {
        assert_eq!(bears(None), Bears::Nothing);
        assert_eq!(bears(Some(&Value::Null)), Bears::Nothing);
        assert_eq!(bears(Some(&json!("typed-line"))), Bears::TypedLine);
        for other in [
            json!("Typed-Line"),
            json!("typed"),
            json!(true),
            json!(["typed-line"]),
        ] {
            assert_eq!(bears(Some(&other)), Bears::Unknown, "{other}");
        }
    }
}

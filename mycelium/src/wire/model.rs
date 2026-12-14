//! The model a sprout's session runs on, as a socket is told it.

use serde::{Deserialize, Serialize};

/// The model a sprout's session runs on, as pi names one: a provider's
/// and its own name, of letters, digits, `-`, `_`, `.`, `/` and `:`,
/// never a flag or a path, as a reopened session's is judged. So no word
/// a sprout says in a model's place reopens a session, loads a file or
/// reads as another word of the command it ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Model(String);

impl Model {
    /// Whether `name` names a model.
    #[must_use]
    pub fn names(name: &str) -> bool {
        let plain = name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | ':'));
        !name.is_empty() && plain && !name.starts_with(['-', '/', '.']) && !name.contains("..")
    }

    /// Its name, as pi is told it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Model {
    type Error = String;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        if Self::names(&name) {
            Ok(Self(name))
        } else {
            Err(format!(
                "{name:?} names no model: say a provider's and its own name, such as \
                 anthropic/claude-fable-5-2"
            ))
        }
    }
}

impl From<Model> for String {
    fn from(model: Model) -> Self {
        model.0
    }
}

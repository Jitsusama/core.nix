//! How a word said key by key is read where anything of another
//! shape reads as none: what [`super::Maker`], [`super::Asked`] and
//! [`super::Typed`] share.

use super::words;

/// The words of one thing said key by key, each kept as often as it
/// was said, and what they make once all are read ([`OrNone`]).
pub(super) trait Keys: Default {
    /// What the words make.
    type Made;
    /// What it is, for a reader told it was looked for.
    const WHAT: &'static str;

    /// Keeps the value said under `key`, or reads past one it doesn't
    /// know.
    fn key<'de, A: serde::de::MapAccess<'de>>(
        &mut self,
        key: &str,
        said: &mut A,
    ) -> Result<(), A::Error>;

    /// What was said, where each word it needs was said once and as
    /// what it is.
    fn made(self) -> Option<Self::Made>;
}

/// Reads what is said of one thing, whatever its shape: a map key by
/// key ([`Keys`]), and anything else as none.
pub(super) struct OrNone<S>(std::marker::PhantomData<S>);

impl<S> Default for OrNone<S> {
    fn default() -> Self {
        Self(std::marker::PhantomData)
    }
}

impl<'de, S: Keys> serde::de::Visitor<'de> for OrNone<S> {
    type Value = Option<S::Made>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(S::WHAT)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
        Ok(None)
    }

    /// A list says none, and is read to its end as a value is.
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut said: A) -> Result<Self::Value, A::Error> {
        while said.next_element::<words::Word>()?.is_some() {}
        Ok(None)
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut said: A) -> Result<Self::Value, A::Error> {
        let mut words = S::default();
        while let Some(key) = said.next_key::<String>()? {
            words.key(&key, &mut said)?;
        }
        Ok(words.made())
    }
}

/// One word, where it was said once and as what it is.
pub(super) fn once<T>(said: Vec<Option<T>>) -> Option<T> {
    let mut said = said.into_iter();
    match (said.next(), said.next()) {
        (Some(one), None) => one,
        _ => None,
    }
}

/// Text, where a value is text.
pub(super) fn text(said: serde_json::Value) -> Option<String> {
    match said {
        serde_json::Value::String(text) => Some(text),
        _ => None,
    }
}

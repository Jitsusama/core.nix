//! What a table says of a source in sentences, and a source as it is
//! said back to whoever asks what may be sensed.
//!
//! A source may say `about`, one sentence of what it is and how its
//! units are read, and `means`, an object naming a field and one
//! sentence of what that field holds. They are the person's words, as
//! the whole table is, written by the module that reads the source, so
//! a source new to a machine explains itself to a session there and
//! no program beside the node has to know it. The node never reads
//! either: it holds each to a bound and to plain text, and says them
//! back only in a source's description ([`Sources::described`]). A
//! sentence past its bound, one that is empty or holds a control
//! character, or a `means` naming what is no field of its source,
//! refuses the table whole as any other fault of it does.
//!
//! A source is said back in the table's own words: `units`, each
//! shape a level a part, a list of words or the kind `id`, `stamp` or
//! `name`; and `fields`, each with the kind it holds or the list of
//! words it is one of, as they sort. So what a session reads of a
//! source is what a table would be written as.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use super::{Kind, Level, Named, Source, Sources};

/// The longest a source's `about` may be, in bytes: two lines of a
/// terminal, which says what a source is and how its units nest.
pub const LONGEST_ABOUT: usize = 480;

/// The longest one field's sentence under `means` may be, in bytes.
pub const LONGEST_MEANS: usize = 240;

/// The sentences a table says of one source.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Sentences {
    /// What the source is and how its units are read.
    about: Option<String>,
    /// What each field holds, by the field's name.
    means: BTreeMap<String, String>,
}

impl Sentences {
    /// The sentences `about` and `means` say of the source `name`,
    /// whose fields are `fields`, each held to its bound.
    ///
    /// # Errors
    ///
    /// When `about` is empty, longer than [`LONGEST_ABOUT`] or holds a
    /// control character; or when `means` names what is no field of
    /// the source, names one twice, or says of one a sentence that is
    /// empty, longer than [`LONGEST_MEANS`] or holds a control
    /// character.
    pub(super) fn written(
        name: &str,
        fields: &BTreeMap<String, Kind>,
        about: Option<String>,
        means: Option<Named<String>>,
    ) -> Result<Self, String> {
        if about
            .as_deref()
            .is_some_and(|about| !is_sentence(about, LONGEST_ABOUT))
        {
            return Err(format!(
                "`about` of {name} is one sentence of plain text, 1 to {LONGEST_ABOUT} bytes"
            ));
        }
        let mut said = BTreeMap::new();
        for (field, sentence) in means.map(|Named(means)| means).unwrap_or_default() {
            if !fields.contains_key(&field) {
                return Err(format!(
                    "`means` of {name} names what is no field of {name}"
                ));
            }
            if !is_sentence(&sentence, LONGEST_MEANS) {
                return Err(format!(
                    "`means` of {name} says of the field {field} what is no sentence of plain \
                     text, 1 to {LONGEST_MEANS} bytes"
                ));
            }
            if said.insert(field.clone(), sentence).is_some() {
                return Err(format!("`means` of {name} says the field {field} twice"));
            }
        }
        Ok(Self { about, means: said })
    }
}

/// Whether `said` is a sentence a table may hold: 1 to `most` bytes,
/// none of them a control character, so it is one line wherever it is
/// shown.
fn is_sentence(said: &str, most: usize) -> bool {
    (1..=most).contains(&said.len()) && !said.chars().any(char::is_control)
}

impl Kind {
    /// The kind as a table names it: its word, or the list of words a
    /// field of it is one of.
    fn written(&self) -> Value {
        match self {
            Self::Count => json!("count"),
            Self::Time => json!("time"),
            Self::Stamp => json!("stamp"),
            Self::Hex => json!("hex"),
            Self::Id => json!("id"),
            Self::Words(words) => json!(words),
        }
    }
}

impl Level {
    /// The level as a table names it: its kind's word, or the list of
    /// words a part at it is one of.
    fn written(&self) -> Value {
        match self {
            Self::Words(words) => json!(words),
            Self::Id => json!("id"),
            Self::Stamp => json!("stamp"),
            Self::Name => json!("name"),
        }
    }
}

impl Source {
    /// The source as a table would say it: `units` and `fields`, and
    /// `about` and `means` where it says them.
    fn described(&self) -> Map<String, Value> {
        let units: Vec<Vec<Value>> = (self.shapes.iter())
            .map(|shape| shape.iter().map(Level::written).collect())
            .collect();
        let fields: Map<String, Value> = (self.fields.iter())
            .map(|(field, kind)| (field.clone(), kind.written()))
            .collect();
        let mut described = Map::new();
        described.insert("units".to_owned(), json!(units));
        described.insert("fields".to_owned(), Value::Object(fields));
        if let Some(about) = &self.sentences.about {
            described.insert("about".to_owned(), json!(about));
        }
        if !self.sentences.means.is_empty() {
            described.insert("means".to_owned(), json!(self.sentences.means));
        }
        described
    }
}

impl Sources {
    /// The source `name` as the table says it, in the table's own
    /// words, for whoever asks what may be sensed; none where the
    /// table says no such source.
    #[must_use]
    pub fn described(&self, name: &str) -> Option<Map<String, Value>> {
        self.said.get(name).map(Source::described)
    }
}

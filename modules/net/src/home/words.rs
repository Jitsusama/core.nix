//! The launcher's words as the daemon is handed them (`net daemon --words
//! FILE`, the launcher's words.json by store path), which Home's rows are
//! said in, so net words no row of the launcher's itself: each thing's
//! name, the phrases it says and its glyph, by the thing's id
//! (launcher/words/home.json).

use std::fs;

use serde_json::{Map, Value};

/// The thing every vocabulary Home is said in holds: Home's own.
const HOME: &str = "home:thermostat";

/// What a row is said in: the vocabulary's things by id.
#[derive(Clone, Debug, Default)]
pub struct Words {
    things: Map<String, Value>,
}

impl Words {
    /// The vocabulary's things, each by its id.
    #[must_use]
    pub fn new(vocabulary: &Value) -> Words {
        let things = vocabulary["things"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|thing| Some((thing["id"].as_str()?.to_owned(), thing.clone())))
            .collect();
        Words { things }
    }

    /// The words at `path`, or none, said in the journal, where it can't
    /// be read or holds none of Home's things, as a vocabulary of another
    /// shape would; without them the daemon serves no rows, rather than
    /// rows named by their ids.
    #[must_use]
    pub fn read(path: &str) -> Option<Words> {
        let read = fs::read_to_string(path)
            .map_err(|error| error.to_string())
            .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
            .map(|vocabulary| Words::new(&vocabulary))
            .and_then(|words| {
                let homes = words.things.contains_key(HOME);
                homes
                    .then_some(words)
                    .ok_or_else(|| format!("it holds no {HOME}"))
            });
        match read {
            Ok(words) => Some(words),
            Err(why) => {
                eprintln!("<4>net: {path} can't be read as words ({why}), so Home serves no rows");
                None
            }
        }
    }

    /// The launcher's own words for each thing Home's rows say, copied
    /// from words.json into tests/words.json, which
    /// the-daemons-test-the-launchers-words keeps the same as it, so a
    /// case holds a row to the words Joel reads.
    #[cfg(test)]
    #[must_use]
    pub fn launchers() -> Words {
        let vocabulary = serde_json::from_str(include_str!("../../tests/words.json"))
            .expect("the launcher's words parse");
        Words::new(&vocabulary)
    }

    /// A thing's name, its braces filled, or its id where it has none, so
    /// a word missing is seen rather than drawn blank.
    #[must_use]
    pub fn name(&self, id: &str, fill: &[(&str, &str)]) -> String {
        let named = self
            .things
            .get(id)
            .and_then(|thing| thing["name"].as_str())
            .unwrap_or(id);
        filled(named, fill)
    }

    /// A phrase a thing says, its braces filled, or the phrase's own name
    /// where it says none.
    #[must_use]
    pub fn said(&self, id: &str, phrase: &str, fill: &[(&str, &str)]) -> String {
        let said = self
            .things
            .get(id)
            .and_then(|thing| thing["said"][phrase].as_str())
            .unwrap_or(phrase);
        filled(said, fill)
    }

    /// The glyph role a thing shows, or "".
    #[must_use]
    pub fn glyph(&self, id: &str) -> String {
        let role = self
            .things
            .get(id)
            .and_then(|thing| thing["glyph"].as_str());
        role.unwrap_or_default().to_owned()
    }
}

/// Words with each `{name}` replaced by its value.
fn filled(words: &str, fill: &[(&str, &str)]) -> String {
    fill.iter().fold(words.to_owned(), |said, (name, value)| {
        said.replace(&format!("{{{name}}}"), value)
    })
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;

//! omni's table: each part of Omnipotus, the nouns it holds and the
//! command each noun's actions run, read from routes.json, core's own.
//! A table that would make two lines answer one word is refused as it's
//! read, so a word typed today can't come to mean something else.

use serde_json::Value;

/// The whole table: what bare `omni` runs and what that shows, and the
/// parts.
#[derive(Debug)]
pub struct Table {
    pub system: Vec<String>,
    pub about: String,
    pub parts: Vec<Part>,
}

/// A part of Omnipotus, as mycelium or solum, and the nouns it holds.
#[derive(Debug)]
pub struct Part {
    pub name: String,
    pub about: String,
    pub nouns: Vec<Noun>,
}

/// A thing a command acts on. One that runs a whole command, as eero,
/// hands it every word after its name; any other takes an action.
#[derive(Debug)]
pub struct Noun {
    pub name: String,
    pub plural: Option<String>,
    pub about: String,
    pub whole: Option<Vec<String>>,
    pub actions: Vec<Action>,
}

/// What a noun's action runs: a program and the words it starts with.
#[derive(Debug)]
pub struct Action {
    pub name: String,
    pub runs: Vec<String>,
    pub about: String,
}

impl Table {
    /// Reads a table from its JSON, refusing one whose words clash.
    pub fn read(json: &str) -> Result<Self, String> {
        let value: Value =
            serde_json::from_str(json).map_err(|error| format!("it isn't JSON: {error}"))?;
        let system = runs(&value["system"]["runs"], "system")?;
        let about = text(&value["system"], "about", "system")?;
        let parts = list(&value, "parts", "the table")?
            .iter()
            .map(part)
            .collect::<Result<Vec<_>, _>>()?;
        let table = Self {
            system,
            about,
            parts,
        };
        table.clashes()?;
        Ok(table)
    }

    /// The part a word names.
    pub fn part(&self, word: &str) -> Option<&Part> {
        self.parts.iter().find(|part| part.name == word)
    }

    /// The noun a word names, by its name or its plural, in any part.
    pub fn noun(&self, word: &str) -> Option<&Noun> {
        self.parts.iter().find_map(|part| part.noun(word))
    }

    /// Refuses a noun two parts hold, since typing it alone would reach
    /// only one; a noun named as another part is, which typing alone
    /// would never reach; an action a noun holds twice; and, under a part
    /// that shares a noun's name, a noun its own noun's action would hide.
    fn clashes(&self) -> Result<(), String> {
        let mut seen: Vec<(&str, &str)> = Vec::new();
        for part in &self.parts {
            if self
                .parts
                .iter()
                .filter(|other| other.name == part.name)
                .count()
                > 1
            {
                return Err(format!("the part {} is in the table twice", part.name));
            }
            for noun in &part.nouns {
                for word in std::iter::once(&noun.name).chain(&noun.plural) {
                    if *word != part.name && self.part(word).is_some() {
                        return Err(format!("{word} is a noun of {} and a part", part.name));
                    }
                    match seen.iter().find(|(had, _)| *had == word.as_str()) {
                        Some((_, other)) if *other == part.name => {
                            return Err(format!("{word} names two nouns of {other}"));
                        }
                        Some((_, other)) => {
                            return Err(format!(
                                "{word} is a noun of both {other} and {}",
                                part.name
                            ));
                        }
                        None => {}
                    }
                    seen.push((word, &part.name));
                }
                for action in &noun.actions {
                    if noun
                        .actions
                        .iter()
                        .filter(|other| other.name == action.name)
                        .count()
                        > 1
                    {
                        return Err(format!(
                            "{} has the action {} twice",
                            noun.name, action.name
                        ));
                    }
                }
            }
            if let Some(own) = part.noun(&part.name) {
                for action in &own.actions {
                    if part.noun(&action.name).is_some() {
                        return Err(format!(
                            "{} {} is both {}'s action and a noun of the part",
                            part.name, action.name, own.name
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}

impl Part {
    /// The noun of this part a word names, by its name or its plural.
    pub fn noun(&self, word: &str) -> Option<&Noun> {
        self.nouns
            .iter()
            .find(|noun| noun.name == word || noun.plural.as_deref() == Some(word))
    }
}

impl Noun {
    /// The action of this noun a word names.
    pub fn action(&self, word: &str) -> Option<&Action> {
        self.actions.iter().find(|action| action.name == word)
    }
}

fn part(value: &Value) -> Result<Part, String> {
    let name = text(value, "name", "a part")?;
    let nouns = list(value, "nouns", &name)?
        .iter()
        .map(|noun| self::noun(noun, &name))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Part {
        about: text(value, "about", &name)?,
        name,
        nouns,
    })
}

fn noun(value: &Value, part: &str) -> Result<Noun, String> {
    let name = text(value, "name", &format!("a noun of {part}"))?;
    let whole = match &value["runs"] {
        Value::Null => None,
        runs => Some(self::runs(runs, &name)?),
    };
    let actions = match &value["actions"] {
        Value::Null => Vec::new(),
        _ => list(value, "actions", &name)?
            .iter()
            .map(|action| self::action(action, &name))
            .collect::<Result<Vec<_>, _>>()?,
    };
    if whole.is_some() == !actions.is_empty() {
        return Err(format!(
            "{name} needs either actions or a command it runs whole"
        ));
    }
    let plural = match &value["plural"] {
        Value::Null => None,
        _ => Some(text(value, "plural", &name)?),
    };
    Ok(Noun {
        about: text(value, "about", &name)?,
        name,
        plural,
        whole,
        actions,
    })
}

fn action(value: &Value, noun: &str) -> Result<Action, String> {
    let name = text(value, "name", &format!("an action of {noun}"))?;
    let whose = format!("{noun} {name}");
    Ok(Action {
        runs: runs(&value["runs"], &whose)?,
        about: text(value, "about", &whose)?,
        name,
    })
}

fn text(value: &Value, key: &str, whose: &str) -> Result<String, String> {
    match value[key].as_str() {
        Some(text) if !text.is_empty() => Ok(text.to_owned()),
        _ => Err(format!("{whose} has no {key}")),
    }
}

fn list<'a>(value: &'a Value, key: &str, whose: &str) -> Result<&'a Vec<Value>, String> {
    value[key]
        .as_array()
        .filter(|items| !items.is_empty())
        .ok_or_else(|| format!("{whose} has no {key}"))
}

/// The words a route runs: a program and any words after it, none empty.
fn runs(value: &Value, whose: &str) -> Result<Vec<String>, String> {
    let words: Option<Vec<String>> = value.as_array().and_then(|words| {
        words
            .iter()
            .map(|word| {
                word.as_str()
                    .filter(|word| !word.is_empty())
                    .map(str::to_owned)
            })
            .collect()
    });
    words
        .filter(|words| !words.is_empty())
        .ok_or_else(|| format!("{whose} runs no command"))
}

#[cfg(test)]
mod tests;

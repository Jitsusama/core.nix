//! omni's table: each part of Omnipotus, the nouns it holds and the
//! command each noun's actions run, read from routes.json, core's own.
//! A table that would make two lines answer one word is refused as it's
//! read, so a word typed today can't come to mean something else.

use serde_json::Value;

/// The whole table: what bare `omni` runs and what that shows, and the
/// parts. `completes` names the programs that answer Tab themselves,
/// asked as the terminal kit's script asks, so Tab past a route to one
/// is that program's to answer and not omni's (resolve.rs).
#[derive(Debug)]
pub struct Table {
    pub system: Vec<String>,
    pub about: String,
    pub parts: Vec<Part>,
    pub completes: Vec<String>,
}

/// A part of Omnipotus, as mycelium or solum, and the nouns it holds.
/// `had` names the nouns it held before that another part holds now,
/// still answered under it but never listed, so a line typed through it
/// before the move keeps working.
#[derive(Debug)]
pub struct Part {
    pub name: String,
    pub about: String,
    pub nouns: Vec<Noun>,
    pub had: Vec<String>,
}

/// A thing a command acts on. One that runs a whole command, as eero,
/// hands it every word after its name; any other takes an action. `was`
/// holds the words it went by before, still answered but never listed,
/// so a line typed before the rename keeps working; `unsaid` marks one
/// given words that may be private, which a refusal never says back. The
/// kit, finding one anywhere, says no shared flag back in any refusal, and
/// puts a misspelt part holding it right to that part's help alone.
#[derive(Debug)]
pub struct Noun {
    pub name: String,
    pub plural: Option<String>,
    pub was: Vec<String>,
    pub unsaid: bool,
    pub about: String,
    pub whole: Option<Vec<String>>,
    pub actions: Vec<Action>,
}

/// What a noun's action runs: a program and the words it starts with,
/// and the words it went by before, as a noun's are.
#[derive(Debug)]
pub struct Action {
    pub name: String,
    pub was: Vec<String>,
    pub runs: Vec<String>,
    pub about: String,
}

/// The words omni and its kit answer at its root, which no part or noun
/// may take, since typed alone it would never be reached: `completion`
/// is the kit's, kept before the kit answers it so no noun takes it first.
const OWN: [&str; 3] = ["status", "help", "completion"];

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
            completes: words(&value, "completes", "the table")?,
        };
        table.clashes()?;
        table.unrouted()?;
        Ok(table)
    }

    /// Refuses a program said to complete that no route runs, since
    /// Tab never reaches it: a route that moved to another program
    /// leaves its name here to mean nothing.
    fn unrouted(&self) -> Result<(), String> {
        let nouns = || self.parts.iter().flat_map(|part| &part.nouns);
        let whole = nouns().filter_map(|noun| noun.whole.as_ref());
        let acted = nouns().flat_map(|noun| noun.actions.iter().map(|action| &action.runs));
        let programs: Vec<&String> = whole.chain(acted).filter_map(|runs| runs.first()).collect();
        match self
            .completes
            .iter()
            .find(|named| !programs.contains(named))
        {
            Some(named) => Err(format!("{named} completes, and no route runs it")),
            None => Ok(()),
        }
    }

    /// The part a word names.
    pub fn part(&self, word: &str) -> Option<&Part> {
        self.parts.iter().find(|part| part.name == word)
    }

    /// The noun a word names, by any word it answers to, in any part.
    pub fn noun(&self, word: &str) -> Option<&Noun> {
        self.parts.iter().find_map(|part| part.noun(word))
    }

    /// The noun a word names that `part` held before, now another's.
    pub fn held_before(&self, part: &Part, word: &str) -> Option<&Noun> {
        self.noun(word).filter(|noun| part.had.contains(&noun.name))
    }

    /// Refuses a part having held a noun no other part holds now, since
    /// no line through it could reach one.
    fn moved(&self, part: &Part) -> Result<(), String> {
        for word in &part.had {
            let elsewhere = self
                .parts
                .iter()
                .filter(|other| other.name != part.name)
                .any(|other| other.nouns.iter().any(|noun| noun.name == *word));
            if !elsewhere {
                return Err(format!(
                    "{} had {word}, which no other part holds",
                    part.name
                ));
            }
        }
        Ok(())
    }

    /// Refuses a part or noun taking a word omni answers itself; a noun
    /// two parts hold, since typing it alone would reach only one; a noun
    /// named as another part is, which typing alone would never reach; an
    /// action a noun holds twice; under a part that shares a noun's name,
    /// a noun its own noun's action would hide; and a part having held a
    /// noun no other part holds.
    fn clashes(&self) -> Result<(), String> {
        let mut seen: Vec<(&str, &str)> = Vec::new();
        for part in &self.parts {
            self.moved(part)?;
            if OWN.contains(&part.name.as_str()) {
                return Err(format!(
                    "{} is omni's own word, so no part may take it",
                    part.name
                ));
            }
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
                for word in noun.words() {
                    if OWN.contains(&word) {
                        return Err(format!("{word} is omni's own word, so no noun may take it"));
                    }
                    if word != part.name && self.part(word).is_some() {
                        return Err(format!("{word} is a noun of {} and a part", part.name));
                    }
                    match seen.iter().find(|(had, _)| *had == word) {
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
                    for word in action.words() {
                        if noun
                            .actions
                            .iter()
                            .filter(|other| other.words().any(|had| had == word))
                            .count()
                            > 1
                        {
                            return Err(format!("{} has the action {word} twice", noun.name));
                        }
                    }
                }
            }
            if let Some(own) = part.noun(&part.name) {
                for word in own.actions.iter().flat_map(Action::words) {
                    if part.noun(word).is_some() {
                        return Err(format!(
                            "{} {word} is both {}'s action and a noun of the part",
                            part.name, own.name
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}

impl Part {
    /// The noun of this part a word names, by any word it answers to.
    pub fn noun(&self, word: &str) -> Option<&Noun> {
        self.nouns
            .iter()
            .find(|noun| noun.words().any(|had| had == word))
    }
}

impl Noun {
    /// The action of this noun a word names, by its name or a word it
    /// went by before.
    pub fn action(&self, word: &str) -> Option<&Action> {
        self.actions
            .iter()
            .find(|action| action.words().any(|had| had == word))
    }

    /// Every word it answers to: its name, its plural and what it was.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        std::iter::once(&self.name)
            .chain(&self.plural)
            .chain(&self.was)
            .map(String::as_str)
    }
}

impl Action {
    /// Every word it answers to: its name and what it was.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        std::iter::once(&self.name)
            .chain(&self.was)
            .map(String::as_str)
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
        had: words(value, "had", &name)?,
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
    if whole.is_some() != actions.is_empty() {
        return Err(format!(
            "{name} needs either actions or a command it runs whole"
        ));
    }
    let plural = match &value["plural"] {
        Value::Null => None,
        _ => Some(text(value, "plural", &name)?),
    };
    let unsaid = match &value["unsaid"] {
        Value::Null => false,
        Value::Bool(unsaid) => *unsaid,
        _ => return Err(format!("{name}'s unsaid is neither true nor false")),
    };
    Ok(Noun {
        about: text(value, "about", &name)?,
        was: words(value, "was", &name)?,
        name,
        plural,
        unsaid,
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
        was: words(value, "was", &whose)?,
        name,
    })
}

/// The words a noun or action went by before, or the nouns a part held
/// before, under `key`: none empty, and none at all where it says none.
fn words(value: &Value, key: &str, whose: &str) -> Result<Vec<String>, String> {
    match &value[key] {
        Value::Null => Ok(Vec::new()),
        words => {
            runs(words, whose).map_err(|_| format!("{whose}'s {key} holds an empty word or none"))
        }
    }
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

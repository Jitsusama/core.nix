//! The person's desks: the quests the table of what speaks names to be
//! fed what is asked of the person and no cell claims, and how a desk
//! is read from what the table's file says, refused in the node's own
//! words where it is out of shape.

use std::collections::BTreeSet;
use std::fmt;

use serde::Deserialize;
use serde::de::{self, IntoDeserializer, MapAccess, SeqAccess, Visitor};

use crate::feed::{self, Reason};

/// A desk: a quest fed what is asked of the person for one reason and
/// no cell claims, of the authors and in the repositories the person
/// names for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desk {
    quest: String,
    reason: Reason,
    /// Its authors, in lower case, of which it names one at least:
    /// each a GitHub login or another host's address.
    by: BTreeSet<String>,
    /// The repositories it keeps to, in lower case, where it names any.
    within: Option<BTreeSet<String>>,
}

impl Desk {
    /// The quest whose cells are its.
    #[must_use]
    pub fn quest(&self) -> &str {
        &self.quest
    }

    /// Why an item is one of its.
    #[must_use]
    pub fn reason(&self) -> Reason {
        self.reason
    }

    /// Whether `author` is one it names, ASCII case aside, as GitHub
    /// holds a login and a host an address.
    #[must_use]
    pub fn by(&self, author: &str) -> bool {
        self.by.contains(&author.to_ascii_lowercase())
    }

    /// The authors it names, each in lower case: a GitHub login or
    /// another host's address.
    pub fn authors(&self) -> impl Iterator<Item = &str> {
        self.by.iter().map(String::as_str)
    }

    /// Whether a change of `repo` is in what it keeps to, ASCII case
    /// aside: any is, where it names no repository.
    #[must_use]
    pub fn within(&self, repo: &str) -> bool {
        self.within
            .as_ref()
            .is_none_or(|within| within.contains(&repo.to_ascii_lowercase()))
    }

    /// Whether it is the desk for the rest: fed each change no live
    /// cell claims and no desk naming authors holds.
    #[must_use]
    pub fn rest(&self) -> bool {
        todo!()
    }

    /// Whether the node starts a cell for it where none runs.
    #[must_use]
    pub fn starts(&self) -> bool {
        todo!()
    }

    /// The most cells the node keeps started for it at once.
    #[must_use]
    pub fn lanes(&self) -> u8 {
        todo!()
    }

    /// The machine its cells start on, where it names one.
    #[must_use]
    pub fn on(&self) -> Option<&str> {
        todo!()
    }
}

/// What the file says at one place, read by its shape alone and kept
/// as written: a set of fields keeps every field it says, one said
/// twice included, which a reader that keeps the last would hide.
pub(super) enum Said {
    /// A set of fields, each by its name, in the file's order.
    Fields(Vec<(String, Self)>),
    /// A list.
    List(Vec<Self>),
    /// Words.
    Text(String),
    /// A number, a yes or no, or nothing.
    Other,
}

impl Said {
    /// Its words, where it is words.
    fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The names it lists, where it is a list of nothing but words.
    fn names(&self) -> Option<Vec<&str>> {
        match self {
            Self::List(each) => each.iter().map(Self::text).collect(),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for Said {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        from.deserialize_any(Shapes)
    }
}

/// Reads a [`Said`] of whatever a file of JSON holds.
struct Shapes;

impl<'de> Visitor<'de> for Shapes {
    type Value = Said;

    fn expecting(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("anything a file of JSON may say")
    }

    fn visit_bool<E: de::Error>(self, _: bool) -> Result<Said, E> {
        Ok(Said::Other)
    }

    fn visit_i64<E: de::Error>(self, _: i64) -> Result<Said, E> {
        Ok(Said::Other)
    }

    fn visit_u64<E: de::Error>(self, _: u64) -> Result<Said, E> {
        Ok(Said::Other)
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Said, E> {
        Ok(Said::Other)
    }

    fn visit_unit<E: de::Error>(self) -> Result<Said, E> {
        Ok(Said::Other)
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Said, E> {
        Ok(Said::Text(text.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Said, A::Error> {
        let mut each = Vec::new();
        while let Some(one) = list.next_element()? {
            each.push(one);
        }
        Ok(Said::List(each))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut fields: A) -> Result<Said, A::Error> {
        let mut each = Vec::new();
        while let Some(field) = fields.next_entry()? {
            each.push(field);
        }
        Ok(Said::Fields(each))
    }
}

/// The fields a desk may hold.
const DESK_FIELDS: [&str; 4] = ["quest", "reason", "by", "in"];

/// The desks `said` lists, or why the table isn't taken: none where the
/// file says nothing of desks. A desk refused is said by its place in
/// the list, counted from one, which is the node's own word for it:
/// one quest may have several.
pub(super) fn desks_of(said: Option<&Said>) -> Result<Vec<Desk>, String> {
    match said {
        None => Ok(Vec::new()),
        Some(Said::List(desks)) => desks
            .iter()
            .enumerate()
            .map(|(before, desk)| desk_of(before + 1, desk))
            .collect(),
        Some(_) => Err("`desks` is no list of desks".to_owned()),
    }
}

/// The reason `said` words, where it is a word and a reason's: read
/// of words alone, so of no other shape a reader would take a reason
/// from.
fn reason_of(said: &Said) -> Option<Reason> {
    let worded: Result<Reason, de::value::Error> =
        Reason::deserialize(said.text()?.into_deserializer());
    worded.ok()
}

/// The desk `said` writes, the list's `place`th, or why it is none, in
/// words that say its place and nothing else it wrote but its quest,
/// which they say of a desk refused past these three: one that is no
/// set of fields, says a field twice, or names its quest by what has
/// no quest id's shape. So never a login written as an author, though
/// one written as the quest is said, since a login has a quest id's
/// shape. A field said twice is refused, so
/// no desk is taken as other than a person reads it at the first. A
/// desk is for reviews asked, the one reason a desk is fed for, and
/// names at least one author, so none takes every author's changes by
/// leaving them out; and one that says `in` names a repository, so
/// none keeps to every repository by naming none.
fn desk_of(place: usize, said: &Said) -> Result<Desk, String> {
    let Said::Fields(fields) = said else {
        return Err(format!("desk {place} is no set of fields"));
    };
    let twice = fields.iter().enumerate().any(|(before, (field, _))| {
        fields
            .iter()
            .take(before)
            .any(|(earlier, _)| earlier == field)
    });
    if twice {
        return Err(format!("desk {place} says a field twice"));
    }
    let field = |name: &str| {
        fields
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, said)| said)
    };
    let Some(quest) = field("quest")
        .and_then(Said::text)
        .filter(|quest| crate::forage::is_quest_id(quest))
    else {
        return Err(format!(
            "desk {place} names its quest by what is no quest's id"
        ));
    };
    let of = format!("desk {place}, of {quest},");
    if fields
        .iter()
        .any(|(field, _)| !DESK_FIELDS.contains(&field.as_str()))
    {
        return Err(format!("{of} holds a field no desk has"));
    }
    match field("reason").and_then(reason_of) {
        Some(Reason::ReviewAsked) => {}
        Some(Reason::SummaryWritten) => {
            return Err(format!(
                "{of} is for summaries written, and a desk is fed only reviews asked"
            ));
        }
        None => return Err(format!("{of} gives no reason an item is asked for")),
    }
    let lower = |names: &[&str]| -> BTreeSet<String> {
        names.iter().map(|name| name.to_ascii_lowercase()).collect()
    };
    let by = match field("by") {
        None => Vec::new(),
        Some(by) => by
            .names()
            .ok_or_else(|| format!("{of} says `by` as what is no list of logins"))?,
    };
    if by.is_empty() {
        return Err(format!(
            "{of} names no author, and a desk for reviews asked takes only the changes of \
             the authors it names"
        ));
    }
    if !by
        .iter()
        .all(|author| feed::is_login(author) || feed::is_address(author))
    {
        return Err(format!(
            "{of} names an author that is no GitHub login and no address"
        ));
    }
    let within = match field("in") {
        None => None,
        Some(within) => {
            let within = within
                .names()
                .ok_or_else(|| format!("{of} says `in` as what is no list of repositories"))?;
            if within.is_empty() {
                return Err(format!("{of} says `in` and names no repository"));
            }
            if !within.iter().all(|repo| feed::is_repo(repo)) {
                return Err(format!("{of} names a repository that isn't owner/name"));
            }
            Some(lower(&within))
        }
    };
    Ok(Desk {
        quest: quest.to_owned(),
        reason: Reason::ReviewAsked,
        by: lower(&by),
        within,
    })
}

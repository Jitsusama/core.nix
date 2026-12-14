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
/// names for it, or, for the desk for the rest, of every author no
/// other desk names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desk {
    quest: String,
    reason: Reason,
    /// Its authors, in lower case, of which it names one at least
    /// unless it is the desk for the rest, which names none: each a
    /// GitHub login or another host's address.
    by: BTreeSet<String>,
    /// The repositories it keeps to, in lower case, where it names any.
    within: Option<BTreeSet<String>>,
    /// Whether it is the desk for the rest.
    rest: bool,
    /// How its cells are started, where the node starts them.
    starts: Option<Starts>,
}

/// How the node starts a desk's cells: how many at most at once, and
/// the machine they start on where the desk names one.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Starts {
    lanes: u8,
    on: Option<String>,
}

/// The most cells started for a desk at once where it says no `lanes`.
pub const LANES: u8 = 4;

/// The most `lanes` a desk may say.
const MOST_LANES: u64 = 16;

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

    /// `author`, as this desk names it, where it names it, ASCII case
    /// aside: the table's own word, never the one it was matched to.
    #[must_use]
    pub fn named(&self, author: &str) -> Option<&str> {
        self.by
            .get(&author.to_ascii_lowercase())
            .map(String::as_str)
    }

    /// Whether it is the desk for the rest: fed each change no live
    /// cell claims and no desk naming authors holds.
    #[must_use]
    pub fn rest(&self) -> bool {
        self.rest
    }

    /// Whether the node starts a cell for it where none runs.
    #[must_use]
    pub fn starts(&self) -> bool {
        self.starts.is_some()
    }

    /// The most cells the node keeps started for it at once: [`LANES`]
    /// where it says none, or starts none.
    #[must_use]
    pub fn lanes(&self) -> u8 {
        self.starts.as_ref().map_or(LANES, |starts| starts.lanes)
    }

    /// The machine its cells start on, where it names one.
    #[must_use]
    pub fn on(&self) -> Option<&str> {
        self.starts.as_ref().and_then(|starts| starts.on.as_deref())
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
    /// A yes or a no.
    Yes(bool),
    /// A whole number, none below nought.
    Whole(u64),
    /// Another number, or nothing.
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

    fn visit_bool<E: de::Error>(self, yes: bool) -> Result<Said, E> {
        Ok(Said::Yes(yes))
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<Said, E> {
        Ok(u64::try_from(number).map_or(Said::Other, Said::Whole))
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<Said, E> {
        Ok(Said::Whole(number))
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
const DESK_FIELDS: [&str; 8] = [
    "quest", "reason", "by", "in", "rest", "starts", "lanes", "on",
];

/// The desks `said` lists, or why the table isn't taken: none where the
/// file says nothing of desks. A desk refused is said by its place in
/// the list, counted from one, which is the node's own word for it:
/// one quest may have several.
pub(super) fn desks_of(said: Option<&Said>) -> Result<Vec<Desk>, String> {
    let desks = match said {
        None => Vec::new(),
        Some(Said::List(desks)) => desks
            .iter()
            .enumerate()
            .map(|(before, desk)| desk_of(before + 1, desk))
            .collect::<Result<_, _>>()?,
        Some(_) => return Err("`desks` is no list of desks".to_owned()),
    };
    let mut rests = (desks.iter().enumerate())
        .filter(|(_, desk)| desk.rest)
        .map(|(before, _)| before + 1);
    if let (Some(one), Some(other)) = (rests.next(), rests.next()) {
        return Err(format!(
            "desks {one} and {other} both say `rest`, and one desk at most is the desk for the \
             rest"
        ));
    }
    Ok(desks)
}

/// Why `desks` aren't taken by the node of `machine`, where they
/// aren't: a desk whose cells start on another machine, since a
/// desk's cells start where it is fed until feedings cross the link.
/// The first such is said, by its place in the list.
pub(super) fn placed(desks: &[Desk], machine: &str) -> Result<(), String> {
    let elsewhere = (desks.iter().enumerate())
        .find_map(|(before, desk)| Some((before + 1, desk.on().filter(|on| *on != machine)?)));
    match elsewhere {
        None => Ok(()),
        Some((place, on)) => Err(format!(
            "desk {place}: on names {on}, which isn't this node's machine; a desk's cells \
             start where it is fed until feedings cross the link"
        )),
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
/// leaving them out, but for the desk for the rest, which says `rest`
/// and names none; and one that says `in` names a repository, so none
/// keeps to every repository by naming none. One that says `starts`
/// may bound its cells' `lanes` and name the machine they start `on`.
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
    let rest = yes_of(&of, "rest", field("rest"))?;
    if rest && field("by").is_some() {
        return Err(format!(
            "{of} says `rest` and names authors in `by`, and a desk is either the desk for \
             the rest or one for the authors it names"
        ));
    }
    let starts = starts_of(&of, field)?;
    let by = match field("by") {
        None => Vec::new(),
        Some(by) => by
            .names()
            .ok_or_else(|| format!("{of} says `by` as what is no list of logins"))?,
    };
    if by.is_empty() && !rest {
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
        rest,
        starts,
    })
}

/// Whether the desk `of` says its yes-or-no `field`, `said` where it
/// says it: true alone is a yes, and anything else it may say is
/// refused, so none is read as other than a person reads it.
fn yes_of(of: &str, field: &str, said: Option<&Said>) -> Result<bool, String> {
    match said {
        None => Ok(false),
        Some(Said::Yes(true)) => Ok(true),
        Some(_) => Err(format!("{of} says `{field}` as what isn't true")),
    }
}

/// How the node starts the cells of the desk `of`, by its `field`s,
/// where it says `starts`: within its `lanes`, of 1 to 16, and on the
/// machine its `on` names, where it names one. Either said without
/// `starts` is refused, since it would say what nothing does.
fn starts_of<'a>(
    of: &str,
    field: impl Fn(&str) -> Option<&'a Said>,
) -> Result<Option<Starts>, String> {
    let starts = yes_of(of, "starts", field("starts"))?;
    for (word, what) in [("lanes", "bounds"), ("on", "places")] {
        if !starts && field(word).is_some() {
            return Err(format!(
                "{of} says `{word}` without `starts`, and `{word}` {what} only the cells a \
                 desk starts"
            ));
        }
    }
    if !starts {
        return Ok(None);
    }
    let lanes = match field("lanes") {
        None => LANES,
        Some(Said::Whole(lanes)) if (1..=MOST_LANES).contains(lanes) => {
            u8::try_from(*lanes).unwrap_or(LANES)
        }
        Some(_) => {
            return Err(format!(
                "{of} says `lanes` as what is no whole number from 1 to {MOST_LANES}"
            ));
        }
    };
    let on = match field("on") {
        None => None,
        Some(on) => Some(
            on.text()
                .filter(|on| crate::steer::is_machine(on))
                .ok_or_else(|| format!("{of} says `on` as what is no machine's name"))?
                .to_owned(),
        ),
    };
    Ok(Some(Starts { lanes, on }))
}

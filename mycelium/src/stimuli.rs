//! Stimuli: what a receptor says on its network when more is asked of its
//! person, and the table that says which sources may say anything.
//!
//! The table is the person's: which sources may speak, kept in a file
//! only root or the Nix store holds, so no agent can make a source louder.
//! A source the table doesn't name is silent, and so is every source when
//! the file isn't sealed so. The sender never sets its own strength.
//!
//! The table also names the person's desks: the quests that are fed
//! what is asked of the person and no cell claims, each for the
//! authors it names, so which strangers' asks may reach a cell that
//! acts on them is the person's word and no agent's.
//!
//! What is said is built from counts alone, since a receptor's record
//! holds nothing else: the source's name and digits, never a message's
//! text, its sender or its subject. It is always an fyi, so it starts no
//! session's turn and asks nothing; a session that hears it weighs it as a
//! fact, and it grants nothing, starts nothing and steers nothing. A
//! source says at most once in [`QUIET_FOR`], however often its count
//! climbs.
//!
//! Long because its tests, over half of it, say each shape a table or
//! a desk may be refused for a row apiece, and each name that could be
//! read as a receptor's.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use jiff::Timestamp;
use serde::Deserialize;
use serde::de::{self, IntoDeserializer, MapAccess, SeqAccess, Visitor};

use crate::feed::{self, Reason};
use crate::group::Group;
use crate::receptor::{Record, Source};
use crate::record::Intent;
use crate::wire::Draft;

/// The least time between two things one source says: ten minutes, the
/// budget of one interruption a control room allows its people.
pub const QUIET_FOR: i64 = 600;

/// The person's table of which sources may say what more is asked of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Table {
    say: BTreeSet<Source>,
    desks: Vec<Desk>,
}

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

/// The table as its file holds it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    #[serde(default)]
    say: BTreeSet<Source>,
    /// What the file says of desks, whatever its shape, so that a
    /// wrong one is refused in this file's words and never in a
    /// reader's, which say back what was written.
    #[serde(default, deserialize_with = "written")]
    desks: Option<Said>,
}

/// What a field holds where the file says it at all, a null included,
/// so one said as nothing isn't read as one left out.
fn written<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Option<Said>, D::Error> {
    Said::deserialize(from).map(Some)
}

/// What the file says at one place, read by its shape alone and kept
/// as written: a set of fields keeps every field it says, one said
/// twice included, which a reader that keeps the last would hide.
enum Said {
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
fn desks_of(said: Option<&Said>) -> Result<Vec<Desk>, String> {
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

impl Table {
    /// A table in which every source is silent.
    #[must_use]
    pub fn silent() -> Self {
        Self::default()
    }

    /// The table `file` holds, taken only where no account but `declarers`
    /// can change it, as what a machine declares is (`declared`), by the
    /// node of `machine`. Unnamed, unsealed, no plain file, unreadable or
    /// malformed, every source is silent, and why is said, for the node
    /// to say as it starts.
    #[must_use]
    pub fn read(file: Option<&Path>, declarers: &[u32], _machine: &str) -> (Self, Option<String>) {
        let Some(file) = file else {
            return (Self::silent(), None);
        };
        let taken = crate::declared::sealed(file, declarers)
            .and_then(|()| crate::plain_file::read(file).map_err(|error| error.to_string()))
            .and_then(|text| {
                serde_json::from_slice::<Written>(&text).map_err(|error| error.to_string())
            })
            .and_then(|written| {
                // A receptor of `changes`, or of a source a table of
                // senses says, counts nothing for its person, so the
                // table names none of them.
                match written
                    .say
                    .iter()
                    .find(|each| Source::named(each.name()).is_none())
                {
                    Some(source) => Err(format!("{} is no source that speaks", source.name())),
                    None => Ok(written),
                }
            })
            .and_then(|written| {
                let desks = desks_of(written.desks.as_ref())?;
                Ok(Self {
                    say: written.say,
                    desks,
                })
            });
        match taken {
            Ok(table) => (table, None),
            Err(why) => (
                Self::silent(),
                Some(format!(
                    "every source is silent, since {} isn't taken: {why}",
                    file.display()
                )),
            ),
        }
    }

    /// Whether `source` may say what more is asked of its person.
    #[must_use]
    pub fn says(&self, source: Source) -> bool {
        self.say.contains(&source)
    }

    /// The person's desks, in the table's order.
    #[must_use]
    pub fn desks(&self) -> &[Desk] {
        &self.desks
    }

    /// A table saying `sources` and naming no desk.
    #[cfg(test)]
    pub(crate) fn saying(sources: &[Source]) -> Self {
        Self {
            say: sources.iter().copied().collect(),
            desks: Vec::new(),
        }
    }
}

/// The name a receptor cell is known by, as the cells kind lists it:
/// `github@kestrel`.
#[must_use]
pub fn cell(source: Source, machine: &str) -> String {
    format!("{}@{machine}", source.name())
}

/// Whether `from` names a receptor cell, of any machine, or could be read
/// as one: what only a receptor's own node may say as. The part before the
/// `@` counts as a source's name with its case, digits, punctuation and
/// spaces set aside, so `GitHub@kestrel` or `git-hub@kestrel` is one.
/// A source is any a receptor may be of ([`Source::of`]): one of the
/// seven, `changes`, or whatever a table of senses could say, which is
/// any 1 to 16 letters. So every `NAME@MACHINE` of so few letters is a
/// receptor's, but the two the node itself speaks as, `mycelium` and
/// `node`, which no source goes by; a session speaks as its address,
/// which holds no `@`. A receptor of `changes` or of a table's source
/// never speaks, and this is what keeps anyone else from speaking as
/// its cell. A name holding anything outside ASCII, anywhere, is one
/// too, since a look-alike such as a Cyrillic `і` or a full-width `＠`
/// would read as the cell to whoever hears it. The pi harness's
/// `readsAsReceptor` is this rule, case for case, so the two must
/// change together.
#[must_use]
pub fn speaks_as_receptor(from: &str) -> bool {
    !from.is_ascii()
        || from.split_once('@').is_some_and(|(said, _)| {
            let letters: String = said
                .chars()
                .filter(char::is_ascii_alphabetic)
                .map(|c| c.to_ascii_lowercase())
                .collect();
            Source::of(&letters).is_some()
        })
}

/// Whether `from` reads as the name `machine`'s node speaks as:
/// `mycelium` before its `@` once case, digits and punctuation are set
/// aside, as a receptor's name is read, and `machine` after it,
/// whatever its case and whichever of `-` and `_` it is spelled with.
#[must_use]
pub fn speaks_as_node(from: &str, machine: &str) -> bool {
    from.split_once('@').is_some_and(|(said, of)| {
        let letters: String = said
            .chars()
            .filter(char::is_ascii_alphabetic)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        letters == "mycelium"
            && of
                .replace('-', "_")
                .eq_ignore_ascii_case(&machine.replace('-', "_"))
    })
}

/// What each receptor last said, or was first seen at, so a count is said
/// only as it climbs.
#[derive(Debug, Default)]
pub struct Signals {
    /// The count asked of the person each source was last compared from.
    from: BTreeMap<Source, u32>,
    /// When each source last said anything.
    said_at: BTreeMap<Source, Timestamp>,
}

impl Signals {
    /// What this machine's receptors say, judged as `receptors` now stand,
    /// by `table`, at `now`. A receptor first seen says nothing, so a node
    /// that starts doesn't say what was already there. One whose count
    /// climbed says how far, once its last word is [`QUIET_FOR`] behind;
    /// until then the climb waits, compared from what was last said. A
    /// receptor of `changes` or of a source a table says counts nothing
    /// for its person and never signals, so nothing is kept of one.
    pub fn after(
        &mut self,
        receptors: &BTreeMap<Source, Record>,
        table: &Table,
        machine: &str,
        now: Timestamp,
    ) -> Vec<Draft> {
        let mut drafts = Vec::new();
        for (source, record) in receptors {
            if matches!(source, Source::Said(_)) {
                continue;
            }
            let asked = record.counts.addressed;
            let Some(was) = self.from.insert(*source, asked) else {
                continue;
            };
            if asked <= was || !table.says(*source) {
                continue;
            }
            let quiet = self
                .said_at
                .get(source)
                .is_none_or(|at| now.as_second() - at.as_second() >= QUIET_FOR);
            if !quiet {
                self.from.insert(*source, was);
                continue;
            }
            let Ok(network) = Group::new(source.network()) else {
                continue;
            };
            self.said_at.insert(*source, now);
            drafts.push(Draft {
                from: cell(*source, machine),
                groups: vec![network],
                intent: Some(Intent::Fyi),
                text: format!(
                    "{}: {asked} asked of you, up from {was}; {} today",
                    source.name(),
                    record.counts.today
                ),
                re: None,
                realm: None,
                proposes: false,
            });
        }
        drafts
    }
}

#[cfg(test)]
mod tests {
    mod on_no_pipe;
    mod rest_and_starts;
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;
    use crate::receptor::{Counts, State};

    fn at(text: &str) -> Timestamp {
        text.parse().expect("a time")
    }

    fn declarers() -> Vec<u32> {
        vec![0, 65534, rustix::process::getuid().as_raw()]
    }

    fn github(addressed: u32) -> BTreeMap<Source, Record> {
        BTreeMap::from([(
            Source::Github,
            Record {
                source: Source::Github,
                realm: "work".to_owned(),
                state: State::Reading,
                since: at("2026-11-16T14:00:00Z"),
                read_at: at("2026-11-16T14:00:00Z"),
                every: 300,
                pid: 4242,
                started: Some(700),
                counts: Counts {
                    hour: 1,
                    today: 3,
                    addressed,
                },
            },
        )])
    }

    fn loud() -> Table {
        Table::saying(&[Source::Github])
    }

    #[test]
    fn a_climbing_count_is_said_as_an_fyi_of_counts_on_its_network() {
        let mut signals = Signals::default();
        let now = at("2026-11-16T14:05:00Z");
        assert!(
            signals
                .after(&github(1), &loud(), "kestrel", now)
                .is_empty(),
            "a receptor first seen says nothing"
        );
        let said = signals.after(&github(2), &loud(), "kestrel", now);
        assert_eq!(said.len(), 1, "a climb is said once: {said:?}");
        let draft = &said[0];
        assert_eq!(draft.from, "github@kestrel", "as the receptor's cell");
        assert_eq!(
            draft.groups,
            vec![Group::new("outside.github").expect("a group")],
            "on its source's network alone"
        );
        assert_eq!(draft.intent, Some(Intent::Fyi), "an fyi, asking nothing");
        assert_eq!(draft.re, None, "answering nothing");
        assert_eq!(draft.realm, None, "crossing no realm");
        assert_eq!(
            draft.text, "github: 2 asked of you, up from 1; 3 today",
            "the source's name and counts, nothing read outside"
        );
    }

    #[test]
    fn a_count_that_holds_or_falls_says_nothing() {
        let mut signals = Signals::default();
        let now = at("2026-11-16T14:05:00Z");
        signals.after(&github(2), &loud(), "kestrel", now);
        assert!(
            signals
                .after(&github(2), &loud(), "kestrel", now)
                .is_empty(),
            "a count that holds says nothing"
        );
        assert!(
            signals
                .after(&github(1), &loud(), "kestrel", now)
                .is_empty(),
            "a count that falls says nothing"
        );
        assert_eq!(
            signals.after(&github(2), &loud(), "kestrel", now).len(),
            1,
            "and climbing again from there is said"
        );
    }

    #[test]
    fn a_source_the_table_leaves_out_is_silent() {
        let mut signals = Signals::default();
        let now = at("2026-11-16T14:05:00Z");
        signals.after(&github(1), &Table::silent(), "kestrel", now);
        assert!(
            signals
                .after(&github(5), &Table::silent(), "kestrel", now)
                .is_empty(),
            "a silent table says nothing"
        );
    }

    #[test]
    fn a_source_says_at_most_once_in_ten_minutes() {
        let mut signals = Signals::default();
        let first = at("2026-11-16T14:05:00Z");
        signals.after(&github(1), &loud(), "kestrel", first);
        assert_eq!(
            signals.after(&github(2), &loud(), "kestrel", first).len(),
            1
        );
        let soon = at("2026-11-16T14:14:59Z");
        assert!(
            signals
                .after(&github(3), &loud(), "kestrel", soon)
                .is_empty(),
            "within ten minutes, a climb waits"
        );
        let later = at("2026-11-16T14:15:00Z");
        let said = signals.after(&github(3), &loud(), "kestrel", later);
        assert_eq!(said.len(), 1, "once ten minutes pass, it is said: {said:?}");
        assert_eq!(
            said[0].text, "github: 3 asked of you, up from 2; 3 today",
            "from what was last said"
        );
    }

    #[test]
    fn only_a_sealed_table_is_taken_and_an_unnamed_one_is_silent() {
        assert_eq!(
            Table::read(None, &declarers(), "kestrel"),
            (Table::silent(), None),
            "no table named is silent, quietly"
        );
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("stimuli.json");
        fs::write(&file, r#"{"say": ["github"]}"#).expect("written");
        assert_eq!(
            Table::read(Some(&file), &declarers(), "kestrel").0,
            loud(),
            "a sealed table is taken"
        );
        let (refused, why) = Table::read(Some(&file), &[0, 65534], "kestrel");
        assert_eq!(refused, Table::silent(), "one another account owns isn't");
        assert!(
            why.is_some_and(|why| why.contains("isn't trusted")),
            "and why is said"
        );
        fs::set_permissions(&file, fs::Permissions::from_mode(0o666)).expect("opened");
        assert_eq!(
            Table::read(Some(&file), &declarers(), "kestrel").0,
            Table::silent(),
            "one any account may write isn't taken"
        );
    }

    #[test]
    fn a_table_naming_what_it_doesnt_know_is_silent() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("stimuli.json");
        for text in [
            r#"{"say": ["github"], "loudness": 11}"#,
            r#"{"say": ["fax"]}"#,
            r#"{"say": ["github", "changes"]}"#,
            "not json",
        ] {
            fs::write(&file, text).expect("written");
            assert_eq!(
                Table::read(Some(&file), &declarers(), "kestrel").0,
                Table::silent(),
                "{text} is silent"
            );
        }
    }

    /// What a table of `text` reads as, sealed in a folder of its own.
    fn table_of(text: &str) -> (Table, Option<String>) {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("stimuli.json");
        fs::write(&file, text).expect("written");
        Table::read(Some(&file), &declarers(), "kestrel")
    }

    #[test]
    fn a_table_naming_a_desk_by_its_authors_is_taken() {
        for text in [
            r#"{"say": ["github"], "desks": [{"quest": "QEST-20261118-KESTRL",
                "reason": "review-asked", "by": ["Osprey-Dev7"]}]}"#,
            r#"{"say": ["github"], "desks": [
                {"quest": "QEST-20261118-KESTRL", "reason": "review-asked",
                    "by": ["osprey-dev", "tern9"], "in": ["jsama/Tern", "jsama/skiff.rs"]},
                {"quest": "QEST-20261118-KESTRL", "reason": "review-asked", "by": ["wren"]},
                {"quest": "QEST-20261118-SKIFFS", "reason": "review-asked", "by": ["wren"]}]}"#,
            r#"{"say": ["github"], "desks": []}"#,
            // An author elsewhere than GitHub, as an address.
            r#"{"say": ["github", "reviews"], "desks": [{"quest": "QEST-20261118-KESTRL",
                "reason": "review-asked", "by": ["Heron.Dev@Harbour.example", "wren"],
                "in": ["jsama/tern"]}]}"#,
        ] {
            let (table, why) = table_of(text);
            assert_eq!(why, None, "a table of desks in shape wasn't taken: {text}");
            assert!(
                table.says(Source::Github),
                "a table naming desks says the sources it said before: {text}"
            );
        }
    }

    /// The node's own words for why `text` isn't taken, all of them,
    /// past the file's name: of a table that left every source silent.
    fn refused(text: &str) -> String {
        let (table, why) = table_of(text);
        assert_eq!(table, Table::silent(), "{text} left a source speaking");
        let why = why.expect("why a table isn't taken is said");
        let (_, words) = why
            .split_once("isn't taken: ")
            .expect("a table's refusal says the file, then why");
        words.to_owned()
    }

    #[test]
    fn a_desk_out_of_shape_leaves_every_source_silent_and_its_line_names_no_login() {
        let desk = |rest: &str| {
            format!(
                r#"{{"say": ["github"], "desks": [{{"quest": "QEST-20261118-KESTRL", {rest}}}]}}"#
            )
        };
        let of = "desk 1, of QEST-20261118-KESTRL,";
        let no_author = format!(
            "{of} names no author, and a desk for reviews asked takes only the changes of \
             the authors it names"
        );
        for (text, expected) in [
            (desk(r#""reason": "review-asked""#), no_author.clone()),
            (
                desk(r#""reason": "review-asked", "by": []"#),
                no_author.clone(),
            ),
            (
                desk(r#""reason": "review-asked", "by": ["wren", "osprey dev"]"#),
                format!("{of} names an author that is no GitHub login and no address"),
            ),
            (
                desk(r#""reason": "review-asked", "by": ["heron@harbour@example"]"#),
                format!("{of} names an author that is no GitHub login and no address"),
            ),
            (
                desk(r#""reason": "review-asked", "by": ["osprey-dev"], "in": []"#),
                format!("{of} says `in` and names no repository"),
            ),
            (
                desk(r#""reason": "review-asked", "by": ["osprey-dev"], "in": ["tern"]"#),
                format!("{of} names a repository that isn't owner/name"),
            ),
            (
                desk(r#""reason": "review-asked", "by": ["osprey-dev"], "in": ["wren"]"#),
                format!("{of} names a repository that isn't owner/name"),
            ),
            (
                desk(r#""reason": "summary-written""#),
                format!("{of} is for summaries written, and a desk is fed only reviews asked"),
            ),
            (
                desk(r#""reason": "summary-written", "by": ["osprey-dev"]"#),
                format!("{of} is for summaries written, and a desk is fed only reviews asked"),
            ),
            (
                desk(r#""reason": "review-done", "by": ["osprey-dev"]"#),
                format!("{of} gives no reason an item is asked for"),
            ),
            (
                desk(r#""reason": "review-asked", "by": ["osprey-dev"], "loudness": 11"#),
                format!("{of} holds a field no desk has"),
            ),
            (
                r#"{"say": ["github"], "desks": [{"quest": "../QEST-20261118-KESTRL",
                    "reason": "review-asked", "by": ["osprey-dev"]}]}"#
                    .to_owned(),
                "desk 1 names its quest by what is no quest's id".to_owned(),
            ),
            // Words of no quest id's shape, written where the quest
            // goes, which the line doesn't say back.
            (
                r#"{"say": ["github"], "desks": [{"quest": "osprey dev",
                    "reason": "review-asked", "by": ["wren"]}]}"#
                    .to_owned(),
                "desk 1 names its quest by what is no quest's id".to_owned(),
            ),
        ] {
            assert_eq!(
                refused(&text),
                expected,
                "{text} wasn't refused in those words and no others"
            );
        }
    }

    #[test]
    fn a_desk_is_refused_in_the_nodes_own_words_and_never_in_what_it_wrote() {
        let desk = |rest: &str| {
            format!(
                r#"{{"say": ["github"], "desks": [{{"quest": "QEST-20261118-KESTRL", {rest}}}]}}"#
            )
        };
        let table = |desks: &str| format!(r#"{{"say": ["github"], "desks": {desks}}}"#);
        let asked = r#""reason": "review-asked""#;
        let of = "desk 1, of QEST-20261118-KESTRL,";
        let no_logins = format!("{of} says `by` as what is no list of logins");
        let no_repos = format!("{of} says `in` as what is no list of repositories");
        let no_reason = format!("{of} gives no reason an item is asked for");
        for (text, expected) in [
            // A login where the list of them goes, which a reader's own
            // words for a wrong shape would say back.
            (desk(&format!(r#"{asked}, "by": "osprey-dev""#)), &no_logins),
            (desk(&format!(r#"{asked}, "by": ["wren", 7]"#)), &no_logins),
            (
                desk(&format!(r#"{asked}, "by": {{"osprey-dev": true}}"#)),
                &no_logins,
            ),
            (desk(&format!(r#"{asked}, "by": null"#)), &no_logins),
            // An `in` that names no repository is never every one.
            (
                desk(&format!(r#"{asked}, "by": ["osprey-dev"], "in": null"#)),
                &no_repos,
            ),
            (
                desk(&format!(
                    r#"{asked}, "by": ["osprey-dev"], "in": "wren/tern""#
                )),
                &no_repos,
            ),
            (
                desk(&format!(
                    r#"{asked}, "by": ["osprey-dev"], "in": ["jsama/tern", 7]"#
                )),
                &no_repos,
            ),
            (
                desk(r#""reason": "wren", "by": ["osprey-dev"]"#),
                &no_reason,
            ),
            (
                desk(r#""reason": ["review-asked"], "by": ["osprey-dev"]"#),
                &no_reason,
            ),
            (desk(r#""by": ["osprey-dev"]"#), &no_reason),
            // A reason as a typed reader would also take one: it is
            // said as its word and no other way.
            (
                desk(r#""reason": {"review-asked": null}, "by": ["osprey-dev"]"#),
                &no_reason,
            ),
            (
                desk(r#""reason": {"summary-written": null}, "by": ["osprey-dev"]"#),
                &no_reason,
            ),
            (
                desk(&format!(
                    r#"{asked}, "by": ["osprey-dev"], "wren": "osprey-dev""#
                )),
                &format!("{of} holds a field no desk has"),
            ),
            (
                table(r#""osprey-dev""#),
                &"`desks` is no list of desks".to_owned(),
            ),
            (table("null"), &"`desks` is no list of desks".to_owned()),
            (
                table(r#"["osprey-dev"]"#),
                &"desk 1 is no set of fields".to_owned(),
            ),
            (table("[null]"), &"desk 1 is no set of fields".to_owned()),
            (
                table(&format!(
                    r#"[{{"quest": ["wren"], {asked}, "by": ["osprey-dev"]}}]"#
                )),
                &"desk 1 names its quest by what is no quest's id".to_owned(),
            ),
        ] {
            assert_eq!(
                &refused(&text),
                expected,
                "{text} wasn't refused in those words and no others"
            );
        }
    }

    #[test]
    fn a_desk_saying_a_field_twice_is_refused_and_a_refusal_says_the_desks_place() {
        let table = |desks: &str| format!(r#"{{"say": ["github"], "desks": [{desks}]}}"#);
        let desk = |rest: &str| format!(r#"{{"quest": "QEST-20261118-KESTRL", {rest}}}"#);
        let asked = r#""reason": "review-asked""#;
        let good = desk(&format!(r#"{asked}, "by": ["wren"]"#));
        let twice = "desk 1 says a field twice";
        for (text, expected) in [
            // A reader keeping the last of a field said twice would
            // take each of these, as a desk other than the one a
            // person reads at its first saying.
            (
                table(&desk(&format!(
                    r#"{asked}, "by": ["wren"], "by": ["osprey-dev"]"#
                ))),
                twice,
            ),
            (
                table(&desk(&format!(
                    r#"{asked}, "by": ["wren"], "in": ["jsama/tern"], "in": ["jsama/skiff"]"#
                ))),
                twice,
            ),
            (
                table(&desk(&format!(
                    r#""reason": "summary-written", {asked}, "by": ["wren"]"#
                ))),
                twice,
            ),
            (
                table(&desk(&format!(
                    r#""quest": "QEST-20261118-SKIFFS", {asked}, "by": ["wren"]"#
                ))),
                twice,
            ),
            // Which desk is refused is said by its place, counted from
            // one: a quest may have several, and three refusals name
            // none.
            (
                table(&format!("{good}, {good}, {}", desk(asked))),
                "desk 3, of QEST-20261118-KESTRL, names no author, and a desk for reviews \
                 asked takes only the changes of the authors it names",
            ),
            (table(&format!("{good}, 7")), "desk 2 is no set of fields"),
            (
                table(&format!(
                    r#"{good}, {{"quest": "osprey dev", {asked}, "by": ["wren"]}}"#
                )),
                "desk 2 names its quest by what is no quest's id",
            ),
        ] {
            assert_eq!(
                refused(&text),
                expected,
                "{text} wasn't refused in those words and no others"
            );
        }
    }

    #[test]
    fn a_name_that_could_be_read_as_a_receptors_is_one() {
        for name in [
            "GitHub@kestrel",
            "git-hub@kestrel",
            " slack @kestrel",
            "github\u{200b}@kestrel",
            "g\u{0456}thub@kestrel",
            "github@kestrel.",
            // Digits are set aside, so this is GitHub's, the safe way round.
            "github2@kestrel",
            // A full-width @ is no @, but reads as one to whoever hears it.
            "github\u{ff20}kestrel",
            // A look-alike anywhere counts, even where what comes before
            // the @ spells no source: past the @, in a name with no @ at
            // all, and in the node's own name.
            "jsama@k\u{0435}strel",
            "j\u{0455}ama",
            "m\u{0443}celium@kestrel",
        ] {
            assert!(
                speaks_as_receptor(name),
                "{name:?} reads as a receptor's cell but wasn't taken as one"
            );
        }
        for name in ["mycelium@kestrel", "WCJQSG", "joel"] {
            assert!(
                !speaks_as_receptor(name),
                "{name:?} was taken as a receptor's cell"
            );
        }
    }

    #[test]
    fn a_name_a_said_source_s_receptor_could_bear_is_a_receptors_and_never_signals() {
        for name in [
            "changes@kestrel",
            "threads@skiff",
            "Thre-ads@skiff",
            "CHANGES 2@kestrel",
            "jsama@kestrel",
        ] {
            assert!(
                speaks_as_receptor(name),
                "{name:?} could be a receptor's cell, which never speaks, so nobody else may \
                 speak as it"
            );
        }
        for name in ["mycelium@kestrel", "node@skiff", "@4S6QRI", "threads"] {
            assert!(
                !speaks_as_receptor(name),
                "{name:?} was taken as a receptor's cell"
            );
        }
        let threads = Source::of("threads").expect("a receptor's source");
        let mut held = github(1);
        let mut record = held[&Source::Github].clone();
        record.source = threads;
        held.insert(threads, record);
        let mut signals = Signals::default();
        let now = at("2026-11-16T14:05:00Z");
        signals.after(&held, &loud(), "kestrel", now);
        assert_eq!(
            signals.from.keys().collect::<Vec<_>>(),
            [&Source::Github],
            "nothing is kept of a receptor that never signals, however many are planted"
        );
    }

    #[test]
    fn a_receptors_name_is_known_whatever_its_machine() {
        assert!(speaks_as_receptor("github@kestrel"), "a receptor of here");
        assert!(speaks_as_receptor("slack@skiff"), "a receptor of there");
        assert!(!speaks_as_receptor("mycelium@kestrel"), "the node's own");
        assert!(!speaks_as_receptor("joel"), "a person");
        assert!(!speaks_as_receptor("4S6QRI"), "a session");
    }
}

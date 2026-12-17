//! The realm's networks of ties as the node weaves them: who works with
//! whom now, read from the ties its messages make (`tie`), each tie
//! weighed by what is left of its strength and by the day's messages on
//! it, and woven as `networks::woven` says. A `woven:<name>` record names
//! each network's cells, the most strongly tied first, and its bridges,
//! so a client draws the very networks the node's own `network` records
//! hold, and says the title of the cell it is named for, so a network
//! reads as what its busiest cell works on.
//!
//! Every weaving starts from each cell alone, so the same ties weave the
//! same networks under the same names whatever was woven before, and a
//! node started anew weaves as one that ran all day. A network's name is
//! its heaviest cell's, so it moves as the talk does: a reader keys
//! nothing lasting on it. A weaving stands for a few seconds while every
//! cell goes by the names it did, so the network, cell and woven records
//! a burst of asks, or the watchers of one change, make are all made of
//! one, and the fold of the day's ties runs once for them. A session's
//! beat moves its presence but none of its names, so it weaves nothing
//! anew.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Value, json};

use super::tie::faded;
use crate::daemon;
use crate::networks::begun;
pub use crate::networks::woven::KIND;
use crate::networks::woven::{self, Tie, Woven};
use crate::record::Session;
use crate::swarm::{self, Standing};

/// The fields of a network of ties' record that change as it lives.
pub const LIVE: [&str; 3] = ["cells", "bridges", "title"];

/// Whether `kind`'s records are made of the realm's ties woven: a
/// network's, a cell's and a network of ties', as the node's `records`
/// makes each.
pub fn made_of_weaving(kind: &str) -> bool {
    [super::network::KIND, super::cell::KIND, KIND].contains(&kind)
}

/// How long a weaving stands, in milliseconds, before the next asked
/// for is woven anew. Ties fade over hours, so a weaving five seconds
/// old says what one woven now would, where no cell came, went or
/// arrived since.
const FRESH: i64 = 5_000;

/// Each name a cell goes by, by that name, as the cell the tie records
/// name: what a weaving is woven of besides the ties, which changes as
/// a cell comes, goes or arrives from another machine.
pub type Who = HashMap<String, String>;

/// A tie record's key's start, before its two cells.
const TIE: &str = "tie:";

/// What a tie record's key puts between its two cells.
const BETWEEN: char = '~';

/// How far a weaving moved from the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Moved {
    /// It wove the same networks.
    Nothing,
    /// A network's cells stand in another order, or others of them
    /// are bridges, while each cell is woven where it was and under
    /// the name it was: no cell's own record says otherwise.
    Within,
    /// A cell is woven in another network or in none, or its network
    /// goes by another name.
    Cells,
}

impl Moved {
    /// How far `now` moved from `was`.
    fn of(was: &[Woven], now: &[Woven]) -> Self {
        let cells = |woven: &'_ [Woven]| -> BTreeMap<String, BTreeSet<String>> {
            let named = |network: &Woven| network.cells.iter().cloned().collect();
            let woven = woven.iter();
            woven
                .map(|network| (network.name.clone(), named(network)))
                .collect()
        };
        if was == now {
            Self::Nothing
        } else if cells(was) == cells(now) {
            Self::Within
        } else {
            Self::Cells
        }
    }
}

/// The last weaving, and how far one moved from the one before it
/// since that was last told.
#[derive(Default)]
pub struct Weaving {
    /// The last weaving, held while the next is woven, so two asking at
    /// once take turns.
    turn: Mutex<Option<Arc<Weave>>>,
    /// The same weaving, kept apart while it stands, so a reader taking
    /// it never waits out a weaving begun since.
    stands: Mutex<Option<Arc<Weave>>>,
    /// The furthest a weaving moved from the one before it since
    /// [`Self::untold`] last said so, as a [`Moved`] counts.
    moved: AtomicU8,
}

/// One weaving of the realm's ties: its networks, and when each of
/// their cells' latest tie was heard.
#[derive(Debug)]
pub struct Weave {
    /// When it was woven.
    at: i64,
    /// Until when it stands: [`FRESH`] after it was done, the clock
    /// read once its networks are woven, so a weaving that took a while
    /// still serves the readers who waited on it.
    until: i64,
    /// The names each cell went by when it was woven.
    who: Arc<Who>,
    /// The networks of ties, the largest first.
    pub networks: Vec<Woven>,
    /// When each cell's latest tie was heard, by the cell.
    heard: HashMap<String, i64>,
}

impl Weaving {
    /// The networks of ties the node's tie records weave at the time
    /// `clock` says, each cell going by the names `who` says: the last
    /// weaving, where it was woven less than [`FRESH`] before and every
    /// cell went by the same names, or else a weaving of the records
    /// `ties` makes of those names at that time, every cell started
    /// alone, so it reads nothing of the last. The
    /// time and the names are read once this weaving's turn comes, so a
    /// watcher told a cell came, went or arrived never takes a weaving
    /// from before it, and one that waited its turn takes the weaving
    /// made meanwhile. A weaving is taken only while every cell goes by
    /// the very names it did and the time is within it; a clock stepped
    /// back weaves anew at the time it says. Two asking at once take
    /// turns, so the second takes the first's.
    pub fn woven<W: Into<Arc<Who>>>(
        &self,
        clock: impl Fn() -> i64,
        who: impl FnOnce() -> W,
        ties: impl FnOnce(&Who, i64) -> BTreeMap<String, daemon::Record>,
    ) -> Arc<Weave> {
        let mut last = self.turn.lock().unwrap_or_else(PoisonError::into_inner);
        let now = clock();
        let who: Arc<Who> = who().into();
        if let Some(weave) = last
            .as_ref()
            .filter(|weave| weave.who == who && (weave.at..weave.until).contains(&now))
        {
            return weave.clone();
        }
        // Each record read once, for its weight and for when it was
        // heard: a record is its bytes, and reading it parses them.
        let ties = ties(&who, now);
        let ties: Vec<Value> = ties.values().map(daemon::Record::value).collect();
        let weighed: Vec<Tie> = ties.iter().filter_map(|tie| weighed(tie, now)).collect();
        let networks = woven::weave(&weighed);
        let heard = heard(&ties);
        // Read last, once all that takes a while is done.
        let until = clock().max(now).saturating_add(FRESH);
        let weave = Arc::new(Weave {
            at: now,
            until,
            who,
            networks,
            heard,
        });
        let was = last.as_ref().map_or(&[][..], |last| &last.networks[..]);
        let moved = Moved::of(was, &weave.networks);
        self.moved.fetch_max(moved as u8, Ordering::Relaxed);
        *last = Some(weave.clone());
        *self.stands.lock().unwrap_or_else(PoisonError::into_inner) = Some(weave.clone());
        weave
    }

    /// How far a weaving moved from the one before it since this was
    /// last asked, the furthest of them: a cell's network or a
    /// network's cells, bridges or name moved, so those watching what
    /// is made of a weaving have another to read. It says so once for
    /// each such weaving, to whoever asks first, so of many that
    /// waited on one weaving only one tells of it.
    pub fn untold(&self) -> Moved {
        match self.moved.swap(Moved::Nothing as u8, Ordering::Relaxed) {
            0 => Moved::Nothing,
            1 => Moved::Within,
            _ => Moved::Cells,
        }
    }

    /// The last weaving, while the time `clock` says is within it,
    /// whatever names its cells go by now: what a reader that made it
    /// ready takes in its turn, without waiting out a weaving begun
    /// since. A weaving now would differ from it only by who came, went
    /// or arrived since, at most [`FRESH`] ago: a network's and a cell's
    /// records are made of the sessions as they are, so a cell gone since
    /// shows in none, and a network of ties may name it still, as a
    /// weaving now would, its day's talk tying it yet; one come since joins its
    /// network at the next weaving, and one arrived since is named as it
    /// goes by there. None once it no longer stands.
    pub fn standing(&self, clock: impl Fn() -> i64) -> Option<Arc<Weave>> {
        let last = self.stands.lock().unwrap_or_else(PoisonError::into_inner);
        let now = clock();
        last.as_ref()
            .filter(|weave| (weave.at..weave.until).contains(&now))
            .cloned()
    }
}

/// A tie record between two cells as a tie to weave at `now`: what is
/// left of its strength, and each of the day's messages on it as a 24th
/// of one, so two cells that talked all day stay woven through an hour's
/// quiet. The day's messages add at most the tie's strength again, since
/// a cell's file is its session's to write and its counts its own word,
/// and a tie heard after `now` has faded none. None for a cell's own
/// record of its talk, or one it can't read.
fn weighed(record: &Value, now: i64) -> Option<Tie> {
    let (one, other) = record["key"]
        .as_str()?
        .strip_prefix(TIE)?
        .split_once(BETWEEN)?;
    let strength = record["strength"].as_f64().unwrap_or_default().max(0.0);
    let heard = record["heard"].as_i64().unwrap_or(now);
    let today: f64 = record["today"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .map(|count| f64::from(u32::try_from(count).unwrap_or(u32::MAX)))
        .sum();
    Some(Tie {
        ends: [one.to_owned(), other.to_owned()],
        weight: strength * faded(now.saturating_sub(heard).max(0)) + (today / 24.0).min(strength),
    })
}

/// Each of `weave`'s networks as its record, by key, heard when the
/// latest of its cells' ties was, so one whose cells said nothing since
/// is said again as it was. Each cell and bridge is named as `own` says
/// its session goes by, keyed by the cell in upper case, since a client
/// reads a session that arrived by its own address while its ties name
/// the cell it brought. Each says as its `title` what `titles` says of
/// the cell it is named for, its first, keyed the same way, and none
/// where that says none.
pub fn records(
    weave: &Weave,
    own: &HashMap<String, String>,
    titles: &HashMap<String, String>,
) -> BTreeMap<String, daemon::Record> {
    let named = |cells: &[String]| -> Vec<String> {
        cells
            .iter()
            .map(|cell| own.get(&cell.to_ascii_uppercase()).unwrap_or(cell).clone())
            .collect()
    };
    weave
        .networks
        .iter()
        .map(|network| {
            let latest = network
                .cells
                .iter()
                .filter_map(|cell| weave.heard.get(cell))
                .max()
                .copied()
                .unwrap_or_default();
            let mut fields = json!({
                "name": network.name,
                "cells": named(&network.cells),
                "bridges": named(&network.bridges),
            });
            let title = network
                .cells
                .first()
                .and_then(|head| titles.get(&head.to_ascii_uppercase()));
            if let Some(title) = title {
                fields["title"] = json!(title);
            }
            (
                daemon::key(KIND, &network.name),
                daemon::Record::from(daemon::record(KIND, &network.name, latest, fields)),
            )
        })
        .collect()
}

/// What the cell each of `weave`'s networks is named for is called, by
/// that cell in upper case: the title its own cell record says, so a
/// network and its first cell never read as two things. `sessions` are
/// named as they stand as cells, one that arrived by the cell it
/// brought, as its ties name it, and `read` makes of one the record
/// the networks read. Of two sessions going by one address the one
/// begun last that has not ended says it, and of two begun alike the
/// later given, as the cells are put in order and the last of a name
/// is the cell; a cell no session here stands as says none. Only the
/// networks' first cells are looked for, so this reads a record a
/// network, not a session.
pub fn titles<'a>(
    weave: &Weave,
    sessions: impl IntoIterator<Item = &'a Session>,
    read: impl Fn(&Session) -> Value,
) -> HashMap<String, String> {
    let heads: std::collections::HashSet<String> = weave
        .networks
        .iter()
        .filter_map(|network| network.cells.first())
        .map(|head| head.to_ascii_uppercase())
        .collect();
    // By the cell: when the session saying its title began, and the
    // title.
    let mut titles: HashMap<String, (Option<String>, String)> = HashMap::new();
    for session in sessions {
        let address = session.address.as_str();
        let Some(head) = heads.get(address).or_else(|| {
            address
                .bytes()
                .any(|byte| byte.is_ascii_lowercase())
                .then(|| heads.get(&address.to_ascii_uppercase()))
                .flatten()
        }) else {
            continue;
        };
        let began = begun(&session.id);
        if titles.get(head).is_some_and(|(last, _)| *last > began) {
            continue;
        }
        let record = read(session);
        if Standing::of_cell(&record).is_some() {
            titles.insert(head.clone(), (began, swarm::title(&record).to_owned()));
        }
    }
    titles
        .into_iter()
        .map(|(head, (_, title))| (head, title))
        .collect()
}

/// When each cell's latest tie in `ties`, the tie records as read,
/// was heard, by the cell. A tie with an end that is no cell's
/// ([`woven::fed_by`]) is passed over, as the weaving passes over it:
/// a network was heard when its cells last talked with a cell, never
/// when one of them was fed.
fn heard(ties: &[Value]) -> HashMap<String, i64> {
    let mut heard: HashMap<String, i64> = HashMap::new();
    for record in ties {
        let Some((one, other)) = record["key"]
            .as_str()
            .and_then(|key| key.strip_prefix(TIE))
            .and_then(|cells| cells.split_once(BETWEEN))
        else {
            continue;
        };
        if woven::fed_by(one) || woven::fed_by(other) {
            continue;
        }
        let at = record["heard"].as_i64().unwrap_or_default();
        for cell in [one, other] {
            let latest = heard.entry(cell.to_owned()).or_insert(at);
            *latest = (*latest).max(at);
        }
    }
    heard
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An hour, in milliseconds.
    const HOUR: i64 = 60 * 60 * 1000;

    /// A tie record between `one` and `other` as the node makes it, of
    /// `strength` when heard at `heard`, with `today` messages each way.
    fn tie(
        one: &str,
        other: &str,
        strength: f64,
        heard: i64,
        today: u64,
    ) -> (String, daemon::Record) {
        let id = format!("{one}{BETWEEN}{other}");
        let fields = json!({"strength": strength, "today": [today, today], "hour": [0, 0]});
        (
            daemon::key("tie", &id),
            daemon::Record::from(daemon::record("tie", &id, heard, fields)),
        )
    }

    /// Two threes of cells, each tied closely within, and a cell's own
    /// record of its talk, which ties it to nobody.
    fn two_threes(now: i64) -> BTreeMap<String, daemon::Record> {
        let mut ties: BTreeMap<String, daemon::Record> = [
            tie("A", "B", 6.0, now, 4),
            tie("B", "C", 6.0, now, 4),
            tie("A", "C", 5.0, now, 4),
            tie("D", "E", 6.0, now - HOUR, 4),
            tie("E", "F", 6.0, now - HOUR, 4),
            tie("D", "F", 5.0, now - HOUR, 4),
        ]
        .into_iter()
        .collect();
        let talk = json!({"hour": 3, "today": 9, "ties": 2});
        ties.insert(
            daemon::key("tie", "A"),
            daemon::Record::from(daemon::record("tie", "A", now, talk)),
        );
        ties
    }

    /// [`two_threes`] with G tied to the first three more strongly than
    /// any of them is tied, so G carries the most of their network.
    fn grown_by_g(now: i64) -> BTreeMap<String, daemon::Record> {
        let mut grown = two_threes(now);
        grown.extend([
            tie("G", "A", 12.0, now, 9),
            tie("G", "B", 12.0, now, 9),
            tie("G", "C", 12.0, now, 9),
        ]);
        grown
    }

    /// The records of `weave`'s networks, no cell arrived, each titled
    /// as `titles` says the cell it is named for is.
    fn titled(weave: &Weave, titles: &HashMap<String, String>) -> BTreeMap<String, daemon::Record> {
        records(weave, &HashMap::new(), titles)
    }

    /// What the cells `weave`'s networks are named for are called, by
    /// `sessions` each read as the networks read one that runs, and how
    /// many of them were read to say it.
    fn titles_of(weave: &Weave, sessions: &[Session]) -> (HashMap<String, String>, usize) {
        let read = std::cell::Cell::new(0);
        let titles = titles(weave, sessions, |session| {
            read.set(read.get() + 1);
            json!({"address": session.address, "title": session.title, "state": "busy"})
        });
        (titles, read.get())
    }

    /// The names of `weave`'s networks, in its order.
    fn names(weave: &Weave) -> Vec<&str> {
        weave
            .networks
            .iter()
            .map(|network| network.name.as_str())
            .collect()
    }

    #[test]
    fn a_tie_weighs_what_is_left_of_its_strength_and_the_days_messages() {
        let now = 10 * HOUR;
        let (_, record) = tie("A", "B", 8.0, now - super::super::tie::HALF_LIFE, 6);
        let tie = weighed(&record.value(), now).expect("a tie between two");
        assert_eq!(tie.ends, ["A", "B"]);
        assert!(
            (tie.weight - (4.0 + 12.0 / 24.0)).abs() < 1e-9,
            "half its strength left after a half-life, and a 24th of each of the day's 12: {}",
            tie.weight
        );
        let talk = two_threes(now)
            .remove(&daemon::key("tie", "A"))
            .expect("a cell's own talk");
        assert!(
            weighed(&talk.value(), now).is_none(),
            "a cell's own talk ties nobody"
        );
    }

    #[test]
    fn a_tie_weighs_at_most_twice_its_strength_whatever_its_file_says() {
        let now = 10 * HOUR;
        let (_, ahead) = tie("A", "B", 3.0, now + 9 * HOUR, 0);
        let (_, counted) = tie("A", "B", 3.0, now, 1_000_000);
        let weight = |record: &daemon::Record| weighed(&record.value(), now).expect("a tie").weight;
        assert!(
            (weight(&ahead) - 3.0).abs() < 1e-9,
            "a tie heard later than now has faded none, and grown none: {}",
            weight(&ahead)
        );
        assert!(
            (weight(&counted) - 6.0).abs() < 1e-9,
            "the day's messages add at most its strength again: {}",
            weight(&counted)
        );
    }

    // For the map (Joel, 2026-12-05): a network's name says who carries
    // most of its talk now. A node that ran all day and one started a
    // moment ago weave the same ties into the same networks under the
    // same names, so two readers of one realm draw one map.
    #[test]
    fn a_network_is_named_for_its_heaviest_cell_whatever_was_woven_before() {
        let now = 10 * HOUR;
        let weaving = Weaving::default();
        let first = weaving.woven(|| now, Who::new, |_, _| two_threes(now));
        assert_eq!(
            names(&first),
            ["b", "e"],
            "two networks, each named by its strongest"
        );
        let grown = grown_by_g(now);
        let later = now + FRESH;
        let again = weaving.woven(|| later, Who::new, |_, _| grown.clone());
        assert_eq!(
            names(&again),
            ["g", "e"],
            "the network G came to carry most of is named for G"
        );
        let afresh = Weaving::default().woven(|| later, Who::new, |_, _| grown);
        assert_eq!(
            again.networks, afresh.networks,
            "as a node started anew weaves them"
        );
    }

    // A node holds thousands of sessions and a few networks, so a
    // network's title costs a read of its first cell's session and of no
    // other, found whatever case its session says its address in.
    #[test]
    fn only_the_cell_a_network_is_named_for_is_read_for_its_title() {
        let now = 10 * HOUR;
        let weave = Weaving::default().woven(|| now, Who::new, |_, _| two_threes(now));
        let sessions: Vec<Session> = ["a", "b", "c", "d", "E", "f"]
            .iter()
            .map(|address| {
                let session = json!({"id": format!("s-{address}"), "address": address,
                    "machine": "skiff", "groups": [], "state": "busy",
                    "title": format!("{address}'s window"), "at": "2026-12-05T15:50:00Z"});
                serde_json::from_value(session).expect("a session")
            })
            .collect();
        let (titles, read) = titles_of(&weave, &sessions);
        assert_eq!(
            titles,
            HashMap::from([
                ("B".to_owned(), "b's window".to_owned()),
                ("E".to_owned(), "E's window".to_owned()),
            ]),
            "each network's first cell, by its name in upper case"
        );
        assert_eq!(read, 2, "and no other session is read");

        // Of two sessions at one address the cell is the one begun
        // last, as its id says, and one whose id says no beginning
        // comes before any that does, whichever is given last.
        let at_b = |id: &str, title: &str| -> Session {
            let session = json!({"id": id, "address": "b", "machine": "skiff",
                "groups": [], "state": "busy", "title": title,
                "at": "2026-12-05T15:50:00Z"});
            serde_json::from_value(session).expect("a session")
        };
        let begun = at_b(
            "0199aaaa-bbbb-7ccc-8ddd-eeeeeeeeeeee",
            "Begun, as its id says",
        );
        let later = at_b("0199aaaa-cccc-7ccc-8ddd-eeeeeeeeeeee", "Begun after it");
        let unsaid = at_b("s-b-2", "No beginning said");
        for (sessions, title) in [
            (vec![begun.clone(), unsaid.clone()], "Begun, as its id says"),
            (vec![later.clone(), begun.clone(), unsaid], "Begun after it"),
            (vec![begun, later], "Begun after it"),
        ] {
            let (titles, _) = titles_of(&weave, &sessions);
            assert_eq!(
                titles.get("B").map(String::as_str),
                Some(title),
                "the one its cell record is of"
            );
        }
    }

    // For the map (Joel, 2026-12-05): a network of ties reads as what
    // its busiest cell works on, so its record says that cell's title.
    #[test]
    fn a_network_of_ties_says_the_title_of_the_cell_it_is_named_for() {
        let now = 10 * HOUR;
        let weave = Weaving::default().woven(|| now, Who::new, |_, _| two_threes(now));
        let titles = HashMap::from([
            ("B".to_owned(), "Tides Read Live".to_owned()),
            ("A".to_owned(), "Oars Counted".to_owned()),
        ]);
        let records = titled(&weave, &titles);
        let first = records[&daemon::key(KIND, "b")].value();
        assert_eq!(
            first["title"],
            json!("Tides Read Live"),
            "its first cell's, not another of its cells': {first}"
        );
        let second = records[&daemon::key(KIND, "e")].value();
        assert!(
            second.get("title").is_none(),
            "and none where that cell says none: {second}"
        );
        let read: Vec<Woven> = records
            .values()
            .filter_map(|record| woven::read(&record.value()))
            .collect();
        assert_eq!(read, weave.networks, "each reads back as it was woven");
    }

    #[test]
    fn a_slow_weaving_stands_a_few_seconds_from_when_it_was_done() {
        let now = 10 * HOUR;
        let weaving = Weaving::default();
        // The weaving takes twice as long as one stands.
        let done = now + 2 * FRESH;
        let read = std::cell::Cell::new(0);
        let clock = || {
            read.set(read.get() + 1);
            if read.get() == 1 { now } else { done }
        };
        let slow = weaving.woven(clock, Who::new, |_, _| two_threes(now));
        let waited = weaving.woven(
            || done + FRESH - 1,
            Who::new,
            |_, _| unreachable!("the ties read again"),
        );
        assert!(
            Arc::ptr_eq(&slow, &waited),
            "those who waited on it take it, rather than each weaving again"
        );
    }

    #[test]
    fn a_weaving_stands_a_few_seconds_before_the_ties_are_read_again() {
        let now = 10 * HOUR;
        let weaving = Weaving::default();
        let first = weaving.woven(|| now, Who::new, |_, _| two_threes(now));
        let within = weaving.woven(
            || now + FRESH - 1,
            Who::new,
            |_, _| unreachable!("the ties read again"),
        );
        assert!(
            Arc::ptr_eq(&first, &within),
            "the same weaving, within, however often the sessions beat"
        );
        let arrived = || Who::from([("KITE".to_owned(), "B".to_owned())]);
        let moved = weaving.woven(
            || now + 1,
            arrived,
            |who, at| {
                assert_eq!(
                    (who, at),
                    (&arrived(), now + 1),
                    "the ties are made of the names and the time now"
                );
                BTreeMap::new()
            },
        );
        assert!(
            moved.networks.is_empty(),
            "a weaving asked for once a cell goes by another name is woven anew"
        );
        let earlier = weaving.woven(|| now - 1, arrived, |_, _| BTreeMap::new());
        assert!(
            !Arc::ptr_eq(&moved, &earlier),
            "a weaving asked for at an earlier time is woven anew"
        );
        let past = weaving.woven(|| now + FRESH, arrived, |_, _| BTreeMap::new());
        assert!(
            !Arc::ptr_eq(&earlier, &past) && past.networks.is_empty(),
            "and one past it is woven anew from the ties now"
        );
    }

    #[test]
    fn a_weaving_made_ready_stands_for_a_read_only_within_its_time() {
        let now = 10 * HOUR;
        let weaving = Weaving::default();
        assert!(
            weaving.standing(|| now).is_none(),
            "nothing stands before anything is woven"
        );
        let readied = weaving.woven(|| now, Who::new, |_, _| two_threes(now));
        let taken = weaving.standing(|| now + FRESH - 1).expect("it stands");
        assert!(
            Arc::ptr_eq(&readied, &taken),
            "a read takes the weaving made ready for it while it stands"
        );
        assert!(
            weaving.standing(|| now + FRESH).is_none(),
            "and none once it no longer stands"
        );
        assert!(
            weaving.standing(|| now - 1).is_none(),
            "nor before it was woven, a clock stepped back"
        );
    }

    #[test]
    fn a_clock_stepped_back_weaves_anew_at_the_time_it_says() {
        let now = 10 * HOUR;
        let weaving = Weaving::default();
        let first = weaving.woven(|| now, Who::new, |_, _| two_threes(now));
        let grown = grown_by_g(now);
        let stepped = weaving.woven(
            || now - HOUR,
            Who::new,
            |_, at| {
                assert_eq!(at, now - HOUR, "woven at the time the clock says");
                grown.clone()
            },
        );
        assert!(
            !Arc::ptr_eq(&first, &stepped),
            "a weaving from later stands for none earlier"
        );
        assert_eq!(names(&stepped), ["g", "e"], "of the ties as they are then");
        let returned = weaving.woven(
            || now,
            Who::new,
            |_, at| {
                assert_eq!(at, now, "woven anew once the clock is back");
                grown
            },
        );
        assert_eq!(names(&returned), ["g", "e"], "and once the clock is back");
    }

    #[test]
    fn the_records_made_of_the_weaving_are_a_networks_a_cells_and_a_network_of_ties() {
        for kind in [super::super::network::KIND, super::super::cell::KIND, KIND] {
            assert!(made_of_weaving(kind), "{kind} is made of it");
        }
        for kind in ["session", "formed", "tie", "murmur"] {
            assert!(!made_of_weaving(kind), "{kind} is not");
        }
    }

    // A weaving passes over a feeding's tie, and when a network was
    // heard was still read from every tie, so a network's stamp moved
    // the moment one of its cells was fed (our round on #1925, 000056
    // F3, F21).
    #[test]
    fn a_network_is_heard_no_later_for_a_feeding_of_one_of_its_cells() {
        let now = 10 * HOUR;
        let fed = |_: &Who, _: i64| {
            let mut ties = two_threes(now - HOUR);
            ties.extend([
                tie("D", "SLACK@SKIFF", 9.0, now, 1),
                tie("E", "MYCELIUM@SKIFF", 9.0, now, 1),
                tie("F", "receptor:slack", 9.0, now, 1),
            ]);
            ties
        };
        let weave = Weaving::default().woven(|| now, Who::new, fed);
        let records = records(&weave, &HashMap::new(), &HashMap::new());
        let second = records[&daemon::key(KIND, "e")].value();
        assert_eq!(
            second["heard"],
            json!(now - 2 * HOUR),
            "heard when its cells last talked with a cell: {second}"
        );
    }

    #[test]
    fn a_network_of_ties_reads_back_as_its_record_says_it() {
        let now = 10 * HOUR;
        let weave = Weaving::default().woven(|| now, Who::new, |_, _| two_threes(now));
        let records = records(&weave, &HashMap::new(), &HashMap::new());
        let first = records[&daemon::key(KIND, "b")].value();
        assert_eq!(
            first["heard"],
            json!(now),
            "heard when its cells' latest tie was: {first}"
        );
        let second = records[&daemon::key(KIND, "e")].value();
        assert_eq!(second["heard"], json!(now - HOUR), "{second}");
        let read: Vec<Woven> = records
            .values()
            .filter_map(|record| woven::read(&record.value()))
            .collect();
        assert_eq!(read, weave.networks, "each reads back as it was woven");
    }

    #[test]
    fn a_cell_that_arrived_is_named_in_its_record_as_its_session_goes_by() {
        let now = 10 * HOUR;
        let weave = Weaving::default().woven(|| now, Who::new, |_, _| two_threes(now));
        let own = HashMap::from([("B".to_owned(), "osprey".to_owned())]);
        let records = records(&weave, &own, &HashMap::new());
        let first = records[&daemon::key(KIND, "b")].value();
        assert_eq!(
            first["cells"],
            json!(["osprey", "A", "C"]),
            "the cell B arrived as, by its session's own address: {first}"
        );
    }
}

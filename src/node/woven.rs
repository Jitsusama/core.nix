//! The realm's networks of ties as the node weaves them: who works with
//! whom now, read from the ties its messages make (`tie`), each tie
//! weighed by what is left of its strength and by the day's messages on
//! it, and woven as `networks::woven` says. A `woven:<name>` record names
//! each network's cells, the most strongly tied first, and its bridges,
//! so a client draws the very networks the node's own `network` records
//! hold.
//!
//! The node keeps where each cell was woven last and starts the next
//! weaving there, so a network keeps its name while its cells come and
//! go. That is held only while the node runs: a node started anew names
//! its networks afresh. A weaving stands for a few seconds while every
//! cell goes by the names it did, so the network, cell and woven records
//! a burst of asks, or the watchers of one change, make are all made of
//! one, and the fold of the day's ties runs once for them. A session's
//! beat moves its presence but none of its names, so it weaves nothing
//! anew.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Value, json};

use super::tie::faded;
use crate::daemon;
pub use crate::networks::woven::KIND;
use crate::networks::woven::{self, Kept, Tie, Woven};

/// The fields of a network of ties' record that change as it lives.
pub const LIVE: [&str; 2] = ["cells", "bridges"];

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

/// Where each cell was woven last, which the next weaving starts from,
/// and the last weaving, while it stands, kept apart as well, so a
/// reader taking it never waits out a weaving begun since.
#[derive(Default)]
pub struct Weaving(Mutex<Last>, Mutex<Option<Arc<Weave>>>);

/// What a [`Weaving`] keeps between one weaving and the next.
#[derive(Default)]
struct Last {
    kept: Kept,
    weave: Option<Arc<Weave>>,
}

/// One weaving of the realm's ties: its networks, and when each of
/// their cells' latest tie was heard.
#[derive(Debug)]
pub struct Weave {
    /// When it was woven.
    at: i64,
    /// Until when it stands: [`FRESH`] after it was done, so a weaving
    /// that took a while still serves the readers who waited on it.
    until: i64,
    /// The names each cell went by when it was woven.
    who: Who,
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
    /// `ties` makes of those names at that time, started from where the
    /// last left each cell, which this one then leaves for the next. The
    /// time and the names are read once this weaving's turn comes, so a
    /// watcher told a cell came, went or arrived never takes a weaving
    /// from before it, and one that waited its turn takes the weaving
    /// made meanwhile. A weaving is taken only while every cell goes by
    /// the very names it did and the time is within it; a clock stepped
    /// back weaves anew at the time it says, from where the last left
    /// each cell, so the networks keep their names. Two asking at once
    /// take turns, so the second takes the first's.
    pub fn woven(
        &self,
        clock: impl Fn() -> i64,
        who: impl FnOnce() -> Who,
        ties: impl FnOnce(&Who, i64) -> BTreeMap<String, daemon::Record>,
    ) -> Arc<Weave> {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let now = clock();
        let who = who();
        if let Some(weave) = last
            .weave
            .as_ref()
            .filter(|weave| weave.who == who && (weave.at..weave.until).contains(&now))
        {
            return weave.clone();
        }
        let ties = ties(&who, now);
        let weighed: Vec<Tie> = ties
            .values()
            .filter_map(|record| weighed(&record.value(), now))
            .collect();
        let (networks, left) = woven::weave(&weighed, &last.kept);
        last.kept = left;
        let weave = Arc::new(Weave {
            at: now,
            until: clock().max(now).saturating_add(FRESH),
            who,
            networks,
            heard: heard(&ties),
        });
        last.weave = Some(weave.clone());
        *self.1.lock().unwrap_or_else(PoisonError::into_inner) = Some(weave.clone());
        weave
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
        let last = self.1.lock().unwrap_or_else(PoisonError::into_inner);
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
/// the cell it brought.
pub fn records(weave: &Weave, own: &HashMap<String, String>) -> BTreeMap<String, daemon::Record> {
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
            let fields = json!({
                "name": network.name,
                "cells": named(&network.cells),
                "bridges": named(&network.bridges),
            });
            (
                daemon::key(KIND, &network.name),
                daemon::Record::from(daemon::record(KIND, &network.name, latest, fields)),
            )
        })
        .collect()
}

/// When each cell's latest tie in `ties` was heard, by the cell.
fn heard(ties: &BTreeMap<String, daemon::Record>) -> HashMap<String, i64> {
    let mut heard: HashMap<String, i64> = HashMap::new();
    for record in ties.values() {
        let record = record.value();
        let Some((one, other)) = record["key"]
            .as_str()
            .and_then(|key| key.strip_prefix(TIE))
            .and_then(|cells| cells.split_once(BETWEEN))
        else {
            continue;
        };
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
    /// any of them is tied, so a network of them named afresh is named
    /// `g`, as the weaving this asserts shows.
    fn grown_by_g(now: i64) -> BTreeMap<String, daemon::Record> {
        let mut grown = two_threes(now);
        grown.extend([
            tie("G", "A", 12.0, now, 9),
            tie("G", "B", 12.0, now, 9),
            tie("G", "C", 12.0, now, 9),
        ]);
        let afresh = Weaving::default().woven(|| now, Who::new, |_, _| grown.clone());
        assert_eq!(names(&afresh), ["g", "e"], "named afresh after G");
        grown
    }

    /// The records of `weave`'s networks, no cell arrived, each titled
    /// as `titles` says the cell it is named for is.
    fn titled(weave: &Weave, titles: &HashMap<String, String>) -> BTreeMap<String, daemon::Record> {
        _ = titles;
        records(weave, &HashMap::new())
    }

    /// What the cells `weave`'s networks are named for are called, by
    /// `sessions` each read as the networks read one that runs, and how
    /// many of them were read to say it.
    fn titles_of(
        weave: &Weave,
        sessions: &[crate::record::Session],
    ) -> (HashMap<String, String>, usize) {
        _ = (weave, sessions);
        (HashMap::new(), 0)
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

    #[test]
    fn the_node_keeps_each_networks_name_from_one_weaving_to_the_next() {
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
        let again = weaving.woven(|| later, Who::new, |_, _| grown);
        let with_g = again
            .networks
            .iter()
            .find(|network| network.cells.iter().any(|cell| cell == "G"))
            .expect("G woven in");
        assert_eq!(with_g.name, "b", "the network G joined keeps its name");
    }

    // For the map (Joel, 2026-12-05): a lane reads as what its busiest
    // cell works on, so its record says that cell's title.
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
    fn a_clock_stepped_back_weaves_anew_and_every_network_keeps_its_name() {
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
        assert_eq!(
            names(&stepped),
            names(&first),
            "every network keeps its name"
        );
        let returned = weaving.woven(
            || now,
            Who::new,
            |_, at| {
                assert_eq!(at, now, "woven anew once the clock is back");
                grown
            },
        );
        assert_eq!(
            names(&returned),
            names(&first),
            "and keeps it once the clock is back"
        );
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

    #[test]
    fn a_network_of_ties_reads_back_as_its_record_says_it() {
        let now = 10 * HOUR;
        let weave = Weaving::default().woven(|| now, Who::new, |_, _| two_threes(now));
        let records = records(&weave, &HashMap::new());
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
        let records = records(&weave, &own);
        let first = records[&daemon::key(KIND, "b")].value();
        assert_eq!(
            first["cells"],
            json!(["osprey", "A", "C"]),
            "the cell B arrived as, by its session's own address: {first}"
        );
    }

    // A node holds thousands of sessions and a few networks, so a
    // network's title costs a read of its first cell's session and of no
    // other, found whatever case its session says its address in.
    #[test]
    fn only_the_cell_a_network_is_named_for_is_read_for_its_title() {
        let now = 10 * HOUR;
        let weave = Weaving::default().woven(|| now, Who::new, |_, _| two_threes(now));
        let sessions: Vec<crate::record::Session> = ["a", "b", "c", "d", "E", "f"]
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
        let at_b = |id: &str, title: &str| -> crate::record::Session {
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
}

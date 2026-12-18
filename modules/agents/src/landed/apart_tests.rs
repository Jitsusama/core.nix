//! Cases for Landed's records kept apart (`apart.rs`): the parts put
//! together are held against one making of every saying at once, as
//! Landed was made before they were kept apart.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use daemon_serve::watch::Held;
use serde_json::{Value, json};

use super::*;
use crate::clock;
use crate::landed::tests::landed;
use crate::landed::{Lander, TRY_FOR_MS};
use crate::session::Lives;

/// All Landed is made from, as a case moves it.
struct World {
    landings: Held,
    seen: Seen,
    sessions: Held,
    read: Reading,
    carried: Carried,
    words: Words,
    titles: Vec<(&'static str, &'static str)>,
    fed_back: Vec<Value>,
    talks: HashMap<String, Talk>,
    now: i64,
}

/// What the cases' machines are said as: one a provider named goes by
/// the name after its provider's, as a node calls its machine.
fn short(name: &str) -> String {
    name.strip_prefix("provider-").unwrap_or(name).to_owned()
}

/// What a making answers, its records read whole.
type Answer = (Vec<Arc<Value>>, HashSet<String>, Option<i64>);

impl World {
    fn at(now: i64) -> Self {
        Self {
            landings: Held::default(),
            seen: Seen::default(),
            sessions: Held::default(),
            read: Reading::default(),
            carried: Carried::default(),
            words: Words::from_vocabulary(crate::said::LAUNCHERS)
                .expect("the launcher's words read"),
            titles: vec![("QEST-1", "The Lighthouse Quest")],
            fed_back: Vec::new(),
            talks: HashMap::new(),
            now,
        }
    }

    /// What `read` makes of all this holds.
    fn read_by<R>(&self, read: impl FnOnce(&From<'_>) -> R) -> R {
        let live: Vec<(&str, Session)> = self
            .sessions
            .records()
            .map(|(key, one)| (key, Session(one)))
            .filter(|(_, one)| matches!(one.lives(), Lives::Running | Lives::Parked))
            .collect();
        let titles: HashMap<&str, &str> = self.titles.iter().copied().collect();
        read(&From {
            landings: &self.landings,
            seen: &self.seen,
            live: &live,
            read: &self.read,
            carried: &self.carried,
            words: &self.words,
            called: &short,
            titles: &titles,
            fed_back: &self.fed_back,
            talks: &self.talks,
            now: self.now,
        })
    }

    /// The records `apart` makes of it now.
    fn made(&self, apart: &mut Apart) -> Answer {
        self.read_by(|from| apart.made(from))
    }

    /// The records one making of every saying at once makes of it, as
    /// Landed was made before its records were kept apart, with the
    /// first time after now at which one reads otherwise.
    fn whole(&self) -> (Vec<Value>, HashSet<String>, Option<i64>) {
        self.read_by(|from| {
            let sessions: Vec<Session> = from.live.iter().map(|(_, one)| *one).collect();
            let kept = || {
                let node = from.landings.records().map(|(_, one)| one);
                node.chain(from.seen.records())
            };
            let (mut records, held) = landed(kept(), &sessions, from.read, from.now);
            let _ = held_for_switch(&mut records, from.carried);
            let worded = (from.words, from.called);
            drawn(&mut records, worded, from.titles, from.carried);
            if !from.fed_back.is_empty() {
                feedback::told(&mut records, from.fed_back, from.talks, from.words);
            }
            let carried = sessions.iter().flat_map(|one| carried_by(*one));
            let turn = kept()
                .chain(carried)
                .flat_map(|one| turns(one, from.now))
                .min();
            (records, held, turn)
        })
    }

    /// Fails unless `made` reads as one making of every saying does.
    fn holds(&self, made: &Answer, what: &str) {
        let (records, held, turn) = self.whole();
        let got: Vec<&Value> = made.0.iter().map(|one| &**one).collect();
        let want: Vec<&Value> = records.iter().collect();
        let first = got.iter().zip(&want).position(|(got, want)| got != want);
        assert!(
            got == want,
            "{what}: the parts read otherwise than all made at once, first at {first:?} of \
             {} against {}: {:?} against {:?}",
            got.len(),
            want.len(),
            first.map(|at| got[at]),
            first.map(|at| want[at]),
        );
        assert_eq!(made.1, held, "{what}: the keys held");
        assert_eq!(made.2, turn, "{what}: when one next reads otherwise");
    }
}

/// The landing record of `made` that names `reference`.
fn record<'a>(made: &'a Answer, reference: &str) -> &'a Arc<Value> {
    let named = |one: &&Arc<Value>| one["kind"] == "landed" && one["landed"]["ref"] == reference;
    made.0.iter().find(named).expect("a landing of that ref")
}

/// How many of `made`'s records are the very ones `before` held.
fn kept_of(before: &Answer, made: &Answer) -> usize {
    let held = |one: &&Arc<Value>| before.0.iter().any(|was| Arc::ptr_eq(was, one));
    made.0.iter().filter(held).count()
}

const START: i64 = 1_794_312_000_000;

fn saying(session: &str, reference: &str, at: i64) -> Value {
    json!({"session": session, "address": "GONE01", "ref": reference,
        "at": clock::text_of(at), "what": format!("Land {reference}"),
        "person": "Press Ctrl+V to try it.", "quest": "QEST-1", "repo": "o/r"})
}

fn kept(key: &str, session: &str, reference: &str, at: i64) -> Value {
    let mut one = saying(session, reference, at);
    one["key"] = json!(key);
    one
}

fn running(key: &str, id: &str, title: &str, landings: &Value) -> Value {
    json!({"key": key, "standing": "running", "presence": {"session": id,
        "addresses": [format!("A-{id}")], "questInfo": {"title": title},
        "landings": landings}})
}

/// Two sessions' landings, one of each kept by the node.
fn two_landers() -> World {
    let mut world = World::at(START);
    world.landings.took(&json!({"records": [
        kept("landing:1", "s-kelp", "o/r#1", START - 3_600_000),
        kept("landing:2", "s-wrack", "o/r#2", START - 7_200_000),
    ]}));
    world
}

// Each landing come made every landing again, about six thousand on
// Joel's laptop (2026-12-18).
#[test]
fn a_landing_come_makes_again_only_those_its_own_lander_landed() {
    let mut world = two_landers();
    let mut apart = Apart::default();
    let before = world.made(&mut apart);
    world.landings.took(&json!({"changed": [
        kept("landing:3", "s-wrack", "o/r#3", START - 60_000)]}));
    let after = world.made(&mut apart);
    world.holds(&after, "a landing come");
    assert!(
        Arc::ptr_eq(record(&before, "o/r#1"), record(&after, "o/r#1")),
        "another session's landing came, yet this one's was made again"
    );
    assert!(
        !Arc::ptr_eq(record(&before, "o/r#2"), record(&after, "o/r#2")),
        "a landing made with its lander's others is made again with them"
    );
    assert_eq!(
        kept_of(&before, &after),
        3,
        "one session's landing, its `try` record and its drawer stand, and nothing else"
    );
}

#[test]
fn nothing_moved_every_record_stands() {
    let world = two_landers();
    let mut apart = Apart::default();
    let before = world.made(&mut apart);
    let after = world.made(&mut apart);
    world.holds(&after, "nothing moved");
    assert_eq!(
        kept_of(&before, &after),
        6,
        "nothing moved, yet a landing, a `try` record or a drawer was made again"
    );
}

#[test]
fn a_landing_gone_or_said_anew_makes_its_landers_again() {
    let mut world = two_landers();
    let mut apart = Apart::default();
    world.made(&mut apart);
    let mut reworded = kept("landing:1", "s-kelp", "o/r#1", START - 3_600_000);
    reworded["what"] = json!("Reworded");
    world.landings.took(&json!({"changed": [reworded]}));
    let said = world.made(&mut apart);
    world.holds(&said, "a landing said anew");
    assert_eq!(
        record(&said, "o/r#1")["landed"]["what"],
        "Reworded",
        "said anew by the node, the landing was kept as first made"
    );
    world.landings.took(&json!({"gone": ["landing:2"]}));
    let gone = world.made(&mut apart);
    world.holds(&gone, "a landing gone");
    assert!(
        Arc::ptr_eq(record(&said, "o/r#1"), record(&gone, "o/r#1")),
        "another session's landing went, yet this one's was made again"
    );
}

#[test]
fn a_landing_seen_in_a_presence_and_kept_makes_its_landers_again() {
    let mut world = two_landers();
    let mut apart = Apart::default();
    let before = world.made(&mut apart);
    let seen = running(
        "session:w",
        "s-wrack",
        "Wrack",
        &json!([saying("s-wrack", "o/r#4", START - 60_000)]),
    );
    assert!(world.seen.take(Session(&seen), START), "a landing is kept");
    let after = world.made(&mut apart);
    world.holds(&after, "a landing seen and kept");
    assert!(
        Arc::ptr_eq(record(&before, "o/r#1"), record(&after, "o/r#1")),
        "a landing seen of another session was kept, yet this one's was made again"
    );
}

#[test]
fn a_live_session_named_anew_names_its_own_landings_anew() {
    let mut world = two_landers();
    let live =
        |title: &str| json!({"changed": [running("session:k", "s-kelp", title, &json!([]))]});
    world.sessions.took(&live("Kelp"));
    let mut apart = Apart::default();
    let before = world.made(&mut apart);
    world.sessions.took(&live("Mend the Reef"));
    let after = world.made(&mut apart);
    world.holds(&after, "a live session named anew");
    assert_eq!(
        record(&after, "o/r#1")["landed"]["session"]["title"],
        "Mend the Reef",
        "its session named anew, the landing names it as before"
    );
    assert!(
        Arc::ptr_eq(record(&before, "o/r#2"), record(&after, "o/r#2")),
        "another session was named anew, yet this one's landing was made again"
    );
    world
        .sessions
        .took(&json!({"changed": [{"key": "session:k", "standing": "closed"}]}));
    let ended = world.made(&mut apart);
    world.holds(&ended, "a live session ended");
}

// A landing reads otherwise by the clock alone as it leaves To Try's
// day, and every landing was made again as one did.
#[test]
fn a_landing_leaving_its_day_makes_again_only_its_landers() {
    let mut world = World::at(START);
    world.landings.took(&json!({"records": [
        kept("landing:1", "s-kelp", "o/r#1", START - TRY_FOR_MS + 90_000),
        kept("landing:2", "s-wrack", "o/r#2", START - 3_600_000),
    ]}));
    let mut apart = Apart::default();
    let before = world.made(&mut apart);
    world.now = START + 89_999;
    let within = world.made(&mut apart);
    world.holds(&within, "before it leaves its day");
    assert_eq!(
        kept_of(&before, &within),
        6,
        "no time came, yet one was made again"
    );
    world.now = START + 90_000;
    let left = world.made(&mut apart);
    world.holds(&left, "as it leaves its day");
    assert_eq!(
        (
            &record(&before, "o/r#1")["landed"]["tries"],
            &record(&left, "o/r#1")["landed"]["tries"]
        ),
        (&json!(true), &json!(false)),
        "its day over, the landing waits in To Try still"
    );
    assert!(
        Arc::ptr_eq(record(&before, "o/r#2"), record(&left, "o/r#2")),
        "another session's landing left its day, yet this one's was made again"
    );
    world.now = START;
    let back = world.made(&mut apart);
    world.holds(&back, "the clock set back");
}

#[test]
fn what_joel_read_or_a_session_withdrew_makes_again_only_that_landings_landers() {
    let mut world = two_landers();
    let mut apart = Apart::default();
    let before = world.made(&mut apart);
    let key = |made: &Answer, reference: &str| {
        let key = record(made, reference)["landed"]["key"].as_str();
        key.expect("a landing's own key").to_owned()
    };
    world.read.at.insert(key(&before, "o/r#1"), Some(START));
    let read = world.made(&mut apart);
    world.holds(&read, "a landing read");
    assert_eq!(
        record(&read, "o/r#1")["landed"]["read"],
        json!(START),
        "when he read it"
    );
    assert!(
        Arc::ptr_eq(record(&before, "o/r#2"), record(&read, "o/r#2")),
        "he read another session's landing, yet this one's was made again"
    );
    world.read.withdrawn.insert(key(&before, "o/r#2"), START);
    let withdrawn = world.made(&mut apart);
    world.holds(&withdrawn, "a landing withdrawn");
    assert!(
        Arc::ptr_eq(record(&read, "o/r#1"), record(&withdrawn, "o/r#1")),
        "another session withdrew its landing, yet this one's was made again"
    );
    world.read.at.clear();
    world.read.withdrawn.clear();
    let unread = world.made(&mut apart);
    world.holds(&unread, "what he read and what was withdrawn let go");
    world.read.quiet_from = Some(START - 86_400_000);
    let quiet = world.made(&mut apart);
    world.holds(&quiet, "since when a landing of no kind asks nothing");
    assert_eq!(
        kept_of(&unread, &quiet),
        0,
        "every landing reads since when, yet one was kept"
    );
}

// Of two that landed at one time the one first heard is served first,
// whoever landed each: the node's by their keys, then a presence's.
#[test]
fn landings_of_one_time_are_served_in_the_order_they_are_heard() {
    let mut world = World::at(START);
    let at = START - 3_600_000;
    world.landings.took(&json!({"records": [
        kept("landing:1", "s-wrack", "o/r#1", at),
        kept("landing:2", "s-kelp", "o/r#2", at),
        kept("landing:3", "s-wrack", "o/r#3", at),
    ]}));
    let said = json!([saying("s-auk", "o/r#4", at)]);
    let live = running("session:a", "s-auk", "Auk", &said);
    world.sessions.took(&json!({"records": [live]}));
    let made = world.made(&mut Apart::default());
    world.holds(&made, "four at one time");
    let refs: Vec<&str> = made.0[..4]
        .iter()
        .filter_map(|one| one["landed"]["ref"].as_str())
        .collect();
    assert_eq!(
        refs,
        ["o/r#1", "o/r#2", "o/r#3", "o/r#4"],
        "as they are heard"
    );
}

// One named as another's first word may land what reads as the
// other's: one key, which only the first heard is served by.
#[test]
fn landers_whose_names_open_alike_are_made_together() {
    let mut world = World::at(START);
    let at = START - 3_600_000;
    world.landings.took(&json!({"records": [
        kept("landing:1", "s-kelp", "two o/r#3", at),
        kept("landing:2", "s-kelp two", "o/r#3", at),
    ]}));
    let made = world.made(&mut Apart::default());
    world.holds(&made, "two of one key");
    let landings = made.0.iter().filter(|one| one["kind"] == "landed");
    assert_eq!(landings.count(), 1, "one key serves one landing");
}

// A saying is made with those of its lander's name as far as its first
// space, which is only right while every key and fold opens with that
// name whole and a space.
#[test]
fn a_saying_is_parted_by_who_landed_it_as_its_key_names_them() {
    let sayings = [
        json!({"session": "s-kelp", "address": "KELP01", "ref": "o/r#1", "at": "x"}),
        json!({"session": "s kelp", "address": "KELP01", "ref": "o/r#1"}),
        json!({"session": "", "address": "KELP 01", "ref": "o/r#1"}),
        json!({"address": "KELP01", "ref": "o/r#1"}),
        json!({"session": 7, "ref": "o/r#1"}),
        json!({"session": " led", "ref": "o/r#1"}),
        json!({"ref": "o/r#1"}),
    ];
    for one in &sayings {
        let lander = Lander::ended(one);
        let part = part_kept(one);
        assert_eq!(part, part_of(lander.by()), "the part of {one}");
        for named in [lander.key_of(one), lander.folds_as(one)] {
            assert_eq!(
                named.split(' ').next(),
                Some(part.as_ref()),
                "{named} opens with another name than the part its saying is made in"
            );
        }
    }
    let live = [
        json!({"presence": {"session": "s kelp", "addresses": ["KELP01"]}}),
        json!({"presence": {"addresses": ["KELP 01"]}}),
        json!({"presence": {}}),
    ];
    for one in &live {
        let lander = Lander::of(Session(one));
        assert_eq!(
            part_live(Session(one)),
            part_of(lander.by()),
            "the part of {one}"
        );
    }
}

/// Numbers that look thrown, the same each run from one seed.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 40).unwrap_or(0) % sides
    }

    fn pick<'a, T>(&mut self, of: &'a [T]) -> &'a T {
        &of[self.roll(of.len())]
    }
}

/// Who lands: names that share a first word, one with none, one that
/// opens with a space, and one the node says as a number.
const LANDERS: [&str; 6] = ["s-kelp", "s-kelp two", "s-wrack", "", " led", "7"];
/// What lands, one opening with a lander's second word, so two
/// landers' landings may share a key.
const REFS: [&str; 6] = [
    "core.nix#10001",
    "core.nix#10002",
    "o/r#3",
    "two o/r#3",
    "o r#4",
    "a note",
];
const LINES: [&str; 4] = [
    "Press Ctrl+V to try it.",
    "Nothing to try.",
    "",
    "Open Agents. Then look at Landed.",
];
/// When they land, from the start: days before, about a day before so
/// the clock takes them out of To Try as it runs, at one time so they
/// tie, and ahead of the clock.
const TIMES: [i64; 8] = [
    -3 * TRY_FOR_MS,
    -TRY_FOR_MS - 60_000,
    -TRY_FOR_MS + 90_000,
    -TRY_FOR_MS + 400_000,
    -3_600_000,
    -3_600_000,
    120_000,
    3_600_000,
];

/// A saying of a landing with what it says thrown.
fn thrown(dice: &mut Dice) -> Value {
    let mut one = json!({"ref": dice.pick(&REFS), "person": dice.pick(&LINES),
        "quest": dice.pick(&["QEST-1", "QEST-2", ""]), "repo": "o/r",
        "what": format!("Land {}", dice.roll(3))});
    match dice.roll(8) {
        0 => {}
        1 => one["at"] = json!(START + dice.pick(&TIMES)),
        _ => one["at"] = json!(clock::text_of(START + dice.pick(&TIMES))),
    }
    match dice.roll(8) {
        0 => one["posted"] = json!({"kind": "review", "change": "o/r#3"}),
        1 => one["approval"] = json!({"change": "https://example.org/o/r/3", "author": "ada"}),
        2 => {
            one["approval"] = json!({"change": "o/r#3",
                "withdrawn": {"at": START, "taken": dice.roll(2) == 0}});
        }
        _ => {}
    }
    if dice.roll(3) == 0 {
        one["noticeKind"] = json!(dice.pick(&["none", "interest", "important", "odd"]));
    }
    one
}

/// The same, as the node or the daemon's own file keeps one of a
/// session's.
fn thrown_kept(dice: &mut Dice) -> Value {
    let mut one = thrown(dice);
    match *dice.pick(&LANDERS) {
        "7" => one["session"] = json!(7),
        "" => one["address"] = json!(dice.pick(&["KELP01", "KELP01 x", ""])),
        lander => one["session"] = json!(lander),
    }
    one
}

/// A session's record with what it says thrown.
fn thrown_session(dice: &mut Dice) -> Value {
    let landings: Vec<Value> = (0..dice.roll(4)).map(|_| thrown(dice)).collect();
    let mut presence = json!({"addresses": [dice.pick(&["KELP01", "KELP01 x", "WRACK1"])],
        "landings": landings});
    match *dice.pick(&LANDERS) {
        "" | "7" => {}
        lander => presence["session"] = json!(lander),
    }
    if dice.roll(2) == 0 {
        presence["questInfo"] = json!({"title": dice.pick(&["Kelp", "Wrack"])});
    }
    json!({"key": format!("session:{}", dice.roll(5)), "presence": presence,
        "standing": dice.pick(&["running", "running", "parked", "closed"])})
}

/// Moves one thing a landing of some lander reads, and says what.
fn moved(world: &mut World, dice: &mut Dice, held: &HashSet<String>) -> &'static str {
    let mut keys: Vec<&String> = held.iter().collect();
    keys.sort();
    let key = |dice: &mut Dice| {
        keys.get(dice.roll(keys.len().max(1)))
            .map(|key| (*key).clone())
    };
    match dice.roll(13) {
        0..=2 => {
            let mut one = thrown_kept(dice);
            one["key"] = json!(format!("landing:{}", dice.roll(12)));
            world.landings.took(&json!({"changed": [one]}));
            "a landing the node keeps"
        }
        3 => {
            let gone = format!("landing:{}", dice.roll(12));
            world.landings.took(&json!({"gone": [gone]}));
            "a landing the node lets go"
        }
        4 | 5 => {
            let one = thrown_session(dice);
            world.sessions.took(&json!({"changed": [one]}));
            "a session said anew"
        }
        6 => {
            let gone = format!("session:{}", dice.roll(5));
            world.sessions.took(&json!({"gone": [gone]}));
            "a session gone"
        }
        7 => {
            let one = thrown_session(dice);
            world.seen.take(Session(&one), world.now);
            "a presence's landings seen"
        }
        8 => {
            if let Some(key) = key(dice) {
                let at = [Some(Some(world.now)), Some(None), None][dice.roll(3)];
                match at {
                    Some(at) => world.read.at.insert(key, at),
                    None => world.read.at.remove(&key),
                };
            }
            "what he read"
        }
        9 => {
            if let Some(key) = key(dice) {
                if dice.roll(3) == 0 {
                    world.read.withdrawn.remove(&key);
                } else {
                    world.read.withdrawn.insert(key, world.now);
                }
            }
            "what a session withdrew"
        }
        10 => {
            world.read.quiet_from = *dice.pick(&[None, Some(START - TRY_FOR_MS), Some(START)]);
            "since when a landing of no kind asks nothing"
        }
        _ => {
            world.now += dice.pick(&[1_000, 30_000, 60_000, 90_000, 3_600_000, TRY_FOR_MS]);
            "the clock"
        }
    }
}

/// Moves something every landing reads alike, and says what: the
/// caller's to start from nothing for (`Apart::made`).
fn moved_for_all(world: &mut World, dice: &mut Dice, held: &HashSet<String>) -> &'static str {
    match dice.roll(5) {
        0 => {
            world.carried = [
                Carried::default(),
                Carried::of(&[10_001]),
                Carried::of(&[10_002]),
            ][dice.roll(3)]
            .clone();
            "what the system carries"
        }
        1 => {
            world.titles = vec![("QEST-1", *dice.pick(&["The Lighthouse Quest", "Kelp"]))];
            "a quest's title"
        }
        2 => {
            let mut keys: Vec<&String> = held.iter().collect();
            keys.sort();
            if let Some(key) = keys.get(dice.roll(keys.len().max(1))) {
                world
                    .fed_back
                    .push(json!({"by": "talk", "at": 7, "words": "too dim",
                    "landing": format!("landed:agents:{key}"), "sent": "talk-1"}));
            }
            "his words on a landing"
        }
        3 => {
            let stage = (*dice.pick(&["delivered", "read", "replied"])).to_owned();
            let talk = Talk {
                id: "talk-1".to_owned(),
                stage,
                ..Talk::default()
            };
            world.talks.insert("talk-1".to_owned(), talk);
            "a talk his words were sent as"
        }
        _ => {
            world.now -= dice.pick(&[1_000, 120_000, TRY_FOR_MS]);
            "the clock set back"
        }
    }
}

// Whatever moves, in whatever order, the parts put together read as one
// making of every saying at once: the same records in the same order,
// the same keys held and the same time to make them again at.
#[test]
fn whatever_moves_the_parts_read_as_all_made_at_once() {
    let (mut kept, mut made_anew) = (0, 0);
    for seed in 1..=25_u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut world = World::at(START);
        let mut apart = Apart::default();
        let mut before = world.made(&mut apart);
        for step in 0..60 {
            let what = if dice.roll(25) == 0 {
                apart = Apart::default();
                moved_for_all(&mut world, &mut dice, &before.1)
            } else {
                moved(&mut world, &mut dice, &before.1)
            };
            let after = world.made(&mut apart);
            world.holds(&after, &format!("seed {seed}, step {step}, {what}"));
            let fresh = world.made(&mut Apart::default());
            world.holds(
                &fresh,
                &format!("seed {seed}, step {step}, {what}, from nothing"),
            );
            kept += kept_of(&before, &after);
            made_anew += after.0.len() - kept_of(&before, &after);
            before = after;
        }
    }
    assert!(
        kept > made_anew,
        "the moves thrown kept {kept} records and made {made_anew} again: too few stand for \
         this to say the parts kept read as all made at once"
    );
}

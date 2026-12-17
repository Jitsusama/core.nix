//! What each turn of the daemon's loop heard, what called for each
//! making of the rows and what each part of one took, said to the
//! journal for every minute the loop took a hundredth of its thread or
//! more. The hourly line (makings.rs) says what the makings cost and
//! never why: at rest they held 10.6% of the thread at 87 a minute,
//! 2,830 of the hour's 5,260 ahead of the floor, and nothing said which
//! source asked for them or which field of a session had moved
//! (journal, 2026-12-16). A minute under the hundredth is left unsaid,
//! so a daemon at the cost it is held to says nothing here, and one
//! over it says a line each minute until it is cut: the line is the
//! count the cuts are chosen by, and its silence is how they are known
//! to have held. The hour's makings are counted here too, each turn
//! that made the rows being one.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use daemon_serve::watch::Held;
use serde_json::{Map, Value};

use crate::makings::Makings;
use crate::served::Moved;

/// How long is counted before it's said.
pub const SAID_EVERY: Duration = Duration::from_secs(60);

/// The share of its thread a minute's turns took at the least to be
/// said, in hundredths: the cost the daemon is held to at rest.
const SAID_FROM_HUNDREDTHS: u32 = 1;

/// How many of the sessions' fields that moved are said, the most
/// often moved first.
const FIELDS_SAID: usize = 12;

/// How many names of fields, and of files, are counted apart in a
/// minute: each past them is counted among [`OTHERS`], so a presence
/// that names a field anew at each write can't grow what is held.
const NAMES_HELD: usize = 64;

/// What a name past [`NAMES_HELD`] is counted under.
const OTHERS: &str = "others";

/// The most of a field's or a file's name that is said.
const NAME_MOST: usize = 24;

/// What a making ahead of the floor is said to be lifted by where
/// nothing heard in its turn lifted it: Joel's last ask, which lifts
/// the floor for a while after it (floor.rs's `HIS_FOR`).
const HIS_LAST: &str = "his last ask";

/// How deep a session's record is read for what moved in it: its
/// presence's fields, and the fields of each of those.
const DEPTH: usize = 3;

/// What one weighing found (sources.rs's `heard_all`), kept by the
/// inputs until the next, for the loop to count.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Weighing {
    /// Each thing heard, by its source's name, and whether it moved
    /// anything the rows read.
    pub heard: Vec<(&'static str, bool)>,
    /// What moved the rows with nothing heard of it: spend-watch's
    /// heartbeat gone silent, the places kept once the windows were
    /// still, or a time come due.
    pub came: Vec<&'static str>,
    /// The fields by which each session said read otherwise than it was
    /// held ([`differing`]).
    pub fields: Vec<String>,
    /// The files that landed, by name.
    pub files: Vec<String>,
    /// What each watch asked of the places named (watching.rs).
    pub stepped: Vec<String>,
    /// The source whose word lifted the most of the floor between
    /// makings (floor.rs), where any did.
    pub lifted: Option<&'static str>,
    /// Whether the sessions moved the rows by more than their fields:
    /// a landing seen, a shut session placed or their list read.
    pub beside: bool,
}

/// A part of a turn, timed apart: the wall's time from the part before
/// it to its own end, so each holds whatever the loop does between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Taking what was heard into the inputs: the wait to hold them for
    /// writing, which a search beside the loop can lengthen, and the
    /// handing of Joel's kept answers to the node after it.
    Weighing,
    /// Making every record from the inputs.
    Making,
    /// Holding the records made against those served.
    Taking,
    /// Telling the watches what moved.
    Telling,
    /// Keeping whom a line of Joel's reaches.
    Routes,
    /// Making the mycelium's places after a making of the rows.
    Places,
    /// Making them in a turn that made no rows.
    PlacesAlone,
}

/// Each part, in the order a turn runs them, with the word the line
/// says it by.
const PARTS: [(Part, &str); 7] = [
    (Part::Weighing, "weighing"),
    (Part::Making, "making"),
    (Part::Taking, "taking"),
    (Part::Telling, "telling"),
    (Part::Routes, "routes"),
    (Part::Places, "places"),
    (Part::PlacesAlone, "places alone"),
];

/// A name a session or a path gave, as the line says it: its first
/// [`NAME_MOST`] characters, each that is no ASCII letter, digit, dot,
/// dash or underscore said as `?`, and `~` after one that was cut. A
/// presence's fields are named by whoever writes it, so one holding a
/// line break would otherwise begin a line of the journal in its own
/// words under the daemon's name, and a long one fill it each minute
/// (address.rs spells a session's name for the same reason).
#[must_use]
pub fn spelt(name: &str) -> String {
    let plain = |one: char| one.is_ascii_alphanumeric() || matches!(one, '.' | '-' | '_');
    let kept = name.chars().take(NAME_MOST);
    let mut spelt: String = kept.map(|one| if plain(one) { one } else { '?' }).collect();
    if name.chars().nth(NAME_MOST).is_some() {
        spelt.push('~');
    }
    spelt
}

/// The fields by which the sessions `answer` says read otherwise than
/// `held` holds them, weighed before the answer is taken and read as
/// daemon-serve's `Held::took` takes it: each by its name
/// ([`spelt`]), one of its presence's as `presence.<field>`, and one
/// of that field's own a level further. A session not held yet is
/// `new` and one gone is `gone`.
///
/// A change is a mend: only the fields it says are read, and when each
/// session was heard and said is left out, as what says a session again
/// and no more (`says_again`). A whole listing stands for every session
/// held, as the node says when its watch opens again: a session it
/// leaves out is gone, a field one of its records leaves out moved, and
/// when each was heard and said counts, since `took` holds each record
/// against the one held whole. An answer holding both is read as if
/// each stood alone, against what was held before either.
///
/// So a field named is one that called for a making. The sessions move
/// the rows by more than their fields, which names nothing here: a
/// landing seen, a shut session placed, and the list first read
/// (sources.rs's `hear_sessions`).
#[must_use]
pub fn differing(held: &Held, answer: &Value) -> Vec<String> {
    let said = |listed: &str| answer[listed].as_array().into_iter().flatten();
    let mut fields = Vec::new();
    let mut read = |(key, now), whole| match held.get(key).and_then(Value::as_object) {
        Some(was) => reads_otherwise(was, now, whole, &mut fields),
        None => fields.push("new".to_owned()),
    };
    said("records")
        .filter_map(keyed)
        .for_each(|one| read(one, true));
    said("changed")
        .filter_map(keyed)
        .for_each(|one| read(one, false));
    let mut gone = 0;
    if answer["records"].is_array() {
        let listed: BTreeSet<&str> = said("records").filter_map(keyed).map(|one| one.0).collect();
        gone += held
            .records()
            .filter(|(key, _)| !listed.contains(key))
            .count();
    }
    let named = said("gone").filter_map(Value::as_str);
    gone += named.filter(|key| held.get(key).is_some()).count();
    fields.extend(std::iter::repeat_n("gone".to_owned(), gone));
    fields
}

/// A session an answer says, with its key: daemon-serve's `took` reads
/// past any without one.
fn keyed(one: &Value) -> Option<(&str, &Map<String, Value>)> {
    one["key"].as_str().zip(one.as_object())
}

/// Names among `out` each field by which a session `now` said reads
/// otherwise than it `was` held: of every field either holds where it
/// is said `whole`, and else of those it says, but for when it was
/// heard and said.
fn reads_otherwise(
    was: &Map<String, Value>,
    now: &Map<String, Value>,
    whole: bool,
    out: &mut Vec<String>,
) {
    let said_at = now.get("presence").and_then(|presence| presence.get("at"));
    let held = was.keys().filter(|_| whole);
    let names: BTreeSet<&String> = held.chain(now.keys()).collect();
    for name in names {
        let (held, said) = (was.get(name), now.get(name));
        let again = match name.as_str() {
            "heard" => true,
            "at" => said_at == said,
            _ => false,
        };
        // A null takes a field away, and moves nothing where there was
        // none.
        let none_to_take = held.is_none() && said.is_some_and(Value::is_null);
        if held != said && (whole || !(again || none_to_take)) {
            differs(&spelt(name), (held, said), out, (1, whole));
            // Whether it is in reach decides which sessions are offered
            // to reopen, and so what Recent holds: more than how one
            // does (served.rs's `doing`), so it is named apart.
            let away = |one: Option<&Value>| one.and_then(Value::as_str) == Some("unreachable");
            if name == "state" && (away(held) || away(said)) {
                out.push("reach".to_owned());
            }
        }
    }
}

/// Names `path` among `out`, at which `was` reads otherwise than `now`,
/// or the fields under it that do where both hold fields and `depth` is
/// short of [`DEPTH`]. When a presence was said is no field of a mend,
/// so one said again as it read names nothing; one that gained or lost
/// when it was said did move (daemon-serve's `same_but_when`), as did
/// any in a listing said `whole`. A field's name is made only once it
/// is known to differ: the inputs are held for writing meanwhile, and
/// a search waits on that.
fn differs(
    path: &str,
    (was, now): (Option<&Value>, Option<&Value>),
    out: &mut Vec<String>,
    (depth, whole): (usize, bool),
) {
    let both = was
        .and_then(Value::as_object)
        .zip(now.and_then(Value::as_object));
    let Some((held, said)) = both.filter(|_| depth < DEPTH) else {
        out.push(path.to_owned());
        return;
    };
    let names: BTreeSet<&String> = held.keys().chain(said.keys()).collect();
    for name in names {
        let (was, now) = (held.get(name), said.get(name));
        let said_when = path == "presence" && name == "at" && was.is_some() && now.is_some();
        if was != now && (whole || !said_when) {
            let under = format!("{path}.{}", spelt(name));
            differs(&under, (was, now), out, (depth + 1, whole));
        }
    }
}

/// How many of something, by its name.
type Counts<Name> = BTreeMap<Name, u32>;

/// Each count with its name, for the line to put in order.
fn named(counts: &Counts<String>) -> Vec<(&str, u32)> {
    let each = counts.iter();
    each.map(|(name, count)| (name.as_str(), *count)).collect()
}

/// The turns since they were last said.
pub struct Turns {
    /// The hour's makings, said by their own line (makings.rs).
    hour: Makings,
    since: Instant,
    /// When the turn being counted began, and the part being timed.
    began: Instant,
    mark: Instant,
    /// What the part last timed took.
    lapped: Duration,
    /// Whether the turn's making moved a record served, and whether it
    /// ran ahead of the floor and was whole, for the hour's count once
    /// it ends.
    making: (bool, (bool, bool)),
    count: u32,
    /// Those in which nothing was heard: a wait that ended.
    waits: u32,
    /// Each source heard: how often, and how often it moved something
    /// the rows read.
    heard: BTreeMap<&'static str, (u32, u32)>,
    fields: Counts<String>,
    files: Counts<String>,
    stepped: Counts<String>,
    /// What moved since the last making, which the next is called for
    /// by; kept across the minute, as a making the floor holds is.
    owing: BTreeSet<&'static str>,
    /// The makings each source called for, and those of them that ran
    /// ahead of the floor.
    called: BTreeMap<&'static str, (u32, u32)>,
    /// What lifted the floor in the turn being counted, and for how
    /// many of the makings ahead of it each source did.
    lifted: Option<&'static str>,
    lifts: Counts<&'static str>,
    makings: u32,
    /// Those that made every record (floor.rs), and what making them
    /// took: the rest made only what a watch is told of at once.
    whole: (u32, Duration),
    /// Those after which no record served read otherwise.
    idle: u32,
    ahead: u32,
    /// The records that read otherwise after a making, by their kind.
    records: Counts<String>,
    /// How often the places were made after a making, how often that
    /// told a watch anything, and how often they were made alone.
    places: (u32, u32, u32),
    took: [Duration; PARTS.len()],
}

impl Turns {
    /// None yet, counted from `now`.
    #[must_use]
    pub fn from(now: Instant) -> Self {
        Self {
            hour: Makings::from(now),
            since: now,
            began: now,
            mark: now,
            lapped: Duration::ZERO,
            making: (false, (false, false)),
            count: 0,
            waits: 0,
            heard: BTreeMap::new(),
            fields: Counts::new(),
            files: Counts::new(),
            stepped: Counts::new(),
            owing: BTreeSet::new(),
            called: BTreeMap::new(),
            lifted: None,
            lifts: Counts::new(),
            makings: 0,
            whole: (0, Duration::ZERO),
            idle: 0,
            ahead: 0,
            records: Counts::new(),
            places: (0, 0, 0),
            took: [Duration::ZERO; PARTS.len()],
        }
    }

    /// The lines the journal is due at `now`: the hour's of its makings
    /// (makings.rs) and the minute's of its turns ([`Self::said`]).
    pub fn lines(&mut self, now: Instant) -> Vec<String> {
        let due = [self.hour.said(now), self.said(now)];
        due.into_iter().flatten().collect()
    }

    /// Counts a turn begun at `now`, first telling the journal the
    /// lines due then. It hands back when the turn's first part is
    /// timed from: `now`, or once lines were said the time after them,
    /// so that saying them is no part of any turn.
    pub fn turned(&mut self, now: Instant) -> Instant {
        let lines = self.lines(now);
        for line in &lines {
            eprintln!("{line}");
        }
        let now = if lines.is_empty() {
            now
        } else {
            Instant::now()
        };
        self.count += 1;
        (self.began, self.mark) = (now, now);
        now
    }

    /// Counts what the turn's weighing found, ended at `now`.
    pub fn weighed(&mut self, found: &Weighing, now: Instant) {
        self.lap(Part::Weighing, now);
        self.lifted = found.lifted;
        self.waits += u32::from(found.heard.is_empty());
        for (source, moved) in &found.heard {
            let (heard, moving) = self.heard.entry(source).or_default();
            *heard += 1;
            *moving += u32::from(*moved);
        }
        let moved = found.heard.iter().filter(|(_, moved)| *moved);
        self.owing.extend(moved.map(|(source, _)| *source));
        self.owing.extend(found.came.iter().copied());
        let named = |counts: &mut Counts<String>, names: &[String]| {
            for name in names {
                let held = counts.len() < NAMES_HELD || counts.contains_key(name);
                let name = if held { name.as_str() } else { OTHERS };
                *counts.entry(name.to_owned()).or_default() += 1;
            }
        };
        named(&mut self.fields, &found.fields);
        named(&mut self.files, &found.files);
        named(&mut self.stepped, &found.stepped);
    }

    /// Counts the time since the last part ended as `part`'s, ended at
    /// `now`.
    pub fn lap(&mut self, part: Part, now: Instant) {
        let at = PARTS.iter().position(|(one, _)| *one == part).unwrap_or(0);
        self.lapped = now.saturating_duration_since(self.mark);
        self.took[at] += self.lapped;
        self.mark = now;
    }

    /// Does `work`, counting the time it took as `part`'s.
    pub fn timed<Made>(&mut self, part: Part, work: impl FnOnce() -> Made) -> Made {
        let made = work();
        self.lap(part, Instant::now());
        made
    }

    /// Counts a making whose records were held against those served by
    /// `now`, which `moved` so much of them, whether it ran `ahead` of
    /// the floor and whether it was `whole`, for each source that moved
    /// since the last. One ahead is counted for what lifted the floor
    /// in its turn, or for Joel's last ask where nothing heard in it
    /// did; a whole one for what its making, the part timed last, took.
    pub fn made(&mut self, moved: &Moved, (ahead, whole): (bool, bool), now: Instant) {
        if whole {
            self.whole = (self.whole.0 + 1, self.whole.1 + self.lapped);
        }
        self.lap(Part::Taking, now);
        self.making = (!moved.is_empty(), (ahead, whole));
        self.makings += 1;
        self.idle += u32::from(moved.is_empty());
        self.ahead += u32::from(ahead);
        if ahead {
            *self
                .lifts
                .entry(self.lifted.unwrap_or(HIS_LAST))
                .or_default() += 1;
        }
        for source in std::mem::take(&mut self.owing) {
            let (called, ran_ahead) = self.called.entry(source).or_default();
            *called += 1;
            *ran_ahead += u32::from(ahead);
        }
        for record in &moved.changed {
            let kind = record["kind"].as_str().unwrap_or("unkinded");
            *self.records.entry(kind.to_owned()).or_default() += 1;
        }
        if !moved.gone.is_empty() {
            let gone = u32::try_from(moved.gone.len()).unwrap_or(u32::MAX);
            *self.records.entry("gone".to_owned()).or_default() += gone;
        }
    }

    /// Counts the places made after a making of the rows, ended at
    /// `now`, and whether that `told` a watch anything. The turn's last
    /// part, so the hour is told what the making took in all.
    pub fn places(&mut self, told: bool, now: Instant) {
        self.lap(Part::Places, now);
        let (moved, how) = self.making;
        let took = now.saturating_duration_since(self.began);
        self.hour.made(took, moved, how);
        self.places.0 += 1;
        self.places.1 += u32::from(told);
    }

    /// Counts the turn's look at the places where no rows were made,
    /// ended at `now`, and whether they were `made`.
    pub fn places_alone(&mut self, made: bool, now: Instant) {
        self.lap(Part::PlacesAlone, now);
        self.places.2 += u32::from(made);
    }

    /// What the journal hears at `now`, once [`SAID_EVERY`] has passed
    /// since the last was weighed and the turns took a hundredth of the
    /// thread or more, counting afresh from then either way: how many
    /// turns and what share of the thread they took; the makings, those
    /// that were whole and what making them took, those
    /// that moved no record, those ahead of the floor, which source
    /// called for how many and what lifted the floor for those ahead of
    /// it; what was heard of each source and how often
    /// it moved; which fields of the sessions moved, which files landed
    /// and what watches asked of the places; the records that moved by
    /// kind; and what each part took.
    pub fn said(&mut self, now: Instant) -> Option<String> {
        let over = now.saturating_duration_since(self.since);
        if over < SAID_EVERY {
            return None;
        }
        let mut fresh = Self::from(now);
        fresh.owing = std::mem::take(&mut self.owing);
        std::mem::swap(&mut fresh.hour, &mut self.hour);
        let was = std::mem::replace(self, fresh);
        let took: Duration = was.took.iter().sum();
        (took * 100 >= over * SAID_FROM_HUNDREDTHS).then(|| was.line(over, took))
    }

    /// The minute's line, the turns having taken `took` of `over`.
    fn line(&self, over: Duration, took: Duration) -> String {
        let mut line = format!(
            "agents: {} turns in {} s took {:.1}% of its thread; {} makings, {} whole in \
             {} ms, {} moved no record, {} ahead of the floor",
            self.count,
            over.as_secs(),
            100.0 * took.as_secs_f64() / over.as_secs_f64(),
            self.makings,
            self.whole.0,
            self.whole.1.as_millis(),
            self.idle,
            self.ahead,
        );
        let pairs = |counts: &BTreeMap<&'static str, (u32, u32)>, word: &str| {
            let mut most: Vec<_> = counts.iter().collect();
            most.sort_by(|one, other| other.1.0.cmp(&one.1.0).then_with(|| one.0.cmp(other.0)));
            let each = most
                .iter()
                .map(|(name, (count, of_them))| format!("{name} {count} ({of_them} {word})"));
            each.collect::<Vec<_>>().join(", ")
        };
        let singles = |counts: Vec<(&str, u32)>, at_most: usize| {
            let mut most = counts;
            most.sort_by(|one, other| other.1.cmp(&one.1).then_with(|| one.0.cmp(other.0)));
            let each = most.iter().take(at_most);
            let each = each.map(|(name, count)| format!("{name} {count}"));
            each.collect::<Vec<_>>().join(", ")
        };
        let mut part = |named: &str, said: String| {
            if !said.is_empty() {
                let _ = write!(line, "; {named} {said}");
            }
        };
        part("called for by", pairs(&self.called, "ahead"));
        let lifts = self.lifts.iter().map(|(name, count)| (*name, *count));
        part("ahead by", singles(lifts.collect(), usize::MAX));
        part("heard", pairs(&self.heard, "moved"));
        let waits = if self.waits > 0 {
            format!("{}", self.waits)
        } else {
            String::new()
        };
        part("waits ended", waits);
        part(
            "sessions moved by",
            singles(named(&self.fields), FIELDS_SAID),
        );
        part("files", singles(named(&self.files), FIELDS_SAID));
        part(
            "watches asked of",
            singles(named(&self.stepped), FIELDS_SAID),
        );
        part("records moved", singles(named(&self.records), usize::MAX));
        let parts = PARTS.iter().zip(&self.took);
        let parts = parts.map(|((_, word), took)| format!("{word} {}", took.as_millis()));
        part("ms", parts.collect::<Vec<_>>().join(", "));
        let (after, told, alone) = self.places;
        part(
            "places made",
            format!("{after} after a making ({told} told), {alone} alone"),
        );
        line
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    // The hourly line said 5,260 makings took 10.6% of the thread and
    // never what asked for them (journal, 2026-12-16).
    #[test]
    fn a_minute_says_what_called_for_each_making_and_what_each_part_took() {
        let start = Instant::now();
        let mut turns = Turns::from(start);
        let sessions = Weighing {
            heard: vec![("sessions", true), ("sessions", false), ("measured", false)],
            fields: ["presence.step", "at", "presence.step"]
                .map(str::to_owned)
                .to_vec(),
            ..Weighing::default()
        };
        // A turn the floor held: the sessions moved and no rows were
        // made, though a place's own were.
        turns.turned(start);
        turns.weighed(&sessions, start + ms(10));
        turns.places_alone(true, start + ms(10));
        // The next made them for the sessions and a window, ahead of it.
        let window = Weighing {
            heard: vec![("windows", true)],
            files: vec!["budgets.json".to_owned()],
            stepped: vec!["summary mycelium".to_owned()],
            lifted: Some("windows"),
            ..Weighing::default()
        };
        turns.turned(start + ms(300));
        turns.weighed(&window, start + ms(320));
        turns.lap(Part::Making, start + ms(720));
        let moved = Moved {
            changed: vec![json!({"kind": "row"}), json!({"kind": "drawer"}), json!({})],
            gone: vec!["row:agents:a".to_owned()],
        };
        turns.made(&moved, (true, true), start + ms(820));
        turns.lap(Part::Telling, start + ms(830));
        turns.lap(Part::Routes, start + ms(850));
        turns.places(true, start + ms(1050));
        // A wait that ended with a time come due made what is told at
        // once again, and moved nothing.
        turns.turned(start + ms(2000));
        let due = Weighing {
            came: vec!["due"],
            ..Weighing::default()
        };
        turns.weighed(&due, start + ms(2000));
        turns.lap(Part::Making, start + ms(2080));
        turns.made(&Moved::default(), (false, false), start + ms(2080));
        turns.places(false, start + ms(2080));
        let early = turns.said(start + SAID_EVERY / 2);
        let minute = turns.said(start + SAID_EVERY);
        assert_eq!(
            (early, minute),
            (
                None,
                Some(
                    "agents: 3 turns in 60 s took 1.4% of its thread; 2 makings, 1 whole in \
                     400 ms, 1 moved no record, 1 ahead of the floor; called for by due 1 \
                     (0 ahead), sessions 1 (1 ahead), windows 1 (1 ahead); ahead by windows \
                     1; heard sessions 2 (1 moved), measured 1 (0 moved), windows 1 \
                     (1 moved); waits ended 1; sessions moved by presence.step 2, at 1; \
                     files budgets.json 1; watches asked of summary mycelium 1; records \
                     moved drawer 1, gone 1, row 1, unkinded 1; ms weighing 30, making 480, \
                     taking 100, telling 10, routes 20, places 200, places alone 0; places \
                     made 2 after a making (1 told), 1 alone"
                        .to_owned()
                )
            ),
            "nothing before the minute, and at it every count, the most first"
        );
    }

    // The hour's makings are counted through the turns, which count
    // afresh each minute: counted with them, the hourly line would say
    // its last minute alone, or nothing.
    #[test]
    fn the_hours_makings_outlast_each_minute_and_are_said_at_the_hour() {
        let start = Instant::now();
        let mut turns = Turns::from(start);
        let mut before = Vec::new();
        for minute in 0..60 {
            let now = start + SAID_EVERY * minute;
            before.extend(turns.lines(now));
            turns.turned(now);
            turns.weighed(&Weighing::default(), now);
            turns.lap(Part::Making, now + ms(90));
            let how = (minute == 0, minute % 10 == 0);
            turns.made(&Moved::default(), how, now + ms(90));
            turns.places(false, now + ms(100));
        }
        let hour = turns.lines(start + SAID_EVERY * 60);
        assert_eq!(
            (before, hour),
            (
                Vec::new(),
                vec![
                    "agents: 60 makings of the rows in 60 min took 0.2% of its thread, the \
                     longest 100 ms; 60 moved no record, 1 ran ahead of the floor, 6 made \
                     every record"
                        .to_owned()
                ]
            ),
            "each minute under a hundredth unsaid, and the hour's line counts the making \
             of each, from its turn's start to its places' end, and those that were whole"
        );
    }

    // A presence names its own fields, so one naming another at each
    // write could fill the minute's line and what is held for it.
    #[test]
    fn the_names_counted_apart_and_those_said_are_held_to_a_few() {
        let start = Instant::now();
        let mut turns = Turns::from(start);
        let mut fields: Vec<String> = (0..NAMES_HELD + 6).map(|n| format!("f{n:02}")).collect();
        fields.extend(["f63", "f63", "f69"].map(str::to_owned));
        let found = Weighing {
            fields,
            ..Weighing::default()
        };
        turns.turned(start);
        turns.weighed(&found, start + ms(700));
        // Ahead of the floor with nothing heard that lifted it.
        turns.made(&Moved::default(), (true, true), start + ms(700));
        let line = turns.said(start + SAID_EVERY).unwrap_or_default();
        let ahead = "; ahead by his last ask 1; ";
        let moved_by = "; sessions moved by others 7, f63 3, f00 1, f01 1, f02 1, f03 1, f04 1, \
                        f05 1, f06 1, f07 1, f08 1, f09 1; ms weighing 700, ";
        assert_eq!(
            (line.contains(ahead), line.contains(moved_by)),
            (true, true),
            "the names past sixty-four counted as others, the twelve most moved said, \
             and a making ahead with no lift heard laid to his last ask: {line}"
        );
    }

    // At the cost the daemon is held to it says nothing each minute, and
    // a move the floor still holds is counted for the making it gets.
    #[test]
    fn a_minute_under_a_hundredth_of_the_thread_is_left_unsaid() {
        let start = Instant::now();
        let mut turns = Turns::from(start);
        let moved = Weighing {
            heard: vec![("jobs", true)],
            ..Weighing::default()
        };
        turns.turned(start);
        turns.weighed(&moved, start + ms(599));
        let quiet = turns.said(start + SAID_EVERY);
        let next = start + SAID_EVERY;
        turns.turned(next);
        turns.weighed(&Weighing::default(), next);
        turns.lap(Part::Making, next + ms(600));
        turns.made(&Moved::default(), (false, true), next + ms(600));
        let said = turns.said(next + SAID_EVERY);
        let begins = "agents: 1 turns in 60 s took 1.0% of its thread; 1 makings, 1 whole in \
                      600 ms, 1 moved no record, 0 ahead of the floor; called for by jobs 1 \
                      (0 ahead); waits ended 1; ms ";
        assert_eq!(
            (quiet, said.is_some_and(|line| line.starts_with(begins))),
            (None, true),
            "599 ms of a minute unsaid, and 600 said, its making called for by the move \
             the minute before"
        );
    }

    // The node says each session again whenever its presence is
    // written, and what else moved in one is what calls for a making.
    #[test]
    fn a_session_said_names_each_field_that_reads_otherwise() {
        let mut held = Held::default();
        held.took(&json!({"records": [
            {"key": "session:a", "standing": "running", "heard": 1, "at": "07:00",
             "presence": {"at": "07:00", "step": "reading", "context": {"used": 10, "of": 200}}},
            {"key": "session:b", "standing": "running"},
            {"key": "session:d", "presence": {"context": {"used": {"tokens": 1}}}},
        ]}));
        let again = json!({"changed": [{"key": "session:a", "heard": 2, "at": "07:05",
            "presence": {"at": "07:05", "step": "reading", "context": {"used": 10, "of": 200}}}]});
        let moved = json!({"changed": [
            {"key": "session:a", "heard": 3, "at": "07:09", "standing": "parked", "quest": null,
             "presence": {"at": "07:06", "step": "writing", "context": {"used": 12, "of": 200},
                "wants": "an answer"}},
            {"key": "session:b", "standing": "running", "presence": {"at": "07:06"}},
            {"standing": "keyless"},
            {"key": "session:c", "standing": "running"},
            {"key": "session:d", "presence": {"at": "07:06", "st\nep": 1,
                "context": {"used": {"tokens": 2}}}},
        ], "gone": ["session:b", "session:z"]});
        // A watch opened again lists every session whole.
        let listed = json!({"records": [
            {"key": "session:a", "heard": 9, "at": "07:00",
             "presence": {"at": "07:01", "step": "reading", "context": {"used": 10, "of": 200}}},
            {"key": "session:n"},
        ]});
        let named = |answer: &Value| differing(&held, answer).join(" ");
        assert_eq!(
            (named(&again), named(&moved), named(&listed)),
            (
                String::new(),
                "at presence.context.used presence.step presence.wants standing presence new \
                 presence.at presence.context.used presence.st?ep gone"
                    .to_owned(),
                "heard presence.at standing new gone gone".to_owned()
            ),
            "said again, no field. A change: its own time said apart from its presence's, \
             each field of its presence that moved and one new, how it stands, a null that \
             takes nothing away unnamed; a presence where there was none; one with no key \
             unnamed; a session not held; a presence that gained when it was said, a field \
             three deep named whole and a name with a line break spelt; one gone, the key \
             never held unnamed. A listing: when it was heard and its presence said, a \
             field it no longer says, one new, and the two held it leaves out gone"
        );
    }

    // Health reads every line for `ready … in N ms`, and the journal
    // takes a line break as the next line's start.
    #[test]
    fn a_name_is_said_cut_with_only_plain_characters() {
        let long = "a".repeat(NAME_MOST + 1);
        assert_eq!(
            [
                spelt("budgets.json"),
                spelt("ready in 1 ms\n<3>\u{17f}"),
                spelt(&long)
            ],
            [
                "budgets.json".to_owned(),
                "ready?in?1?ms??3??".to_owned(),
                format!("{}~", "a".repeat(NAME_MOST))
            ],
            "a file's name as it is, each other character as a question mark, and a long \
             one cut and said to be"
        );
    }
}

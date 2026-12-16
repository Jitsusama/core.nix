//! What each turn of the daemon's loop heard, what called for each
//! making of the rows and what each part of one took, said to the
//! journal for every minute the loop took a hundredth of its thread or
//! more. The hourly line (makings.rs) says what the makings cost and
//! never why: at rest they held 10.6% of the thread at 87 a minute,
//! 2,830 of the hour's 5,260 ahead of the floor, and nothing said which
//! source asked for them or which field of a session had moved
//! (journal, 2026-12-16). A minute under the hundredth is left unsaid,
//! so a daemon at the cost it is held to says nothing here. The hour's
//! makings are counted here too, each turn that made the rows being one.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use daemon_serve::watch::Held;
use serde_json::Value;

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
}

/// A part of a turn, timed apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Taking what was heard into the inputs.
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

/// The fields by which the sessions `answer` says read otherwise than
/// `held` holds them, weighed before the answer is taken: each by its
/// name, one of its presence's as `presence.<field>`, and one of that
/// field's own a level further. A session not held yet is `new` and a
/// key gone is `gone`. When each was heard and said is left out, as
/// what says a session again and no more (daemon-serve's
/// `says_again`), so what is named is what called for a making.
#[must_use]
pub fn differing(held: &Held, answer: &Value) -> Vec<String> {
    let mut fields = Vec::new();
    let said = ["records", "changed"]
        .iter()
        .filter_map(|listed| answer[listed].as_array())
        .flatten();
    for one in said {
        let Some(now) = one.as_object() else {
            continue;
        };
        let Some(was) = one["key"].as_str().and_then(|key| held.get(key)) else {
            fields.push("new".to_owned());
            continue;
        };
        let said_at = one.pointer("/presence/at");
        for (field, value) in now {
            let again = match field.as_str() {
                "heard" => true,
                "at" => said_at == Some(value),
                _ => false,
            };
            // A null takes a field away, and moves nothing where there
            // was none.
            let none_to_take = value.is_null() && was.get(field).is_none();
            if !(again || none_to_take) {
                differs(field, was.get(field), Some(value), &mut fields, 1);
            }
        }
    }
    let gone = answer["gone"].as_array().into_iter().flatten();
    fields.extend(
        gone.filter_map(Value::as_str)
            .filter(|key| held.get(key).is_some())
            .map(|_| "gone".to_owned()),
    );
    fields
}

/// Names `path` among `out` where `was` reads otherwise than `now`, or
/// the fields under it that do where both hold fields and `depth` is
/// short of [`DEPTH`]. When a presence was said is no field of these,
/// so one said again as it read names nothing.
fn differs(
    path: &str,
    was: Option<&Value>,
    now: Option<&Value>,
    out: &mut Vec<String>,
    depth: usize,
) {
    if was == now || path == "presence.at" {
        return;
    }
    let (held, said) = (
        was.and_then(Value::as_object),
        now.and_then(Value::as_object),
    );
    let (Some(held), Some(said)) = (held, said) else {
        out.push(path.to_owned());
        return;
    };
    if depth >= DEPTH {
        out.push(path.to_owned());
        return;
    }
    let names: BTreeSet<&String> = held.keys().chain(said.keys()).collect();
    for name in names {
        let under = format!("{path}.{name}");
        differs(&under, held.get(name), said.get(name), out, depth + 1);
    }
}

/// How many of something, by its name.
type Counts<Name> = BTreeMap<Name, u32>;

/// The turns since they were last said.
pub struct Turns {
    /// The hour's makings, said by their own line (makings.rs).
    hour: Makings,
    since: Instant,
    /// When the turn being counted began, and the part being timed.
    began: Instant,
    mark: Instant,
    /// Whether the turn's making moved a record served, and whether it
    /// ran ahead of the floor, for the hour's count once it ends.
    making: (bool, bool),
    count: u32,
    /// Those in which nothing was heard: a wait that ended.
    waits: u32,
    /// Each source heard: how often, and how often it moved something
    /// the rows read.
    heard: BTreeMap<&'static str, (u32, u32)>,
    fields: Counts<String>,
    files: Counts<String>,
    /// What moved since the last making, which the next is called for
    /// by; kept across the minute, as a making the floor holds is.
    owing: BTreeSet<&'static str>,
    /// The makings each source called for, and those of them that ran
    /// ahead of the floor.
    called: BTreeMap<&'static str, (u32, u32)>,
    makings: u32,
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
            making: (false, false),
            count: 0,
            waits: 0,
            heard: BTreeMap::new(),
            fields: Counts::new(),
            files: Counts::new(),
            owing: BTreeSet::new(),
            called: BTreeMap::new(),
            makings: 0,
            idle: 0,
            ahead: 0,
            records: Counts::new(),
            places: (0, 0, 0),
            took: [Duration::ZERO; PARTS.len()],
        }
    }

    /// Counts a turn begun at `now`, from which its first part is timed
    /// and which it hands back, first telling the journal the hour's
    /// line and the minute's where either is due.
    pub fn turned(&mut self, now: Instant) -> Instant {
        for line in [self.hour.said(now), self.said(now)].into_iter().flatten() {
            eprintln!("{line}");
        }
        self.count += 1;
        (self.began, self.mark) = (now, now);
        now
    }

    /// Counts what the turn's weighing found, ended at `now`.
    pub fn weighed(&mut self, found: &Weighing, now: Instant) {
        self.lap(Part::Weighing, now);
        self.waits += u32::from(found.heard.is_empty());
        for (source, moved) in &found.heard {
            let (heard, moving) = self.heard.entry(source).or_default();
            *heard += 1;
            *moving += u32::from(*moved);
        }
        let moved = found.heard.iter().filter(|(_, moved)| *moved);
        self.owing.extend(moved.map(|(source, _)| *source));
        self.owing.extend(found.came.iter().copied());
        for field in &found.fields {
            *self.fields.entry(field.clone()).or_default() += 1;
        }
        for file in &found.files {
            *self.files.entry(file.clone()).or_default() += 1;
        }
    }

    /// Counts the time since the last part ended as `part`'s, ended at
    /// `now`.
    pub fn lap(&mut self, part: Part, now: Instant) {
        let at = PARTS.iter().position(|(one, _)| *one == part).unwrap_or(0);
        self.took[at] += now.saturating_duration_since(self.mark);
        self.mark = now;
    }

    /// Does `work`, counting the time it took as `part`'s.
    pub fn timed<Made>(&mut self, part: Part, work: impl FnOnce() -> Made) -> Made {
        let made = work();
        self.lap(part, Instant::now());
        made
    }

    /// Counts a making whose records were held against those served by
    /// `now`, which `moved` so much of them, and whether it ran `ahead`
    /// of the floor, for each source that moved since the last.
    pub fn made(&mut self, moved: &Moved, ahead: bool, now: Instant) {
        self.lap(Part::Taking, now);
        self.making = (!moved.is_empty(), ahead);
        self.makings += 1;
        self.idle += u32::from(moved.is_empty());
        self.ahead += u32::from(ahead);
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
        let (moved, ahead) = self.making;
        let took = now.saturating_duration_since(self.began);
        self.hour.made(took, moved, ahead);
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
    /// that moved no record, those ahead of the floor, and which source
    /// called for how many; what was heard of each source and how often
    /// it moved; which fields of the sessions moved and which files
    /// landed; the records that moved by kind; and what each part took.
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
            "agents: {} turns in {} s took {:.1}% of its thread; {} makings, {} moved no \
             record, {} ahead of the floor",
            self.count,
            over.as_secs(),
            100.0 * took.as_secs_f64() / over.as_secs_f64(),
            self.makings,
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
        let singles = |counts: &Counts<String>, at_most: usize| {
            let mut most: Vec<_> = counts.iter().collect();
            most.sort_by(|one, other| other.1.cmp(one.1).then_with(|| one.0.cmp(other.0)));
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
        part("heard", pairs(&self.heard, "moved"));
        let waits = if self.waits > 0 {
            format!("{}", self.waits)
        } else {
            String::new()
        };
        part("waits ended", waits);
        part("sessions moved by", singles(&self.fields, FIELDS_SAID));
        part("files", singles(&self.files, usize::MAX));
        part("records moved", singles(&self.records, usize::MAX));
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
            fields: vec!["presence.step".to_owned(), "presence.step".to_owned()],
            ..Weighing::default()
        };
        // A turn the floor held: the sessions moved and no rows were made.
        turns.turned(start);
        turns.weighed(&sessions, start + ms(10));
        turns.places_alone(false, start + ms(10));
        // The next made them for the sessions and a window, ahead of it.
        let window = Weighing {
            heard: vec![("windows", true)],
            files: vec!["budgets.json".to_owned()],
            ..Weighing::default()
        };
        turns.turned(start + ms(300));
        turns.weighed(&window, start + ms(320));
        turns.lap(Part::Making, start + ms(720));
        let moved = Moved {
            changed: vec![json!({"kind": "row"}), json!({"kind": "drawer"}), json!({})],
            gone: vec!["row:agents:a".to_owned()],
        };
        turns.made(&moved, true, start + ms(820));
        turns.lap(Part::Telling, start + ms(830));
        turns.lap(Part::Routes, start + ms(850));
        turns.places(true, start + ms(1050));
        // A wait that ended with a time come due made them again, and
        // moved nothing.
        turns.turned(start + ms(2000));
        let due = Weighing {
            came: vec!["due"],
            ..Weighing::default()
        };
        turns.weighed(&due, start + ms(2000));
        turns.lap(Part::Making, start + ms(2080));
        turns.made(&Moved::default(), false, start + ms(2080));
        turns.places(false, start + ms(2080));
        let early = turns.said(start + SAID_EVERY / 2);
        let minute = turns.said(start + SAID_EVERY);
        assert_eq!(
            (early, minute),
            (
                None,
                Some(
                    "agents: 3 turns in 60 s took 1.4% of its thread; 2 makings, 1 moved no \
                     record, 1 ahead of the floor; called for by due 1 (0 ahead), sessions 1 \
                     (1 ahead), windows 1 (1 ahead); heard sessions 2 (1 moved), measured 1 \
                     (0 moved), windows 1 (1 moved); waits ended 1; sessions moved by \
                     presence.step 2; files budgets.json 1; records moved drawer 1, gone 1, \
                     row 1, unkinded 1; ms weighing 30, making 480, taking 100, telling 10, \
                     routes 20, places 200, places alone 0; places made 2 after a making \
                     (1 told), 0 alone"
                        .to_owned()
                )
            ),
            "nothing before the minute, and at it every count"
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
        turns.made(&Moved::default(), false, next + ms(600));
        let said = turns.said(next + SAID_EVERY);
        let begins = "agents: 1 turns in 60 s took 1.0% of its thread; 1 makings, 1 moved no \
                      record, 0 ahead of the floor; called for by jobs 1 (0 ahead); waits ended 1; ms ";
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
        ]}));
        let again = json!({"changed": [{"key": "session:a", "heard": 2, "at": "07:05",
            "presence": {"at": "07:05", "step": "reading", "context": {"used": 10, "of": 200}}}]});
        let moved = json!({"changed": [
            {"key": "session:a", "heard": 3, "at": "07:09", "standing": "parked", "quest": null,
             "presence": {"at": "07:06", "step": "writing", "context": {"used": 12, "of": 200},
                "wants": "an answer"}},
            {"key": "session:b", "standing": "running", "presence": {"at": "07:06"}},
            {"key": "session:c", "standing": "running"},
        ], "gone": ["session:b", "session:z"]});
        assert_eq!(
            (differing(&held, &again), differing(&held, &moved)),
            (
                Vec::new(),
                [
                    "at",
                    "presence.context.used",
                    "presence.step",
                    "presence.wants",
                    "standing",
                    "presence",
                    "new",
                    "gone"
                ]
                .map(str::to_owned)
                .to_vec()
            ),
            "said again, no field; then its own time said apart from its presence's, each \
             field of its presence that moved and one new, how it stands, a null that takes \
             nothing away unnamed, a presence where there was none, a session not held and \
             one gone, the key never held unnamed"
        );
    }
}

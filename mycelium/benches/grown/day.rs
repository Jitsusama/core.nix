//! A recorded day of the mesh, as counts alone, and that day played to
//! a realm scaled to its cells: who sends how much to how many, of
//! which intent and how long, and how often a presence changes.
//!
//! No word of any message is held: a day is how many were sent, by how
//! many sessions, how unevenly, to how many addresses each, and how
//! long they were.

use std::fs;
use std::io;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use mycelium::group::Group;
use mycelium::mesh;
use mycelium::record::Intent;
use mycelium::wire::Draft;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::bounds::{self, Measure};
use crate::cells::{self, Realm};
use crate::hearing::Hearing;
use crate::home::to_f64;
use crate::parts::Begin;

/// How often each session's presence changed on a recorded day, a
/// minute: 103 sessions made 56 changes a minute
/// (`protocol/the-socket/the-daemon-interface.md`).
const PRESENCE_CHANGES_A_MINUTE: f64 = 56.0 / 103.0;

/// The part of a hold played at the day's busiest minute's rate; the
/// rest is played at its busiest hour's.
const AT_THE_PEAK: f64 = 0.1;

/// How many sessions sent the most on a recorded day, whose share of
/// all that was sent a day says ([`Day::busiest_sent`]).
const BUSIEST: usize = 5;

/// How long a message stays at the top of the mesh's folder, in
/// seconds, and how long a day is.
const AT_THE_TOP: u64 = 6 * 60 * 60;
const A_DAY: u64 = 24 * 60 * 60;

/// A day of the mesh as counts.
#[derive(Clone, Deserialize)]
pub struct Day {
    /// How many messages were sent.
    messages: u32,
    /// How many sessions the mesh held.
    sessions: u32,
    /// The most messages in one hour.
    busiest_hour: u32,
    /// The most messages in one minute.
    busiest_minute: u32,
    /// How many the five sessions that sent the most sent between
    /// them.
    busiest_sent: u32,
    /// How many answered another.
    answers: u32,
    /// How many asked a question.
    questions: u32,
    /// How many were a finding.
    findings: u32,
    /// How many named each count of addresses or groups, as
    /// `[targets, messages]`.
    to_count: Vec<(usize, u32)>,
    /// How many named a group.
    to_groups: u32,
    /// A message's length in characters at its median, ninth decile,
    /// ninety-ninth centile and longest.
    text_chars: [u32; 4],
}

impl Day {
    /// Tuesday 15 December 2026 as one worker machine's mesh folder
    /// held it: 4,163 messages among 196 sessions. A worker's link
    /// holds back lines whose every peer lives elsewhere, so it is one
    /// machine's view of the day and less than the realm's.
    pub fn recorded() -> Self {
        Self {
            messages: 4163,
            sessions: 196,
            busiest_hour: 314,
            busiest_minute: 26,
            busiest_sent: 2131,
            answers: 1037,
            questions: 349,
            findings: 97,
            to_count: vec![
                (1, 3225),
                (2, 169),
                (3, 99),
                (4, 76),
                (6, 63),
                (8, 91),
                (11, 44),
                (14, 46),
                (17, 172),
                (21, 31),
                (24, 139),
                (43, 8),
            ],
            to_groups: 649,
            text_chars: [950, 2563, 7977, 17435],
        }
    }

    /// A day read from `file`, as JSON of this shape.
    pub fn read(file: &Path) -> io::Result<Self> {
        serde_json::from_str(&fs::read_to_string(file)?).map_err(io::Error::other)
    }

    /// This day as the result file holds it.
    pub fn written(&self) -> Value {
        json!({
            "messages": self.messages,
            "sessions": self.sessions,
            "busiest_hour": self.busiest_hour,
            "busiest_minute": self.busiest_minute,
            "busiest_sent": self.busiest_sent,
            "answers": self.answers,
            "questions": self.questions,
            "findings": self.findings,
            "to_count": self.to_count,
            "to_groups": self.to_groups,
            "text_chars": self.text_chars,
        })
    }

    /// This day in one number, the same wherever the same day is
    /// read (FNV-1a over what the result file holds of it).
    pub fn digest(&self) -> u64 {
        let written = self.written().to_string();
        let mixed =
            |digest: u64, byte: u8| (digest ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        written.bytes().fold(0xcbf2_9ce4_8422_2325, mixed)
    }

    /// How many messages `cells` cells would have at the top of the
    /// mesh's folder, at the whole day's rate.
    pub fn at_the_top(&self, cells: usize) -> usize {
        let cells = u64::try_from(cells).unwrap_or(u64::MAX);
        let held = u64::from(self.messages).saturating_mul(cells) * AT_THE_TOP
            / (u64::from(self.sessions.max(1)) * A_DAY);
        usize::try_from(held).unwrap_or(usize::MAX)
    }

    /// How many messages a second `cells` cells send in the day's
    /// busiest hour, and in its busiest minute.
    fn rates(&self, cells: usize) -> (f64, f64) {
        let scale = to_f64(cells) / f64::from(self.sessions.max(1));
        (
            f64::from(self.busiest_hour) / 3600.0 * scale,
            f64::from(self.busiest_minute) / 60.0 * scale,
        )
    }

    /// A message's length, drawn as the day's were long.
    pub fn text_chars(&self, random: &mut Random) -> usize {
        let [median, ninth, last, longest] = self.text_chars.map(below);
        // A draw in a thousand, laid along the day's lengths.
        let draw = random.below(1000);
        match draw {
            0..500 => 40 + median.saturating_sub(40) * draw / 500,
            500..900 => median + ninth.saturating_sub(median) * (draw - 500) / 400,
            900..990 => ninth + last.saturating_sub(ninth) * (draw - 900) / 90,
            _ => last + longest.saturating_sub(last) * (draw - 990) / 10,
        }
    }

    /// How many addresses or groups a message names, drawn as the
    /// day's did.
    fn targets(&self, random: &mut Random) -> usize {
        let whole: u32 = self.to_count.iter().map(|(_, messages)| messages).sum();
        let mut left = random.below(below(whole));
        for &(targets, messages) in &self.to_count {
            if left < below(messages) {
                return targets;
            }
            left -= below(messages);
        }
        1
    }

    /// What a message asks, drawn as the day's did.
    fn intent(&self, random: &mut Random) -> Intent {
        let draw = random.below(below(self.messages));
        if draw < below(self.questions) {
            Intent::Question
        } else if draw < below(self.questions + self.findings) {
            Intent::Finding
        } else {
            Intent::Fyi
        }
    }

    /// Who sends a message, of `cells` cells, drawn as unevenly as
    /// the day's senders were: the few that stand for its busiest five
    /// send the share those five did.
    fn sender(&self, random: &mut Random, cells: usize) -> usize {
        let few = (cells * BUSIEST / below(self.sessions.max(1))).clamp(1, cells);
        if random.below(below(self.messages)) < below(self.busiest_sent) {
            random.below(few)
        } else {
            random.below(cells)
        }
    }
}

/// A count of milliseconds as the clock's, the most it holds where it
/// is more.
fn long(count: u128) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// A count of the day's as a number to draw below.
fn below(count: u32) -> usize {
    usize::try_from(count).unwrap_or(usize::MAX)
}

/// One message written into the mesh's folders.
pub struct Post {
    /// How many cells' watches are to hear it as theirs.
    pub hearers: u32,
    /// How far into the run it was written.
    pub at: Duration,
    /// How long writing its file took: none where a cell held on
    /// another part's machine wrote it.
    wrote: Option<Duration>,
}

/// What was played to a realm.
pub struct Played {
    /// Each message, in the order written.
    pub posts: Vec<Post>,
    /// How many presences were written anew.
    presences: usize,
}

impl Played {
    /// What was written, as measures.
    pub fn measures(&self, hold: u64) -> Vec<Measure> {
        let mut wrote: Vec<f64> = self
            .posts
            .iter()
            .filter_map(|post| post.wrote)
            .map(|wrote| wrote.as_secs_f64() * 1000.0)
            .collect();
        wrote.sort_by(f64::total_cmp);
        let seconds = Duration::from_secs(hold).as_secs_f64();
        vec![
            Measure::said("rig", "messages written", to_f64(wrote.len()), ""),
            Measure::said(
                "rig",
                "messages written a second",
                to_f64(wrote.len()) / seconds,
                "/s",
            ),
            Measure::said(
                "rig",
                "presences written a second",
                to_f64(self.presences) / seconds,
                "/s",
            ),
            Measure::said(
                "rig",
                "a message's write, p99",
                bounds::at(&wrote, 990),
                "ms",
            ),
        ]
    }
}

/// Plays the day to `realm` for `hold`: messages written into the
/// mesh's folders as sessions write them, a tenth of the time at the
/// day's busiest minute's rate and the rest at its busiest hour's, and
/// presences written anew as live ones change. Each message's text
/// opens with which it is and when it was written, counted from
/// `start`, so the watch hearing it says how long it took.
///
/// Of a realm run as parts the day begins at `shared`, on every part
/// alike: each draws the whole day from the same seed and does only
/// what the cells it holds do, so each knows every message another
/// part's cell writes, by the number its text opens with and by an id
/// made from when the day set it.
pub fn played(
    realm: &mut Realm,
    day: &Day,
    hold: Duration,
    start: Instant,
    hearing: &Hearing,
    shared: Option<Begin>,
) -> io::Result<Played> {
    let mut random =
        Random::seeded(0x2545_f491_4f6c_dd1d ^ u64::try_from(realm.len()).unwrap_or(u64::MAX));
    let (hour, minute) = day.rates(realm.len());
    let changes = PRESENCE_CHANGES_A_MINUTE / 60.0 * to_f64(realm.len());
    let begun = shared.map_or_else(Instant::now, |shared| shared.at);
    let mut played = Played {
        posts: Vec::new(),
        presences: 0,
    };
    // The last message to one address, for the next answer to answer.
    let mut last: Option<(usize, usize, String)> = None;
    let mut post_due = Duration::ZERO;
    let mut change_due = Duration::ZERO;
    loop {
        let next = post_due.min(change_due);
        if next >= hold {
            break;
        }
        thread::sleep((begun + next).saturating_duration_since(Instant::now()));
        if change_due <= post_due {
            let n = random.below(realm.len());
            // Each change starts or ends a turn, so a far end has
            // something it reads to be told of.
            let busy = !realm.busy(n);
            hearing.changing(&realm.cell(n).session, busy);
            realm.changed(n, busy)?;
            played.presences += usize::from(realm.here(n));
            change_due += random.wait(changes);
            continue;
        }
        let peak = post_due.as_secs_f64() < hold.as_secs_f64() * AT_THE_PEAK;
        post_due += random.wait(if peak { minute } else { hour });
        let index = played.posts.len();
        let (draft, from, hearers, answered) = drafted(
            realm,
            day,
            &mut random,
            last.take(),
            index,
            (start, shared.is_some()),
        );
        let (mut id, mut body) = mesh::written(&draft, std::process::id());
        if let Some(shared) = shared {
            // The mesh's own shape, of what every part knows alike,
            // and the time a node holds an id to.
            let set = shared.clock.saturating_add(long(next.as_millis()));
            id = format!("{set}-{}-1-{index:08x}", draft.from);
            body["id"] = json!(id);
            let at = jiff::Timestamp::from_millisecond(i64::try_from(set).unwrap_or(i64::MAX));
            if let Ok(at) = at {
                body["at"] = json!(format!("{at:.3}"));
            }
        }
        body["hosted"] = json!(true);
        let writing = Instant::now();
        let wrote = if realm.here(from) {
            realm.post(from, &id, &body)?;
            Some(writing.elapsed())
        } else {
            None
        };
        played.posts.push(Post {
            hearers,
            at: writing.saturating_duration_since(start),
            wrote,
        });
        last = answered.map(|(from, to)| (from, to, id));
    }
    Ok(played)
}

/// The next message: who sends it, to whom, asking what, how long,
/// which cell sends it and how many cells held here are to hear it as
/// theirs. A message to one address says who sent it and who it
/// reached, for the next to answer, as a quarter of the day's did.
/// Its text opens with which it is and how long after `start` it was
/// written, `padded` to one length where every part must draw the
/// same words after it.
fn drafted(
    realm: &Realm,
    day: &Day,
    random: &mut Random,
    last: Option<(usize, usize, String)>,
    index: usize,
    (start, padded): (Instant, bool),
) -> (Draft, usize, u32, Option<(usize, usize)>) {
    let cells = realm.len();
    let replies = random.below(below(day.messages)) < below(day.answers);
    let (from, targets, re) = match last {
        Some((asker, heard, id)) if replies => (heard, vec![asker], Some(id)),
        _ => {
            let from = day.sender(random, cells);
            let count = day.targets(random).min(cells.saturating_sub(1)).max(1);
            let mut targets: Vec<usize> = (0..count)
                .map(|_| (from + 1 + random.below(cells.max(2) - 1)) % cells)
                .collect();
            targets.sort_unstable();
            targets.dedup();
            (from, targets, None)
        }
    };
    // Only a message that answers none goes to a group here, so those
    // do as often as makes the day's share of the whole.
    let to_group = re.is_none()
        && random.below(below(day.messages.saturating_sub(day.answers))) < below(day.to_groups);
    let (groups, hearers) = if to_group {
        // The quest's group, which the cells that share it hear.
        let group = realm.cell(from).groups[1].clone();
        let hearers = realm.hearing(&group);
        (vec![group], hearers)
    } else {
        let groups = targets
            .iter()
            .map(|&to| realm.cell(to).groups[0].clone())
            .collect();
        let here = targets.iter().filter(|&&to| realm.here(to)).count();
        (groups, u32::try_from(here).unwrap_or(u32::MAX))
    };
    let written = start.elapsed().as_nanos();
    let opening = if padded {
        format!("{index:08} {written:018} ")
    } else {
        format!("{index} {written} ")
    };
    let chars = day.text_chars(random).max(opening.len());
    let text = format!("{opening}{}", cells::words(random, chars - opening.len()));
    let answered = (!to_group && targets.len() == 1).then(|| (from, targets[0]));
    let draft = Draft {
        from: realm.cell(from).address.clone(),
        groups: groups
            .into_iter()
            .filter_map(|group| Group::new(group).ok())
            .collect(),
        intent: Some(if re.is_some() {
            Intent::Fyi
        } else {
            day.intent(random)
        }),
        text,
        re,
        realm: None,
        proposes: false,
    };
    (draft, from, hearers, answered)
}

/// Numbers drawn in an order a seed fixes, so a run sends the same
/// each time (`SplitMix64`).
pub struct Random(u64);

impl Random {
    /// A draw that `seed` fixes.
    pub const fn seeded(seed: u64) -> Self {
        Self(seed)
    }

    /// The next number.
    pub const fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number below `most`, or none of none.
    pub fn below(&mut self, most: usize) -> usize {
        if most == 0 {
            return 0;
        }
        let most = u64::try_from(most).unwrap_or(u64::MAX);
        usize::try_from(self.next() % most).unwrap_or(0)
    }

    /// A number from nothing up to one.
    fn unit(&mut self) -> f64 {
        // The top 32 bits, which a float holds whole.
        let top = u32::try_from(self.next() >> 32).unwrap_or(u32::MAX);
        f64::from(top) / (f64::from(u32::MAX) + 1.0)
    }

    /// How long until the next of what comes `rate` times a second,
    /// drawn so they come as unevenly as chance has them.
    fn wait(&mut self, rate: f64) -> Duration {
        if rate <= 0.0 {
            return Duration::from_secs(3600);
        }
        let draw = (1.0 - self.unit()).max(f64::MIN_POSITIVE);
        Duration::from_secs_f64(-draw.ln() / rate)
    }
}

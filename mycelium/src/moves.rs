//! The moves of the last hours, as the machine that made the others
//! reads them: one line of how many there were and how long they
//! took, and a line a move.
//!
//! A move is a session carried from one machine to another. The node
//! that carried it on keeps one line of it ([`Carry`]): this machine's
//! own in its timings, and that of a machine it made in the file that
//! machine lays in the quest's outbox ([`CARRIED`]), which this one
//! takes home to `outbox.from-<machine>/` of the quest's scratch. An
//! outbox comes home only of a quest this machine began or was
//! given, so the node of a machine it made tells its own of every
//! carry that left that machine too, with what it took once it
//! ended, and that is read as the same line (`moves/told.rs`). The
//! machine a session landed on says how its arrival went in a file it
//! sends home as an outbox comes, or keeps in the quest's `arrivals/`
//! where it landed here. So the machine that made the others holds
//! each half, and joins them here by the session's id.
//!
//! A move took as long as its carry: from when it was asked until the
//! session's pi said it runs where it went, by the clock of the
//! machine it left. Its steps are the carry's six, the two that hold
//! most of a move opened where a file says what filled them: `push`
//! as `push.told`, the wait until the packing began, and the
//! handover's own steps, and `answer` as the arrival's steps and
//! `answer.pi`, the pi's start, which is what is left of the close
//! and the answer once the arrival is taken from them, since an
//! arrival begins as its start is answered. Its slowest step is the
//! longest of those. A carry its node told of and said no time for,
//! as a node from before tells every carry and any node one on its
//! way, is a move whose end wasn't said, and takes no time said
//! anywhere. A carry that failed at `find` is an order refused
//! before a session was told of it, and no move.
//!
//! How it landed is the arrival's own word and nothing softer: whole
//! where its file says `whole`, and of a scratch it brought that it
//! was laid and nothing needed stayed. One whose scratch was laid
//! only later landed short, mended or not. A file that still says it
//! is arriving, one another carry left and no file at all are not
//! known, counted apart from whole and from short. Of a carry its
//! node told of, whose arrival's file may come home by no road, the
//! machine it landed on says the same word of the same file beside
//! the sworn line it tells this one's node, which keeps it
//! (`moves/landed.rs`). That word names its carry and a file names
//! none, so the word is the move's where it was said; a move no
//! file and no such word says of is not known.
//!
//! Software began a move where its line names the node as who ordered
//! it, `node@<machine>`: a program asked the carry of the node, or the
//! node eased its machine. Any other was asked by a cell or a hand.
//!
//! Another machine's line and an arrival's file are that machine's
//! claims, and the hour's line is sent on to groups. So a line is
//! taken as from the machine its folder or its file names and of the
//! quest whose scratch it came home to, or one it names by an id,
//! and one that names anything by other than a plain name is no
//! line: no word of a machine's own choosing is said on. Where such
//! a line's move went is such a word too, so the hour's line names
//! that machine only where it is the one that reads or one its book
//! says it made.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::carry::through;
use crate::timings::{Act, CARRIED, CARRIED_KEPT, Carry, Moved, Timed, Took};

pub mod asked;
pub mod landed;
mod legs;
#[cfg(test)]
mod tests;
mod told;

use legs::Legs;

/// The folders of a quest's scratch another machine's outbox lands in
/// open with this, that machine's name after it
/// ([`crate::gate::outbox::landing`]).
const TAKEN_FROM: &str = "outbox.from-";

/// The folder of a quest's scratch the arrivals on this machine are
/// recorded in, a file a session.
const ARRIVALS: &str = "arrivals";

/// How far two machines' clocks may differ: an arrival's file is
/// stamped by the machine it landed on, a carry's line by the one it
/// left, and a line stamped further ahead of this machine than this
/// is of no hour yet.
const CLOCKS_APART: jiff::SignedDuration = jiff::SignedDuration::from_mins(1);

/// The most bytes of a quest's, a session's or a machine's name.
const NAME_MOST: usize = 100;

/// The most bytes of a step's name as a file says it.
const STEP_MOST: usize = 24;

/// The most steps of a handover or an arrival, as a carry's line
/// keeps them, and of a carry's own.
const STEPS_MOST: usize = 101;

/// The most sessions of one carry that are read as moves.
const SESSIONS_MOST: usize = 64;

/// How a move landed, as its arrival says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Landed {
    /// Its arrival says it came whole, its scratch laid and nothing
    /// needed left behind.
    Whole,
    /// Its arrival says it did not, or that its scratch was laid only
    /// after.
    Short,
    /// No arrival's file of this carry says, or it says only that it
    /// is arriving.
    Unknown,
}

/// How a move ended, as its carry's line says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    /// Its session was seen running where it went.
    Ran,
    /// Its carry failed at this step.
    Failed(String),
    /// Its line was laid as the answer step began and none came after,
    /// as from a machine stopped before its carry ended, or its node
    /// told of it and said nothing of what it took.
    Unsaid,
}

/// One move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    /// The session moved, or the quest where its carry names none.
    pub of: String,
    /// Its quest.
    pub quest: String,
    /// The machine it left.
    pub from: String,
    /// The machine it went to.
    pub to: String,
    /// Whether the machine that reads knows that machine: by its own
    /// node's line, as itself, or as one its book says it made.
    pub to_known: bool,
    /// When it was asked, where its line says, else when it ended.
    pub at: String,
    /// How long its carry took, in milliseconds, where a line says.
    pub ms: Option<u64>,
    /// Each step, in the order they finished.
    pub steps: Vec<Took>,
    /// How it ended.
    pub end: End,
    /// How it landed.
    pub landed: Landed,
    /// Whether software began it, rather than a cell or a hand.
    pub software: bool,
}

impl Move {
    /// Its longest step.
    #[must_use]
    pub fn slowest(&self) -> Option<&Took> {
        self.steps.iter().max_by_key(|took| took.ms)
    }

    /// The move as one line of `key=value` words, a step that didn't
    /// happen left out and never said as zero. Its `whole` is how long
    /// the whole of it took, in seconds, left out where no line says;
    /// how it landed is `landed`.
    #[must_use]
    pub fn said(&self) -> String {
        let mut line = format!("clock kind=move of={} at={}", self.of, self.at);
        if let Some(ms) = self.ms {
            let _ = write!(line, " whole={}", seconds(ms));
        }
        if let Some(slowest) = self.slowest() {
            let _ = write!(line, " slowest={}:{}", slowest.step, seconds(slowest.ms));
        }
        if !self.steps.is_empty() {
            let steps: Vec<String> = (self.steps.iter())
                .map(|took| format!("{}:{}", took.step, seconds(took.ms)))
                .collect();
            let _ = write!(line, " steps={}", steps.join(","));
        }
        let end = match &self.end {
            End::Ran => "ok".to_owned(),
            End::Failed(step) => format!("failed:{step}"),
            End::Unsaid => "unsaid".to_owned(),
        };
        let by = if self.software { "software" } else { "asked" };
        let landed = match self.landed {
            Landed::Whole => "whole",
            Landed::Short => "short",
            Landed::Unknown => "unknown",
        };
        let _ = write!(line, " end={end} by={by} landed={landed}");
        line
    }
}

/// `ms` as seconds to a tenth: a move's times are two machines'
/// clocks and a look every so often, so nothing finer is true.
fn seconds(ms: u64) -> String {
    let tenths = ms.saturating_add(50) / 100;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// Whether `name` is plain: letters, digits, dots, dashes and
/// underscores, a letter or a digit first, `most` bytes at the most.
fn plain(name: &str, most: usize) -> bool {
    let mut bytes = name.bytes();
    name.len() <= most
        && bytes
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

/// The first [`STEPS_MOST`] of `steps` that are named plainly.
fn stepped(steps: &[Took]) -> Vec<Took> {
    let plainly = |took: &&Took| plain(&took.step, STEP_MOST);
    (steps.iter().take(STEPS_MOST).filter(plainly).cloned()).collect()
}

/// `timed` with only what [`stepped`] keeps of its steps, and where it
/// failed only as a plain name.
fn kept(timed: &Timed) -> Timed {
    Timed {
        ms: timed.ms,
        steps: stepped(&timed.steps),
        failed: (timed.failed.clone()).filter(|step| plain(step, STEP_MOST)),
    }
}

/// Whether `carry` names its quest, its machines, each session and
/// the step it failed at plainly, as a line of a carry does.
fn sound(carry: &Carry) -> bool {
    let record = &carry.record;
    plain(&record.subject, NAME_MOST)
        && plain(&record.from, NAME_MOST)
        && (record.to.as_deref()).is_some_and(|to| plain(to, NAME_MOST))
        && (record.failed.as_deref()).is_none_or(|step| plain(step, STEP_MOST))
        && (carry.sessions.iter()).all(|moved| plain(&moved.session, NAME_MOST))
}

/// Whether `carry` told a session to go. One that failed at `find`
/// is an order refused before any session was told of it: it
/// carried nothing, so it is no move and no arrival is its.
fn began(carry: &Carry) -> bool {
    carry.record.failed.as_deref() != Some("find")
}

/// The steps of `carry` for the session `moved`, whose arrival took
/// `arrive` where a file says so.
fn steps(carry: &Carry, moved: Option<&Moved>, arrive: Option<&Timed>) -> Vec<Took> {
    let record = &carry.record;
    let part = |under: &str, step: &str, ms: u64| Took {
        step: format!("{under}.{step}"),
        ms,
    };
    let handover = moved.and_then(|moved| moved.handover.as_ref()).map(kept);
    let mut steps = Vec::new();
    for one in stepped(&record.steps) {
        match (one.step.as_str(), &handover, arrive) {
            ("push", Some(handover), _) => {
                let told = moved.and_then(|moved| moved.told);
                steps.extend(told.map(|ms| part("push", "told", ms)));
                let its = handover.steps.iter();
                steps.extend(its.map(|took| part("push", &took.step, took.ms)));
            }
            ("answer", _, Some(arrive)) => {
                let its = arrive.steps.iter();
                steps.extend(its.map(|took| part("answer", &took.step, took.ms)));
                // An arrival begins as its start is answered, so the
                // close and the answer hold it, and the pi's start
                // after it.
                let close = (record.steps.iter()).find(|took| took.step == "close");
                let since = close.map_or(0, |close| close.ms).saturating_add(one.ms);
                if arrive.failed.is_none() && record.failed.is_none() {
                    let pi = since.checked_sub(arrive.ms);
                    steps.extend(pi.map(|ms| part("answer", "pi", ms)));
                }
            }
            _ => steps.push(one),
        }
    }
    steps
}

/// What the file of `moved`'s arrival says of `carry`, read in the
/// `quest`'s scratch on the machine `here`: how it landed, and how
/// long its arrival took. A file stamped outside the carry, give or
/// take two clocks, is another carry's, and so is one stamped nearer
/// another of `legs`, the carries read.
fn arrival(
    quest: &Path,
    here: &str,
    carry: &Carry,
    moved: &Moved,
    legs: &Legs,
) -> (Landed, Option<Timed>) {
    let record = &carry.record;
    let to = record.to.as_deref().unwrap_or_default();
    let file = if to == here {
        quest.join(ARRIVALS).join(format!("{}.json", moved.session))
    } else {
        let landed = quest.join(format!("{TAKEN_FROM}{to}"));
        landed.join(format!("{}.arrival.json", moved.session))
    };
    let time = |said: &str| said.parse::<jiff::Timestamp>().ok();
    let read = || {
        let said: Value = serde_json::from_str(&through::done_read(&file).ok()?).ok()?;
        let at = time(said.get("at")?.as_str()?)?;
        let asked = time(moved.asked.as_deref()?)?;
        let ended = (ended(carry) != End::Unsaid)
            .then(|| time(&record.at))
            .flatten();
        let after = at >= asked.checked_sub(CLOCKS_APART).ok()?;
        let before =
            ended.is_none_or(|ended| ended.checked_add(CLOCKS_APART).is_ok_and(|by| at <= by));
        (after && before && legs.own(carry, moved, at)).then_some(said)
    };
    let Some(said) = read() else {
        return (Landed::Unknown, None);
    };
    let timed = serde_json::from_value::<Timed>(said["timed"]["arrive"].clone()).ok();
    let timed = timed.as_ref().map(kept);
    (landed::by_record(&said), timed)
}

/// How `carry` ended.
fn ended(carry: &Carry) -> End {
    let record = &carry.record;
    match &record.failed {
        Some(step) => End::Failed(step.clone()),
        None if record.steps.iter().any(|took| took.step == "answer") => End::Ran,
        None => End::Unsaid,
    }
}

/// Each move `carry` records, a session a move, read against the
/// arrivals the `quest`'s scratch holds on the machine `here`, which
/// knows the machine it went to or not, as `to_known` says; `legs`
/// are the carries read, which say whose an arrival's file is.
fn moves_of(carry: &Carry, quest: &Path, here: &str, to_known: bool, legs: &Legs) -> Vec<Move> {
    let record = &carry.record;
    let one = |moved: Option<&Moved>| {
        let asked = moved.and_then(|moved| moved.asked.as_deref());
        let asked = asked.filter(|asked| asked.parse::<jiff::Timestamp>().is_ok());
        let (landed, arrive) = moved.map_or((Landed::Unknown, None), |moved| {
            arrival(quest, here, carry, moved, legs)
        });
        // The line's own word of the arrival stands where no file
        // here says one.
        let its = || moved.and_then(|moved| moved.arrive.as_ref()).map(kept);
        let arrive = arrive.or_else(its);
        Move {
            of: moved
                .map_or(&record.subject, |moved| &moved.session)
                .clone(),
            quest: record.subject.clone(),
            from: record.from.clone(),
            to: record.to.clone().unwrap_or_default(),
            to_known,
            at: asked.unwrap_or(&record.at).to_owned(),
            ms: Some(record.ms),
            steps: steps(carry, moved, arrive.as_ref()),
            end: ended(carry),
            landed,
            software: carry
                .by
                .as_deref()
                .is_some_and(|by| by.starts_with("node@")),
        }
    };
    if carry.sessions.is_empty() {
        return vec![one(None)];
    }
    let sessions = carry.sessions.iter().take(SESSIONS_MOST);
    sessions.map(|moved| one(Some(moved))).collect()
}

/// What a machine holds of moves.
#[derive(Debug, Clone, Copy)]
pub struct Held<'a> {
    /// The carries its own timings keep.
    pub own: &'a [Carry],
    /// Its quests' scratch folders.
    pub scratch: &'a Path,
    /// Its name.
    pub machine: &'a str,
    /// The machines its book says it made, let go since or not.
    pub made: &'a BTreeSet<String>,
    /// The folder its node keeps what each machine told it of its
    /// carries in, a file a machine.
    pub told: &'a Path,
    /// The folder its node keeps how the carries that went to each
    /// machine it made landed in, as that machine said, a file a
    /// machine ([`landed::TOLD`]).
    pub landed: &'a Path,
}

/// What lies in `folder`, by name; nothing where it can't be listed.
fn folders(folder: &Path) -> Vec<PathBuf> {
    let listed = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut folders: Vec<PathBuf> = listed.map(|entry| entry.path()).collect();
    folders.sort();
    folders
}

/// The name of the folder at `path`.
fn named(path: &Path) -> Option<&str> {
    path.file_name()?.to_str()
}

/// The carries each machine laid in a quest's outbox that was taken
/// home to `scratch`, each with that quest's scratch: of each file
/// its newest [`CARRIED_KEPT`] lines, each as from the machine its
/// folder names and only of the quest it came home to.
fn laid(scratch: &Path) -> Vec<(PathBuf, Carry)> {
    let mut carries = Vec::new();
    for quest in folders(scratch) {
        for taken in folders(&quest) {
            let Some(from) = named(&taken).and_then(|name| name.strip_prefix(TAKEN_FROM)) else {
                continue;
            };
            let laid = through::done_read(&taken.join(CARRIED)).unwrap_or_default();
            let lines: Vec<&str> = laid.lines().collect();
            let newest = &lines[lines.len().saturating_sub(CARRIED_KEPT)..];
            let lines = (newest.iter()).filter_map(|line| serde_json::from_str::<Carry>(line).ok());
            for mut carry in lines {
                from.clone_into(&mut carry.record.from);
                if named(&quest) == Some(&carry.record.subject) {
                    carries.push((quest.clone(), carry));
                }
            }
        }
    }
    carries
}

/// The moves that ended from `since` until `until` that `held` holds
/// a line of: the carries its own timings keep, each another machine
/// laid in a quest's outbox that was taken home, and each another
/// machine's node told this one's of ([`told::carries`]), a move
/// said twice counted once ([`told::Told::joins`]) and one the
/// machine it went to told of landing as that machine said
/// ([`landed::Heard`]), whatever a file says. Such a line is
/// that machine's claim, so it is taken as from the machine its
/// folder names and only of the quest whose scratch it came home to.
/// Every such line is read before a move is made of one, in the hour
/// or not, since an arrival's file is the carry's it is stamped
/// nearest ([`Legs`]). They come oldest first.
#[must_use]
pub fn read(held: &Held, (since, until): (jiff::Timestamp, jiff::Timestamp)) -> Vec<Move> {
    let ahead = until.checked_add(CLOCKS_APART).unwrap_or(until);
    let within = |carry: &Carry| {
        let at = carry.record.at.parse::<jiff::Timestamp>();
        carry.record.act == Act::Carry
            && sound(carry)
            && began(carry)
            && at.is_ok_and(|at| since <= at && at <= ahead)
    };
    let taken = laid(held.scratch);
    let told = told::carries(held.told, held.machine);
    let mut legs = Legs::default();
    let lines = (held.own.iter())
        .chain(taken.iter().map(|(_, carry)| carry))
        .chain(told.iter().map(|told| &told.carry));
    lines.for_each(|carry| legs.take(carry));
    let mut moves: Vec<Move> = (held.own.iter())
        .filter(|carry| within(carry))
        .flat_map(|carry| {
            let quest = held.scratch.join(&carry.record.subject);
            moves_of(carry, &quest, held.machine, true, &legs)
        })
        .collect();
    let known = |carry: &Carry| {
        let to = carry.record.to.as_deref();
        to.is_some_and(|to| to == held.machine || held.made.contains(to))
    };
    for (quest, carry) in taken.iter().filter(|(_, carry)| within(carry)) {
        moves.extend(moves_of(carry, quest, held.machine, known(carry), &legs));
    }
    let mut heard = landed::Heard::kept_in(held.landed, held.machine);
    for told in &told {
        let carry = &told.carry;
        if within(carry) {
            let quest = held.scratch.join(&carry.record.subject);
            // A file of an arrival names no carry, and the word does.
            let word = told.landed(&mut heard);
            for mut one in moves_of(carry, &quest, held.machine, known(carry), &legs) {
                if word != Landed::Unknown {
                    one.landed = word;
                }
                told.joins(&mut moves, one, word);
            }
        }
    }
    moves.sort_by(|one, other| one.at.cmp(&other.at));
    moves
}

/// The one line of `moves` over the last `hours`: how many there
/// were and how many of them software began, the middle and the
/// slowest of those that ran where they went with the slowest's
/// longest step, and how many landed whole. The slowest is said to
/// have gone to a machine by name only where [`Move::to_known`].
/// Nothing where there were none.
#[must_use]
pub fn said(moves: &[Move], hours: u16) -> Option<String> {
    if moves.is_empty() {
        return None;
    }
    let stretch = if hours == 1 {
        "hour".to_owned()
    } else {
        format!("{hours} hours")
    };
    let noun = if moves.len() == 1 { "move" } else { "moves" };
    let software = moves.iter().filter(|one| one.software).count();
    let mut line = format!(
        "{} {noun} in the last {stretch}, {software} begun by software and {} asked",
        moves.len(),
        moves.len() - software
    );
    let mut ran: Vec<&Move> = moves.iter().filter(|one| one.end == End::Ran).collect();
    let took = |one: &Move| one.ms.unwrap_or(0);
    ran.sort_by_key(|one| took(one));
    match ran.last() {
        Some(slowest) => {
            // The middle one by nearest rank, as a spread takes it.
            let median = ran[ran.len().div_ceil(2) - 1];
            let to = if slowest.to_known {
                slowest.to.as_str()
            } else {
                "a machine it doesn't know"
            };
            let _ = write!(
                line,
                ": median {} s, slowest {} s ({} {} to {to}",
                seconds(took(median)),
                seconds(took(slowest)),
                slowest.quest,
                slowest.from
            );
            if let Some(step) = slowest.slowest() {
                let _ = write!(line, ", its {} {} s", step.step, seconds(step.ms));
            }
            line.push(')');
        }
        None => line.push_str(": none seen to run where it went"),
    }
    let landed = |landed: Landed| moves.iter().filter(|one| one.landed == landed).count();
    let _ = write!(
        line,
        "; {} whole, {} not, {} not known",
        landed(Landed::Whole),
        landed(Landed::Short),
        landed(Landed::Unknown)
    );
    let failed = (moves.iter()).filter(|one| matches!(one.end, End::Failed(_)));
    match failed.count() {
        0 => {}
        failed => {
            let _ = write!(line, "; {failed} failed");
        }
    }
    match moves.iter().filter(|one| one.end == End::Unsaid).count() {
        0 => {}
        unsaid => {
            let _ = write!(line, "; {unsaid} whose end wasn't said");
        }
    }
    Some(line)
}

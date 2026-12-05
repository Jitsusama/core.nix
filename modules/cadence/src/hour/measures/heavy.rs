//! Heavy runs started on this machine, the one Joel works at, that ended
//! since the hour last counted them: each run the harness's queue gave a
//! turn that ran a minute or more, held to none and laid to the cell
//! whose session started it. He said "we should not be building fuck all
//! on this machine" (3 December). Until 5 December the hour held the busy
//! World cells here to none instead, which nobody could reach: they are
//! his own attended windows and the sessions that must run here, and a
//! busy cell that starts nothing heavy loads nothing (WCJQSG, that day).
//!
//! A run is an event, so each is counted once: an hour counts from where
//! the last judged one stopped ([`Window`]), not an hour back from a
//! moment that moves with how long the hour took, and one that can't
//! judge, its record unread or ending on a line that isn't the queue's,
//! or holding a run whose length won't read and none it could count,
//! leaves its runs to the next. Nothing else leaves an hour unjudged:
//! until 5 December one run whose realm didn't answer did, which kept
//! every cell's runs unasked for as long as that realm's node was down
//! (#8245's round, F1, F25), so such a run is laid to the orchestrator.
//!
//! The queue's record is all it reads, so what that can't show is said on
//! the card. A run is written when it ends, so one still going is counted
//! in the hour it ends, once, however long it ran; and a run started
//! outside the queue is in no record. Every kind of run is counted but a
//! World git run, which waits its turn too and is no load, so a kind the
//! queue adds is counted until it's named here. A run its sender handed
//! to another machine, or that the queue believed would go, is left out
//! by the record's own word and listed beside its cell; a line of an
//! older harness has no such word, so its step's words are read instead,
//! and no more than they prove. A step told neither way is left out as
//! only believed to go: under a quest it is sent wherever a machine is
//! placed for it, which its words can't tell from one made here, and
//! counted, each cell that sent its run as the command's help teaches
//! would be asked every hour (#8260's round, F21). A cell that holds
//! its run must start here says so in answer to its line, for the
//! orchestrator to rule on.
//!
//! A cell with heavy runs in this count and the hour before it is told to
//! the orchestrator too, as is a run whose session the realms give no
//! address.

use std::collections::BTreeMap;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::Value;

use super::{Class, Measure, count, lines, seconds};
use crate::card::one_line;

/// The key the hour shows it under.
pub const KEY: &str = "heavy-here";

/// The kinds of run that are no load: a World git run, which waits its
/// turn for the disk and books no cores.
const LIGHT: [&str; 1] = ["world-walk"];

/// The least a run lasts, in seconds, to count: by how long it ran, not
/// by what the queue guessed of it before it started.
const HEAVY: i64 = 60;

const HOUR: i64 = 3600;

/// The furthest back a count reaches, in seconds: a machine asleep a
/// night counts its evening's runs when it wakes, and one off a week
/// doesn't lay a week of them.
const REACH: i64 = 6 * HOUR;

/// How long before the record was read a count stops, in seconds, since
/// a run's line is written a moment after the end it gives: what ended
/// later is the next hour's.
const SETTLE: i64 = 10;

/// What a step that only sends its work to another machine opens with.
const SENT: &str = "elsewhere run ";

/// The most of a step's words a line shows, in characters.
const SHOWN: usize = 60;

/// The most of a session's id a line shows, in characters: an id the
/// realms list is that long, and the record's is its session's word.
const ID_SHOWN: usize = 36;

/// Where the last judged hour stopped counting, none where none was
/// kept, and the moment this one read the record, both in seconds.
#[derive(Debug, Clone, Copy)]
pub struct Window {
    pub through: Option<i64>,
    pub read: i64,
}

impl Window {
    /// The last moment this hour counts.
    fn stops(self) -> i64 {
        self.read - SETTLE
    }

    /// The moment this hour counts from, and why where that isn't where
    /// the last one stopped.
    fn starts(self) -> (i64, Option<&'static str>) {
        match self.through {
            None => (
                self.stops() - HOUR,
                Some("counted from an hour back, as no hour kept where the last one stopped"),
            ),
            // A clock set back since: counted from the stop, nothing
            // would be, with nothing said.
            Some(through) if through > self.stops() => (
                self.stops() - HOUR,
                Some(
                    "counted from an hour back, as the last hour stopped at a time after \
                     this one",
                ),
            ),
            Some(through) if through < self.stops() - REACH => (
                self.stops() - REACH,
                Some(
                    "counted from 6 hours back, the most it reaches, so a run that ended \
                     before then went uncounted",
                ),
            ),
            Some(through) => (through, None),
        }
    }
}

/// The measure, and where the next hour counts from: where this one
/// stopped, or, where it couldn't judge, where it counted from, so its
/// runs are the next's.
#[derive(Debug)]
pub struct Counted {
    pub measure: Measure,
    pub through: i64,
}

/// Where a run went, as far as the record says.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Went {
    /// Nothing says it left.
    Here,
    /// Its sender named the machine it handed the run to.
    Said,
    /// Only believed gone: by the queue ahead of the run, or by its
    /// step's words on a line with no word of the queue's.
    Believed,
}

/// One run the queue gave a turn, as its record ended it.
struct Run {
    /// The id of the session that started it, empty where none is named.
    session: String,
    what: String,
    /// How long it ran, in seconds, from its turn to its end.
    ran: i64,
    ended: i64,
    went: Went,
}

/// What one line of the record reads as.
enum Line {
    /// No outcome of the queue's: no kind, or no end that reads.
    Not,
    /// A run that is no load, or that gave up waiting and never ran.
    Light,
    /// A run given a turn whose start won't read, and whose length the
    /// queue didn't say, by when it ended.
    Torn(i64),
    Run(Run),
}

impl Line {
    fn of(outcome: &Value) -> Self {
        let (Some(kind), Some(ended)) = (outcome["kind"].as_str(), seconds(&outcome["ended"]))
        else {
            return Self::Not;
        };
        if LIGHT.contains(&kind) {
            return Self::Light;
        }
        // By its turn and its end, else by how long the queue says it
        // ran: a line that says it ran, with a start that is gone or
        // won't read, is no run that gave up waiting.
        // REDMUT
        let length = outcome["ranS"].as_i64().filter(|ran| *ran < 0);
        let ran = match (seconds(&outcome["started"]), length) {
            (Some(started), _) => ended - started,
            (None, Some(ran)) => ran,
            (None, None) if outcome["started"].is_null() => return Self::Light,
            (None, None) => return Self::Torn(ended),
        };
        let what = outcome["what"].as_str().unwrap_or_default().to_owned();
        Self::Run(Run {
            session: outcome["session"].as_str().unwrap_or_default().to_owned(),
            went: went(outcome, &what),
            what,
            ran,
            ended,
        })
    }
}

/// Where the run `outcome` records went: by its sender's word, then by
/// what the queue believed, and only on a line with neither by the words
/// of its step, `what`.
fn went(outcome: &Value, what: &str) -> Went {
    if outcome["sent"]
        .as_str()
        .is_some_and(|name| !name.is_empty())
    {
        return Went::Said;
    }
    let believed = outcome["believedSent"]
        .as_bool()
        .unwrap_or_else(|| worded_away(what));
    if believed { Went::Believed } else { Went::Here }
}

/// Whether a step's words alone send its whole work elsewhere: it opens
/// with [`SENT`], whatever brackets or space come first, is not told to
/// run `--here`, and goes on to no other command. Told neither way, a
/// job is made here with no quest named or where it's placed here
/// (#8245's round, F18), and sent where a machine is placed for it: its
/// words don't say which, so it is only believed to go, and listed.
fn worded_away(what: &str) -> bool {
    let Some(rest) = what
        .trim_start_matches(|c: char| c == '(' || c.is_whitespace())
        .strip_prefix(SENT)
    else {
        return false;
    };
    let flags = rest.split(" -- ").next().unwrap_or_default();
    !flags.split_whitespace().any(|word| word == "--here") && !goes_on(rest)
}

/// Whether a shell would run more than one command of `words`: they
/// hold a `;`, a `|`, a line break, a backtick, a `$(`, a `<(` or `>(`,
/// or an `&` that is no part of a redirect. Quoted or not, since a step
/// read too strictly is only counted, and its cell says where it ran.
fn goes_on(words: &str) -> bool {
    let bytes = words.as_bytes();
    let redirects = |at: usize| {
        (at > 0 && bytes[at - 1] == b'>') || bytes.get(at + 1).is_some_and(|next| *next == b'>')
    };
    words.contains([';', '|', '\n', '`'])
        || ["$(", "<(", ">("]
            .iter()
            .any(|opens| words.contains(*opens))
        || bytes
            .iter()
            .enumerate()
            .any(|(at, byte)| *byte == b'&' && !redirects(at))
}

/// `words` on one line, its spaces single and its `·` a `-`, since that
/// mark ends a line with its owner, cut at `most` characters.
fn shown(words: &str, most: usize) -> String {
    let flat = one_line(words)
        .replace('·', "-")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if flat.chars().count() > most {
        format!("{}…", flat.chars().take(most).collect::<String>())
    } else {
        flat
    }
}

impl Run {
    /// Its step as a line says it, cut at [`SHOWN`] characters, since a
    /// step is its session's words and can run to a page.
    fn step(&self) -> String {
        let step = shown(&self.what, SHOWN);
        if step.is_empty() {
            "a step the record doesn't name".to_owned()
        } else {
            step
        }
    }

    fn minutes(&self) -> i64 {
        self.ran / 60
    }
}

/// What the realms say of the session that started a run.
enum Cell<'a> {
    /// The address it goes by.
    At(&'a str),
    /// The record names no session.
    Unnamed,
    /// Every realm answered, and none lists it with an address.
    Unknown,
    /// No realm that answered lists it, and one didn't answer.
    Unread,
}

/// The address each session the realms list goes by, by its id, and the
/// realms whose answer couldn't be read.
struct Realms<'a> {
    by_id: BTreeMap<String, String>,
    unread: Vec<&'a str>,
}

impl<'a> Realms<'a> {
    /// From each realm's `sessions` answer beside its name.
    fn of(sessions: &'a [(String, String)]) -> Self {
        let mut realms = Self {
            by_id: BTreeMap::new(),
            unread: Vec::new(),
        };
        for (realm, answer) in sessions {
            let read: Value = serde_json::from_str(answer).unwrap_or_default();
            let Some(all) = read["Ok"]["Sessions"].as_array() else {
                realms.unread.push(realm.as_str());
                continue;
            };
            for session in all {
                let named = |key: &str| session[key].as_str().filter(|s| !s.is_empty());
                if let (Some(id), Some(address)) = (named("id"), named("address")) {
                    realms
                        .by_id
                        .entry(id.to_owned())
                        .or_insert_with(|| address.to_owned());
                }
            }
        }
        realms
    }

    fn cell(&self, run: &Run) -> Cell<'_> {
        match self.by_id.get(&run.session) {
            Some(address) => Cell::At(address),
            None if run.session.is_empty() => Cell::Unnamed,
            None if self.unread.is_empty() => Cell::Unknown,
            None => Cell::Unread,
        }
    }

    /// Who started `run`, as a line opens with it, and the address its
    /// line is laid to: its cell's, or `fallback`'s where it has none.
    fn who<'o>(&'o self, run: &Run, fallback: &'o str) -> (String, &'o str) {
        let id = shown(&run.session, ID_SHOWN);
        match self.cell(run) {
            Cell::At(address) => (address.to_owned(), address),
            Cell::Unnamed => ("a session the record doesn't name".to_owned(), fallback),
            Cell::Unknown => (format!("a session known by no address, {id},"), fallback),
            Cell::Unread => (
                format!("a session the hour couldn't look up, {id},"),
                fallback,
            ),
        }
    }

    /// What the realms that didn't answer left unsaid, where `runs`
    /// holds one whose session only they could have named: it is laid
    /// to no cell, and its line says the hour couldn't look it up.
    fn unlaid(&self, runs: &[&Run]) -> Option<String> {
        let unsure = runs
            .iter()
            .filter(|run| matches!(self.cell(run), Cell::Unread))
            .count();
        let silent = match self.unread.as_slice() {
            [] => return None,
            [one] => format!("the {one} realm's node didn't answer"),
            many => format!("the {} realms' nodes didn't answer", many.join(" and ")),
        };
        (unsure > 0).then(|| format!("{silent}, so {unsure} couldn't be laid to a cell"))
    }
}

/// The record's heavy runs that ended in the hour's count or the hour
/// before it, with what of it wouldn't read.
struct Record {
    runs: Vec<Run>,
    /// The runs that ended in the count whose length wouldn't read.
    torn: usize,
    /// Whether it holds lines and the last that reads at all is no
    /// outcome of the queue's, as where the record's shape has moved:
    /// what ran since then can't be told. Until 5 December only a
    /// record with no line of the queue's read so, and one whose newest
    /// lines had changed was judged at none (#8245's round, F3, F8, F19).
    strange: bool,
}

impl Record {
    fn of(text: &str, from: i64, to: i64) -> Self {
        let read: Vec<Line> = lines(text).map(|outcome| Line::of(&outcome)).collect();
        let strange = text.lines().any(|line| !line.trim().is_empty())
            && matches!(read.last(), None | Some(Line::Not));
        let torn = read
            .iter()
            .filter(|line| matches!(line, Line::Torn(ended) if *ended > from && *ended <= to))
            .count();
        let runs = read
            .into_iter()
            .filter_map(|line| match line {
                Line::Run(run) => Some(run),
                _ => None,
            })
            .filter(|run| run.ran >= HEAVY && run.ended > from - HOUR && run.ended <= to)
            .collect();
        Self {
            runs,
            torn,
            strange,
        }
    }
}

/// `at`, in seconds, as a line says a time of day in `zone`.
fn clock(at: i64, zone: &TimeZone) -> String {
    Timestamp::from_second(at).map_or_else(
        |_| "a time unread".to_owned(),
        |time| time.to_zoned(zone.clone()).strftime("%H:%M").to_string(),
    )
}

/// A line for each cell with a run in the count, `this`, and one in the
/// hour before it, `before`, laid to `fallback`. It says when the count
/// stopped, `to`, so the line of one hour is never the next's.
fn repeats(
    this: &[&Run],
    before: &[&Run],
    realms: &Realms,
    to: &str,
    fallback: &str,
) -> Vec<String> {
    let mut each: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (runs, counted) in [(this, true), (before, false)] {
        for run in runs {
            if let Cell::At(address) = realms.cell(run) {
                let (now, earlier) = each.entry(address).or_default();
                *(if counted { now } else { earlier }) += 1;
            }
        }
    }
    each.into_iter()
        .filter(|(_, (this, before))| *this > 0 && *before > 0)
        .map(|(address, (this, before))| {
            format!(
                "{address} started heavy runs here two hours running: {this} in the count to \
                 {to}, {before} in the hour before it · {fallback}"
            )
        })
        .collect()
}

/// A line for each session with runs left out of the count as sent
/// elsewhere, `away`, saying how many went by their sender's word and
/// how many are only believed gone, with the longest. Laid to no one:
/// it is there to show what was excused.
fn excused(away: &[&Run], realms: &Realms) -> Vec<String> {
    let mut each: BTreeMap<String, Vec<&Run>> = BTreeMap::new();
    for &run in away {
        each.entry(realms.who(run, "").0).or_default().push(run);
    }
    each.into_iter()
        .filter_map(|(who, runs)| {
            let longest = runs.iter().max_by_key(|run| run.ran)?;
            let believed = runs.iter().filter(|run| run.went == Went::Believed).count();
            let how = match (runs.len() - believed, believed) {
                (_, 0) => " by its sender's word".to_owned(),
                (0, _) => ", only believed to go, which may have run here".to_owned(),
                (said, _) => format!(
                    ", {said} by its sender's word and {believed} only believed to go, \
                     which may have run here"
                ),
            };
            Some(format!(
                "{who} had {} left out as sent elsewhere{how}; the longest {} for {} min",
                runs.len(),
                longest.step(),
                longest.minutes()
            ))
        })
        .collect()
}

/// What the measure says it counts.
const SAYS: &str = "heavy runs started on this machine that ended since the hour last counted \
                    them: runs of a minute or more in the queue's record, a World git run \
                    aside, which holds none still going or started outside it";

/// The measure for the hour that read the queue's `outcomes`, none where
/// its record couldn't be read, at `window`'s moment, and each realm's
/// `sessions` answer: the heavy runs that ended since the last judged
/// hour stopped counting, held to none, each laid to the cell that
/// started it and said with when it ended in `zone`, with the
/// orchestrator, `fallback`, told of a cell that also had one in the
/// hour before and of a run whose session is known by no address, or
/// that only a realm which didn't answer could have named. An hour is
/// unjudged, since none counted would read as none started, where the
/// record is unread or ends on a line that isn't the queue's; the next
/// then counts from where this one did. A run whose length won't read
/// is said and left uncounted, and an hour that counted none beside it
/// is unjudged too: at #8260's first head it read as none, within its
/// target (its round, F2, F17, F23).
#[must_use]
pub fn heavy(
    outcomes: Option<&str>,
    sessions: &[(String, String)],
    window: Window,
    zone: &TimeZone,
    fallback: &str,
) -> Counted {
    let measure = |notes: &[String], runs: usize, judged: bool, behind: Vec<String>| Measure {
        key: KEY.to_owned(),
        class: Class::Cells,
        says: if notes.is_empty() {
            SAYS.to_owned()
        } else {
            format!("{SAYS} ({})", notes.join("; "))
        },
        now: count(runs),
        target: judged.then_some(0.0),
        owner: fallback.to_owned(),
        behind,
    };
    let Some(outcomes) = outcomes else {
        return Counted {
            measure: measure(&["its record unread".to_owned()], 0, false, Vec::new()),
            through: window.starts().0,
        };
    };
    let (from, reach) = window.starts();
    let record = Record::of(outcomes, from, window.stops());
    let realms = Realms::of(sessions);
    let here = |run: &&Run| run.went == Went::Here;
    let (this, before): (Vec<&Run>, Vec<&Run>) =
        record.runs.iter().partition(|run| run.ended > from);
    let (this, away): (Vec<&Run>, Vec<&Run>) = this.into_iter().partition(here);
    let before: Vec<&Run> = before.into_iter().filter(here).collect();
    let mut notes: Vec<String> = reach.into_iter().map(str::to_owned).collect();
    if record.strange {
        notes.push(
            "its record ends on a line that doesn't read as the queue's, so none is judged".into(),
        );
    }
    let unsure = record.torn > 0 && this.is_empty();
    if record.torn > 0 {
        let so = if unsure {
            " and none else counted, so none is judged"
        } else {
            ""
        };
        notes.push(format!(
            "{} whose length wouldn't read left uncounted{so}",
            record.torn
        ));
    }
    let judged = !record.strange && !unsure;
    notes.extend(realms.unlaid(&this));
    if !away.is_empty() {
        notes.push(format!(
            "{} left out as sent elsewhere, listed by cell",
            away.len()
        ));
    }
    let mut behind: Vec<String> = this
        .iter()
        .map(|run| {
            let (who, owner) = realms.who(run, fallback);
            let (step, minutes) = (run.step(), run.minutes());
            let ended = clock(run.ended, zone);
            format!("{who} ran {step} for {minutes} min to {ended} · {owner}")
        })
        .collect();
    let stopped = clock(window.stops(), zone);
    behind.extend(repeats(&this, &before, &realms, &stopped, fallback));
    behind.extend(excused(&away, &realms));
    Counted {
        measure: measure(&notes, this.len(), judged, behind),
        through: if judged { window.stops() } else { from },
    }
}

#[cfg(test)]
mod tests;

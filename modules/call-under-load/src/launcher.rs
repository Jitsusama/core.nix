//! The launcher's openings, read from the shell's journal: over the last
//! hour, and while the test call ran set against the same span just
//! before it, so an hour says whether the call itself slows what Joel
//! opens. A call span whose openings are more than one and a half times
//! slower than the span before's is hurting him, and the hour says so once
//! each span holds enough openings to tell. Each opening writes two
//! lines, when it's on screen and when it can be used or was given up
//! on, and the hour's figures keep both: the second is the one his hands
//! feel, and ran to 241 ms on 5 December 2026 in openings on screen
//! within 57. The spans beside the call still set only the times on
//! screen against each other.

use crate::figures::percentile;
use serde::Serialize;
use serde_json::{Value, json};
use std::process::Command;

/// How many times slower than the span before's the call span's openings
/// may be before the call counts as hurting Joel.
pub const WORSE: f64 = 1.5;

/// The fewest openings each span needs before the two are set against
/// each other, so the median the verdict compares is never one opening's.
pub const FEWEST: usize = 3;

/// The longest a journal's reason, or a line of it, is kept, so one
/// line says it.
const SAID: usize = 200;

/// What a `not usable` line says where the launcher was shut first.
const SHUT: &str = ", closed first";

/// A stall this long, in ms, is no pick's closing: a line that ends on
/// one and can't say how late its opening was is counted apart.
const HUNG: f64 = 1000.0;

/// The most an opening may take until it can be used, in ms: from the
/// chord to the launcher taking his keys, as docs/design.md's Latency
/// Budgets hold it, and as cadence's axes and health hold the same line
/// of the shell's, so the one time has one bar (Y2YBTS, 5 December 2026).
/// The same number on a harsher count than cadence's day, which holds
/// its median to it: this is the hour's slowest, in an hour of under a
/// hundred openings. A least no more than this says nothing of an
/// opening the hour could hold against it.
pub const USABLE_WITHIN: f64 = 30.0;

/// What the launcher's line says, after its tag, of an opening on screen,
/// before its ms.
const PRESENTED: &str = "opening presented ";

/// The same of an opening that can be used: its list drawn and its keys
/// taken. What follows its ms changes with the launcher and isn't read.
const USABLE: &str = "opening usable ";

/// The same of an opening the launcher stopped watching before it could
/// tell it usable, its ms how long it had waited: one shut, one asked
/// again, or one given up on at 15 s.
const NOT_USABLE: &str = "opening not usable ";

/// Which of its lines a head opens.
#[derive(Clone, Copy)]
enum Head {
    OnScreen,
    Usable,
    Untold,
}

/// Each head the launcher's lines are read by, with what a line opening
/// with it says, so journalctl is asked for the heads that are read.
const HEADS: [(&str, Head); 3] = [
    (PRESENTED, Head::OnScreen),
    (USABLE, Head::Usable),
    (NOT_USABLE, Head::Untold),
];

/// How long the launcher's thread must stay calm before it tells an
/// opening usable, in ms: `calmFor` of modules/quickshell/Launcher.qml's
/// `feltPace`. An opening not told usable at a tick of its watch wasn't
/// calm this long before that tick.
const CALM: f64 = 100.0;

/// The longest between two ticks of the launcher's watch that aren't a
/// stall, in ms: `every` and `within` of the same `feltPace`. A tick
/// later than this forgets the calm before it.
const TICK: f64 = 33.0;

/// How long the launcher watches an opening that never calms before it
/// gives up on it, in ms: Launcher.qml's `feltGiveUp`.
const GIVES_UP: f64 = 15_000.0;

/// The tag the launcher's own lines open with in the shell's journal.
const TAG: &str = "launcher: ";

/// The longest an opening is counted as taking, in ms: four times what
/// the launcher gives up at. A time on screen or a wait saying longer
/// counts as this long and is said: a thread hung past a minute writes
/// both, and so does a clock stepped between the chord and its frame,
/// which neither line can tell from a hang, so neither is left out of
/// an hour whose slowest it may be. A usable time saying longer is said
/// and left untimed: the launcher gives up long before, so it writes
/// none.
pub const LONGEST: f64 = 4.0 * GIVES_UP;

/// The openings in one span: how many, their median and their p99 in ms.
/// The median is the middle two's mean on an even count, so half a span's
/// openings can't slow without moving it. A span a few minutes long holds
/// far under a hundred openings, so its p99 is its slowest, kept so one
/// slow opening still shows.
#[derive(Debug, PartialEq, Serialize)]
pub struct Span {
    pub opens: usize,
    pub p50: Option<f64>,
    pub p99: Option<f64>,
}

/// The call's span set against the same span just before it.
#[derive(Debug, PartialEq, Serialize)]
pub struct Beside {
    pub before: Span,
    pub during: Span,
    /// Whether the call span's median passed `WORSE` times the span
    /// before's, or null when either span had fewer than `FEWEST`
    /// openings, since then it can't be told. The medians, not the p99s,
    /// since at these counts a p99 is one opening, and one cold opening
    /// on either side would decide it. A reader gating on it refuses on
    /// null.
    pub worse: Option<bool>,
}

/// What the journal gave: each opening over the last hour, as (seconds
/// since the epoch, ms) until it was on screen; the ms until each could
/// be used; and why it wasn't read whole, when it wasn't.
#[derive(Default)]
pub struct Read {
    pub opens: Vec<(f64, f64)>,
    pub usable: Vec<f64>,
    /// Of each opening the launcher stopped watching before it could
    /// tell it usable, the least ms it could have been usable in, as
    /// its line allows (see `least`), and 0 where the line can't say,
    /// which tells nothing.
    pub untold: Vec<f64>,
    /// How many waits had a least past [`LONGEST`], each read as that.
    pub over: usize,
    /// How many usable times said one past [`LONGEST`], left untimed.
    pub usable_over: usize,
    /// How many times on screen said one past [`LONGEST`], each read as
    /// that.
    pub shown_over: usize,
    /// How many of the `untold` no more than [`USABLE_WITHIN`], which
    /// the hour holds nothing against, said a longest stall of [`HUNG`]
    /// or more: shut while its thread still hung, or asked again over
    /// one that did, so a slow opening no line can time. A stall that
    /// began a little past [`CALM`] leaves a least of some ms, as far
    /// under the bar as none, so it is counted by the bar and not by a
    /// least of nothing.
    pub hung: usize,
    /// How many lines of an opening not told usable didn't read past
    /// their wait as the launcher writes one, and so could say no least:
    /// a line reworded there reads as this, never as a quick pick.
    pub unshaped: usize,
    /// The first of those, cut to one short line, so what moved shows.
    pub first_unshaped: Option<String>,
    /// How many lines journalctl gave that didn't read as the launcher's
    /// own, beside those that did.
    pub passed_over: usize,
    /// How many it gave where none read as the launcher's own and it
    /// gave no reason of its own, which `unread` then says.
    pub none_own: usize,
    /// The first line it gave that didn't read as the launcher's own,
    /// cut to one short line.
    pub first_passed: Option<String>,
    pub unread: Option<String>,
}

impl Read {
    /// How many of the lines journalctl gave the hour could take no
    /// time from, though each was given as an opening's: those not the
    /// launcher's own, those not reading past their wait, a usable time
    /// no opening takes, and those ending on a stall too long to be a
    /// pick's with nothing to say how late. A quick pick's closing and
    /// a second ask tell nothing on purpose, and aren't among them.
    #[must_use]
    pub fn untimed(&self) -> usize {
        self.passed_over + self.none_own + self.unshaped + self.usable_over + self.hung
    }

    /// Counts what one of the launcher's lines `said` of an opening at
    /// `at` s, its `text` kept where it is the first not to read past
    /// its wait.
    fn take(&mut self, at: f64, said: Said, text: &str) {
        match said {
            Said::OnScreen(ms) => {
                self.shown_over += usize::from(ms > LONGEST);
                self.opens.push((at, ms.min(LONGEST)));
            }
            Said::Usable(ms) if ms <= LONGEST => self.usable.push(ms),
            Said::Usable(_) => self.usable_over += 1,
            Said::Untold(waited, ended) => match (least(waited, ended), ended.stall) {
                (Some(floor), stall) => {
                    self.over += usize::from(floor > LONGEST);
                    self.hung += usize::from(floor <= USABLE_WITHIN && stall.is_some_and(hung));
                    self.untold.push(floor.min(LONGEST));
                }
                // Its words past the wait aren't the launcher's, so it
                // is no line that tells nothing: it wasn't read.
                (None, None) => {
                    self.unshaped += 1;
                    self.first_unshaped.get_or_insert_with(|| cut(text));
                }
                (None, Some(stall)) => {
                    self.hung += usize::from(hung(stall));
                    self.untold.push(0.0);
                }
            },
        }
    }
}

/// Whether a line's longest `stall`, with where it began, ran [`HUNG`]
/// ms or more.
fn hung((stall, _): (f64, Option<f64>)) -> bool {
    stall >= HUNG
}

/// A journal line's `text` cut to [`SAID`] characters, with nothing in
/// it that would start a line or move a terminal's cursor.
fn cut(text: &str) -> String {
    let plain = |c: char| if c.is_control() { ' ' } else { c };
    text.chars().take(SAID).map(plain).collect()
}

/// What one of the launcher's lines says of an opening.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Said {
    OnScreen(f64),
    Usable(f64),
    /// Not told usable when its watch ended, this many ms in, and how
    /// its line says that came.
    Untold(f64, Ended),
}

/// What a `not usable` line says past its wait.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ended {
    /// The longest its thread went between two ticks of the watch, in
    /// ms, and how far in that began where the line says, both as the
    /// line gives them straight after its wait; none where it doesn't.
    stall: Option<(f64, Option<f64>)>,
    /// Whether the line says the launcher was shut first.
    shut: bool,
}

/// The least ms an opening not told usable `waited` ms in could have
/// been usable in, from how its line says it `ended`; none where the
/// line can't say. The launcher writes the line in one of three ways
/// (Launcher.qml's `feltTicked` and `feltBegin`), and what the wait
/// holds differs with each:
///
/// - Given up on, at a tick of its own watch past [`GIVES_UP`] with the
///   launcher still up: it hadn't been calm [`CALM`] ms at that tick,
///   and nothing but the opening held its thread. The line rounds its
///   wait, so one saying [`GIVES_UP`] to the ms is a give-up too.
/// - Shut first, seen at the next tick, which comes after the closing's
///   and the pick's own work on the same thread: a pick 125 ms into an
///   opening calm from 30 writes a wait past 200. So the wait's last
///   stretch may be his, not the opening's. The tick before it found
///   the opening not yet calm [`CALM`] ms, and that stretch is no
///   longer than the line's longest stall, so it wasn't usable before
///   the wait less that stall and [`CALM`]. Where the longest stall
///   ended a tick or more before the line, it was the opening's own,
///   and the opening wasn't usable before it ended. Two things the
///   line doesn't say stay in that floor. A row that acts at once runs
///   his pick with the launcher still up and shuts it a frame later,
///   so his own work can span two gaps. Where its closing is the
///   longer, only that is taken off, and his pick's run counts as the
///   opening's: some tens of ms. Where its run is the longer, the
///   stall is the run's and ends more than a tick before the line, so
///   it reads as the opening's own and the floor is where the run
///   ended: the opening counts as late by his pick's time and its
///   whole run, however calm it was. The line doesn't say when he
///   picked, so neither can be told from an opening's own stall. And
///   a close pressed while the thread still hangs ends its stall at
///   the line, as a pick's closing does, and stays untimed, counted
///   apart where the stall ran [`HUNG`] ms or more.
/// - Asked again with the launcher still up, written as the next
///   opening draws, off any tick and after that opening's own work,
///   which the line doesn't measure: it can't say.
///
/// A floor is never more than the line's wait, however it is read.
fn least(waited: f64, ended: Ended) -> Option<f64> {
    if !ended.shut {
        return (waited >= GIVES_UP).then_some(waited - CALM);
    }
    let (stall, at) = ended.stall?;
    let before_last = (waited - stall.max(TICK) - CALM).max(0.0);
    let its_own = at
        .map(|at| at + stall)
        .filter(|ends| stall > TICK && *ends < waited - TICK);
    Some(its_own.map_or(before_last, |ends| ends.max(before_last)))
}

/// Each opening over the last hour, from the lines the launcher writes to
/// the shell's journal as it's on screen and as it can be used, in one
/// read, so both are of the same hour. Read from the shell's unit, as
/// cadence reads it. Not `--quiet`, which keeps journalctl from saying it
/// found no journal files at all (systemd 262, 22 Nov 2026). short-unix
/// writes the shell's lines without their colours, as `-o cat` doesn't:
/// 250 of 253 lines over three days read as openings, none as blob data.
pub fn read() -> Read {
    let out = Command::new("journalctl")
        .args(["--user", "-u", "quickshell", "--since", "-1h"])
        .args(["--no-pager", "-o", "short-unix"])
        .args(["--grep", &sought()])
        .output();
    match out {
        Ok(out) => from(
            out.status.code(),
            &String::from_utf8_lossy(&out.stdout),
            &String::from_utf8_lossy(&out.stderr),
        ),
        Err(error) => Read {
            unread: Some(format!("journalctl couldn't start: {error}")),
            ..Read::default()
        },
    }
}

/// What journalctl is asked to match: the launcher's tag and then any of
/// the [`HEADS`] that [`said`] reads, made from them so the two can't
/// part.
fn sought() -> String {
    let heads: Vec<&str> = HEADS.iter().map(|(head, _)| *head).collect();
    format!("{TAG}({})", heads.join("|"))
}

/// What journalctl's answer gave: the openings on stdout, kept even when
/// the journal wasn't read whole, beside why it wasn't. Lines given of
/// which none reads as an opening are said, where journalctl gave no
/// reason of its own: it matched an opening's words in each, so either
/// the shell's words before the launcher's tag have moved, or another
/// part of the shell logged those words in an hour he never opened it.
pub(crate) fn from(code: Option<i32>, stdout: &str, stderr: &str) -> Read {
    let mut read = Read {
        unread: answered(code, stderr).err(),
        ..Read::default()
    };
    let (mut given, mut took) = (0_usize, 0_usize);
    for (at, text) in stdout.lines().filter_map(stamped) {
        given += 1;
        if let Some(one) = said(text) {
            took += 1;
            read.take(at, one, text);
        } else {
            read.first_passed.get_or_insert_with(|| cut(text));
        }
    }
    if took == 0 && given > 0 && read.unread.is_none() {
        let lines = if given == 1 { "line" } else { "lines" };
        read.unread = Some(format!(
            "journalctl gave {given} {lines} holding an opening's words, and none read as \
             the launcher's own"
        ));
        read.none_own = given;
    } else {
        read.passed_over = given - took;
    }
    read
}

/// The seconds a line of journalctl's short-unix opens with, and the
/// shell's message after them; none where a line opens otherwise, as a
/// message's own later line does.
fn stamped(line: &str) -> Option<(f64, &str)> {
    let (at, text) = line.split_once(' ')?;
    Some((at.parse().ok()?, text))
}

/// Whether journalctl read the journal whole, from how it ended and what
/// it said on stderr. A grep that matches nothing exits 1 and says so on
/// stdout alone (systemd 262, 22 Nov 2026); anything on stderr, no journal
/// files or a file it skipped among them, means some of the hour may be
/// missing. A skipped file is named each hour until it's removed.
fn answered(code: Option<i32>, said: &str) -> Result<(), String> {
    let first = said.trim().lines().next().unwrap_or("");
    let first: String = first.chars().take(SAID).collect();
    match code {
        Some(0 | 1) if first.is_empty() => Ok(()),
        Some(code) if first.is_empty() => Err(format!("journalctl ended with code {code}")),
        Some(code) => Err(format!("journalctl ended with code {code}: {first}")),
        None => Err("journalctl was ended by a signal".to_string()),
    }
}

/// What a journal line's `text`, past its seconds, says of an opening,
/// if it is the launcher's own line of one: `launcher: opening presented
/// N ms ...`, `... usable N ms ...` or `... not usable N ms ...`. The
/// number must be followed by `ms`, so a line cut off partway is no
/// opening, and must be a time: a number, and none below nothing.
fn said(text: &str) -> Option<Said> {
    let line = own(text)?;
    HEADS.iter().find_map(|&(head, says)| {
        let (ms, past) = ms_then(line.strip_prefix(head)?)?;
        (past.is_empty() || past.starts_with(' ')).then(|| match says {
            Head::OnScreen => Said::OnScreen(ms),
            Head::Usable => Said::Usable(ms),
            Head::Untold => Said::Untold(ms, ended(past)),
        })
    })
}

/// The time `text` opens with, `N ms`, and what follows it; none where
/// it opens otherwise, or with a number that is no time.
fn ms_then(text: &str) -> Option<(f64, &str)> {
    let (ms, past) = text.split_once(" ms")?;
    let ms: f64 = ms.parse().ok()?;
    (ms.is_finite() && ms >= 0.0).then_some((ms, past))
}

/// How a `not usable` line says its watch ended, from what follows its
/// wait: `from the chord` or `the ask`, then `, its longest stall S ms`
/// and, where there was one, `, X ms in: ` before the names of what ran
/// in it. The stall is read only there, straight after the wait and
/// before any name, so no name the line carries can change it, and
/// only where the line goes on from it as the launcher writes one
/// (see `began`). The line says it was shut where `, closed first`
/// ends it, or comes straight before the `;` that the collector's and
/// the thread's words open with, as the launcher writes it: a name
/// holding those words says nothing, however often, short of one
/// holding that mark after them too.
fn ended(past: &str) -> Ended {
    let stall = past
        .split_once(", its longest stall ")
        .filter(|(from, _)| [" from the chord", " from the ask"].contains(from))
        .and_then(|(_, stall)| ms_then(stall))
        .and_then(|(stall, past)| began(stall, past));
    let shut = past.ends_with(SHUT) || past.contains(&format!("{SHUT};"));
    Ended { stall, shut }
}

/// A line's longest `stall` with how far in it began, from what the
/// line says `past` the stall's ms: `, X ms in: ` and the names of what
/// ran in it, or, for a stall the launcher names nothing in, the line's
/// end, its `, closed first` or the `;` its closing words open with.
/// None where it goes on otherwise: the launcher's words there have
/// changed, and a stall read without where it began would count a slow
/// opening he shut as a quick pick.
fn began(stall: f64, past: &str) -> Option<(f64, Option<f64>)> {
    if past.is_empty() || past.starts_with(SHUT) || past.starts_with(';') {
        return Some((stall, None));
    }
    let (at, past) = ms_then(past.strip_prefix(", ")?)?;
    past.starts_with(" in: ").then_some((stall, Some(at)))
}

/// The launcher's own words in a journal line's `text`: what follows its
/// tag where the tag opens the message, after the unit's name and pid
/// and the level Qt writes before a QML line. Another part of the shell
/// that logs text from outside, a folder's name or a program's last
/// line, can so hold the launcher's tag and an opening's words without
/// their being read as one, within a line. Text from outside holding a
/// line break starts a journal line of its own, which reads here as the
/// launcher's wherever it opens with the tag: only its writer can keep
/// that out.
fn own(text: &str) -> Option<&str> {
    let message = text.split_once("]: ")?.1.trim_start();
    let message = message
        .split_once(" qml: ")
        .filter(|(level, _)| !level.is_empty() && level.chars().all(|c| c.is_ascii_uppercase()))
        .map_or(message, |(_, rest)| rest);
    message.strip_prefix(TAG)
}

/// The median of `took`: its middle one, or the mean of its middle two.
fn median(took: &[f64]) -> Option<f64> {
    let mut sorted = took.to_vec();
    sorted.sort_by(f64::total_cmp);
    let half = sorted.len() / 2;
    match sorted.len() {
        0 => None,
        n if n % 2 == 1 => Some(sorted[half]),
        _ => Some(f64::midpoint(sorted[half - 1], sorted[half])),
    }
}

/// The openings from `started` to `ended`, both seconds since the epoch,
/// against those in the same length of time just before `started`. Ends
/// given the wrong way round make both spans empty, which reads as can't
/// tell, never as fine.
pub fn beside(opens: &[(f64, f64)], started: u64, ended: u64) -> Beside {
    let (from, to) = (seconds(started), seconds(ended));
    let span = |within: &dyn Fn(f64) -> bool| {
        let took: Vec<f64> = opens
            .iter()
            .filter(|(at, _)| within(*at))
            .map(|(_, ms)| *ms)
            .collect();
        Span {
            opens: took.len(),
            p50: median(&took),
            p99: percentile(&took, 99),
        }
    };
    let before = span(&|at| at >= from - (to - from) && at < from);
    let during = span(&|at| at >= from && at <= to);
    let worse = match (before.p50, during.p50) {
        (Some(b), Some(d)) if before.opens >= FEWEST && during.opens >= FEWEST => {
            Some(d > WORSE * b)
        }
        _ => None,
    };
    Beside {
        before,
        during,
        worse,
    }
}

/// The spans as the run keeps them. A journal not read whole keeps what
/// it gave, but says why and can't tell, so nothing gating on the spans
/// takes part of an hour for the whole of it.
pub fn written(read: &Read, started: u64, ended: u64) -> Value {
    let mut kept = json!(beside(&read.opens, started, ended));
    if let Some(why) = &read.unread {
        kept["worse"] = Value::Null;
        kept["unread"] = json!(why);
    }
    kept
}

/// Seconds since the epoch as a float, which holds them exactly until 2106.
fn seconds(at: u64) -> f64 {
    f64::from(u32::try_from(at).unwrap_or(u32::MAX))
}

#[cfg(test)]
#[path = "launcher_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "launcher_spans_tests.rs"]
mod spans_tests;

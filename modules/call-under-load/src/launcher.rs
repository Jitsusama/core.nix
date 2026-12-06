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

/// What opens the part of a `not usable` line that says what its watch
/// knows, by each of the three things it may say first, after the `;`
/// that sets it off: the earliest the opening could have been usable,
/// when he picked, and that another opening was asked over it.
const KNOWN: [&str; 3] = ["; not usable before ", "; picked ", "; asked again"];

/// A second, in ms: a line that says no time past the bar is counted
/// apart where it was written this long in. A second in and never told
/// usable, it was no quick pick's, though the hour can give it no time.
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
    /// its line says (`not usable before N ms`), and 0 where the line
    /// says none, which tells nothing.
    pub untold: Vec<f64>,
    /// How many waits had a least past [`LONGEST`], each read as that.
    pub over: usize,
    /// How many usable times said one past [`LONGEST`], left untimed.
    pub usable_over: usize,
    /// How many times on screen said one past [`LONGEST`], each read as
    /// that.
    pub shown_over: usize,
    /// How many of the `untold` were written [`HUNG`] or more in by a
    /// line that says no least past the bar: none at all, or one on or
    /// under [`USABLE_WITHIN`]. The launcher keeps a least only up to
    /// the first thing he did, and says the thread's work after it may
    /// be his; a second on, never calm, it may as well be the opening's
    /// own, as a give-up with his first key early is. So it is counted,
    /// with no time, rather than passed as on the bar.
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
    /// no opening takes, and those a second long that say no time past
    /// the bar. A quick pick's closing and a quick second ask tell
    /// nothing on purpose, and aren't among them.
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
            // Its words past the wait aren't the launcher's, so it is
            // no line that tells nothing: it wasn't read.
            Said::Untold(_, Ended::Reworded) => {
                self.unshaped += 1;
                self.first_unshaped.get_or_insert_with(|| cut(text));
            }
            // A least is never more than the line's wait. One on or
            // under the bar gives the hour nothing to hold, so the
            // line is counted by how long in it was written.
            Said::Untold(waited, Ended::Before(before)) => {
                let least = before.min(waited);
                self.over += usize::from(least > LONGEST);
                self.hung += usize::from(least <= USABLE_WITHIN && waited >= HUNG);
                self.untold.push(least.min(LONGEST));
            }
            // Its line says no time, so it is counted the same way.
            Said::Untold(waited, Ended::Unbounded) => {
                self.hung += usize::from(waited >= HUNG);
                self.untold.push(0.0);
            }
        }
    }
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
    /// Not told usable when its watch ended, this many ms in, and what
    /// its line says past that.
    Untold(f64, Ended),
}

/// What a `not usable` line says past its wait.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Ended {
    /// The earliest the opening could have been usable, in ms, as the
    /// line says it: `not usable before N ms`. The launcher's watch
    /// keeps it as the last tick of the opening's own found it, up to
    /// the first thing he did, so his pick's work and its closing are
    /// no part of it, and a close pressed while the thread still hung
    /// is as late as the hang (modules/quickshell/launcher/Felt.js).
    Before(f64),
    /// No such time said, by a line that names no stall: as the
    /// launcher writes one whose watch counted no tick.
    Unbounded,
    /// It reads past its wait as no line of the launcher's.
    Reworded,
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

/// What a `not usable` line says of its watch, from what follows its
/// wait, as modules/quickshell/launcher/Felt.js's `said` writes it:
/// `from the chord` or `the ask`, then `, its longest stall S ms` and,
/// where there was one, `, X ms in: ` before the names of what ran in
/// it; `, closed first` where it was shut; then, after a `;`, what the
/// watch knows (see `known`); and last the collector's and the
/// thread's words, each after a `;` of its own. The stall is looked
/// for only straight after the wait and before any name, so no name
/// the line carries can stand for it, and the line must go on from it
/// as the launcher writes one (see `began`); how long it ran isn't
/// kept. Reworded where it reads otherwise up to there or in what the
/// watch knows: the launcher's words have changed, and a line read in
/// part would pass a slow opening as one that tells nothing. Reworded
/// too where it names what ran in its stall and says no time: the
/// launcher names a stall only once its watch counted a tick, and that
/// tick gives the line its time, so such a line is an older launcher's
/// or one whose time is said in other words, and passed as telling
/// nothing it would hide an opening that was late.
fn ended(past: &str) -> Ended {
    let shaped = || {
        let (from, stall) = past.split_once(", its longest stall ").ok_or(())?;
        let (_, past) = ms_then(stall).ok_or(())?;
        let whence = [" from the chord", " from the ask"].contains(&from);
        let named = began(past).filter(|_| whence).ok_or(())?;
        match known(past)? {
            None if named => Err(()),
            before => Ok(before),
        }
    };
    match shaped() {
        Ok(Some(before)) => Ended::Before(before),
        Ok(None) => Ended::Unbounded,
        Err(()) => Ended::Reworded,
    }
}

/// Whether a line that goes on `past` its longest stall's ms as the
/// launcher writes one names what ran in the stall: `, X ms in: ` and
/// the names, or, for a stall the launcher names nothing in, the line's
/// end, its `, closed first` or the `;` its later words open with. None
/// where it goes on as neither.
fn began(past: &str) -> Option<bool> {
    if past.is_empty() || past.starts_with(SHUT) || past.starts_with(';') {
        return Some(false);
    }
    let (_, past) = ms_then(past.strip_prefix(", ")?)?;
    past.starts_with(" in: ").then_some(true)
}

/// The earliest an opening could have been usable, in ms, as the part
/// of its line `past` its stall that says what the watch knows gives
/// it: `; not usable before N ms, picked P ms in, asked again`, each of
/// the three only where known, the first there after the `;` and the
/// rest after a comma, in that order, then the line's end or the `;`
/// of its closing words. None where the part is left out or says no
/// such time, and an error where it reads otherwise. A stall's names
/// come before it and are written as they are, so the part is taken
/// from the last place one of its three openings stands: a name
/// holding one is followed by the line's own, since a stall is named
/// only once a tick was counted and that tick gives the line its time
/// (`ended` refuses a line that names a stall and has none).
/// When he picked is read past and not kept: it is said for a step in
/// or an ask as for a run, so it tells nothing of whose work followed,
/// and the time before it is the launcher's own bound. A part whose
/// opening words have changed reads as the line's closing words, which
/// are the collector's and the thread's to word, and so as no time:
/// that passes only a line naming no stall.
fn known(past: &str) -> Result<Option<f64>, ()> {
    let Some(at) = KNOWN.iter().filter_map(|opens| past.rfind(opens)).max() else {
        return Ok(None);
    };
    let watch = past.get(at + "; ".len()..).ok_or(())?;
    let watch = watch.split_once(';').map_or(watch, |(knows, _)| knows);
    let mut says = watch.split(", ").peekable();
    let mut before = None;
    if let Some(bound) = says
        .peek()
        .copied()
        .and_then(|s| s.strip_prefix("not usable before "))
    {
        before = Some(ms_alone(bound, "").ok_or(())?);
        says.next();
    }
    if let Some(pick) = says.peek().copied().and_then(|s| s.strip_prefix("picked ")) {
        ms_alone(pick, " in").ok_or(())?;
        says.next();
    }
    says.next_if_eq(&"asked again");
    says.next().map_or(Ok(before), |_| Err(()))
}

/// The time `text` is, `N ms` and then `ends` alone; none where it is
/// anything else.
fn ms_alone(text: &str, ends: &str) -> Option<f64> {
    let (ms, past) = ms_then(text)?;
    (past == ends).then_some(ms)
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

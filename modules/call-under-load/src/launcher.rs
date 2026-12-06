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

/// The longest a journal's reason is kept, so one line says it.
const SAID: usize = 200;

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

/// Each head the launcher's lines are read by, with what a line opening
/// with it says, so journalctl is asked for the heads that are read.
const HEADS: [(&str, fn(f64) -> Said); 3] = [
    (PRESENTED, Said::OnScreen),
    (USABLE, Said::Usable),
    (NOT_USABLE, Said::Untold),
];

/// How long the launcher takes to tell an opening usable once it is, in
/// ms: the 100 its thread must stay calm, one tick of its watch and how
/// late that tick may come (`calmFor`, `every` and `within` of
/// modules/quickshell/Launcher.qml's `feltPace`). An opening not told
/// usable N ms in couldn't have been before N less this, whatever ended
/// its watch: a calm begun earlier would have been told by then.
pub const TELLS_IN: f64 = 133.0;

/// The tag the launcher's own lines open with in the shell's journal.
const TAG: &str = "launcher: ";

/// The longest an opening is counted as taking, in ms: four times the
/// 15 s the launcher gives up at. A time on screen past it is no
/// opening's; a line of when it could be used saying longer, as a thread
/// hung past a minute writes, counts as this long and is said.
pub const LONGEST: f64 = 60_000.0;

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
    /// tell it usable, the least ms it could have been usable in: what
    /// it had waited less [`TELLS_IN`], and 0 where it had waited no
    /// longer than that, which tells nothing.
    pub untold: Vec<f64>,
    /// How many lines of when one could be used said a time past
    /// [`LONGEST`], each counted as that.
    pub over: usize,
    pub unread: Option<String>,
}

/// What one of the launcher's lines says of an opening.
#[derive(Debug, PartialEq)]
enum Said {
    OnScreen(f64),
    Usable(f64),
    /// Not told usable when its watch ended, this many ms in.
    Untold(f64),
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
/// which none reads as an opening say so as a journal not read whole:
/// journalctl matched them, so the shell's words before the launcher's
/// tag have moved, and the hour isn't one he never opened it in.
fn from(code: Option<i32>, stdout: &str, stderr: &str) -> Read {
    let mut read = Read {
        unread: answered(code, stderr).err(),
        ..Read::default()
    };
    let said = timed(stdout);
    let given = stdout
        .lines()
        .filter(|line| stamped(line).is_some())
        .count();
    if said.is_empty() && given > 0 && read.unread.is_none() {
        read.unread = Some(format!(
            "journalctl gave {given} lines and none read as an opening"
        ));
    }
    for (at, one) in said {
        match one {
            Said::OnScreen(ms) if ms <= LONGEST => read.opens.push((at, ms)),
            Said::OnScreen(_) => {}
            Said::Usable(ms) => read.usable.push(ms.min(LONGEST)),
            Said::Untold(ms) => read.untold.push((ms.min(LONGEST) - TELLS_IN).max(0.0)),
        }
        if matches!(one, Said::Usable(ms) | Said::Untold(ms) if ms > LONGEST) {
            read.over += 1;
        }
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

/// What the launcher said of its openings in `lines`, as journalctl's
/// short-unix writes them, each a line's seconds then the shell's
/// message. A line not starting with its seconds, a message's own later
/// line, is no opening.
fn timed(lines: &str) -> Vec<(f64, Said)> {
    lines
        .lines()
        .filter_map(|line| {
            let (at, text) = stamped(line)?;
            Some((at, said(text)?))
        })
        .collect()
}

/// What a journal line's `text`, past its seconds, says of an opening,
/// if it is the launcher's own line of one: `launcher: opening presented
/// N ms ...`, `... usable N ms ...` or `... not usable N ms ...`. The
/// number must be followed by `ms`, so a line cut off partway is no
/// opening, and must be a time: a number, and none below nothing.
fn said(text: &str) -> Option<Said> {
    let line = own(text)?;
    HEADS.iter().find_map(|&(head, says)| {
        let mut words = line.strip_prefix(head)?.split(' ');
        let ms: f64 = words.next()?.parse().ok()?;
        (words.next() == Some("ms") && ms.is_finite() && ms >= 0.0).then(|| says(ms))
    })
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
mod tests {
    use super::*;

    /// Openings at `at` s, each taking its ms.
    fn opened(at: &[f64], ms: f64) -> Vec<(f64, f64)> {
        at.iter().map(|at| (*at, ms)).collect()
    }

    #[test]
    fn openings_are_read_with_their_times_from_short_unix_lines() {
        let lines = "1795303690.981234 laptop quickshell[2101]: \
                     INFO qml: launcher: opening presented 41 ms after the chord\n\
                     -- No entries --\n\
                     1795303700.5 laptop quickshell[2101]: launcher: opening presented 7 ms\n\
                     1795303701.0 laptop quickshell[2101]: launcher: opening presented late\n\
                     1795303701.1 laptop quickshell[2101]: launcher: opening presented 4\n\
                     1795303701.2 laptop quickshell[2101]: launcher: opening presented inf ms\n\
                     1795303701.3 laptop quickshell[2101]: launcher: opening presented -5 ms\n\
                     1795303701.4 laptop quickshell[2101]: launcher: opening presented NaN ms\n\
                     \x20 1795303702.0 launcher: opening presented 900 ms\n\
                     1795303703.0 laptop quickshell[2101]: launcher: asked from outside to show \
                     the network x launcher: opening presented 900 ms\n";
        assert_eq!(
            timed(lines),
            [
                (1_795_303_690.981_234, Said::OnScreen(41.0)),
                (1_795_303_700.5, Said::OnScreen(7.0))
            ],
            "a later line of a message, a line cut off, a time no opening takes, or the \
             phrase in text from elsewhere, is no opening"
        );
    }

    #[test]
    fn only_the_launcher_s_own_line_is_an_opening() {
        // Another part of the shell logs a folder's name as it was handed
        // it, and a number no opening takes passes for none either.
        let lines = "1.0 main quickshell[1]:   INFO qml: sessions: x not reopened, since its \
                     folder, /a/launcher: opening usable 900 ms /b, is gone\n\
                     2.0 main quickshell[1]:   INFO qml: sessions: x, its folder, /a qml: \
                     launcher: opening usable 900 ms /b, is gone\n\
                     3.0 main quickshell[1]:   WARN qml: launcher: opening usable 80 ms\n\
                     4.0 main quickshell[1]: launcher: opening usable inf ms\n\
                     5.0 main quickshell[1]: launcher: opening not usable -1 ms\n\
                     6.0 main launcher: opening usable 70 ms\n\
                     7.0 main quickshell[1]: sessions: x, its folder, /a qml: launcher: \
                     opening usable 900 ms /b, is gone\n";
        assert_eq!(
            timed(lines),
            [(3.0, Said::Usable(80.0))],
            "words another part of the shell logged, with a level of its own before \
             them or none, a line with no unit's tag, or a number that is no time, was \
             read as the launcher's opening"
        );
    }

    #[test]
    fn a_time_past_any_opening_s_counts_as_the_longest_and_is_said() {
        // A thread hung past a minute says its give-up, or that it could
        // be used at last, with a number over the bound: the hour's worst,
        // which mustn't be the one left out. A time on screen that long
        // is no opening's.
        let stdout = "1.0 main quickshell[1]: launcher: opening usable 60000 ms\n\
                      2.0 main quickshell[1]: launcher: opening usable 60001 ms\n\
                      3.0 main quickshell[1]: launcher: opening not usable 91000 ms\n\
                      4.0 main quickshell[1]: launcher: opening usable 1e300 ms\n\
                      5.0 main quickshell[1]: launcher: opening presented 60001 ms\n";
        let read = from(Some(0), stdout, "");
        assert_eq!(
            (read.usable, read.untold, read.over),
            (
                vec![60_000.0, LONGEST, LONGEST],
                vec![LONGEST - TELLS_IN],
                3
            ),
            "a time at the bound wasn't taken as said, or one past it wasn't counted as \
             the bound and said"
        );
        assert!(
            read.opens.is_empty() && read.unread.is_none(),
            "a time on screen past any opening's was read as one: {:?}",
            read.opens
        );
    }

    #[test]
    fn lines_given_of_which_none_reads_say_the_journal_wasn_t_read() {
        // journalctl matched them, so the shell's words before the tag
        // moved: both figures would go dark as an hour he never opened it.
        let moved = "1.0 main quickshell[1]: [info] qml.js: launcher: opening usable 80 ms\n\
                     2.0 main quickshell[1]: [info] qml.js: launcher: opening presented 9 ms\n";
        assert_eq!(
            from(Some(0), moved, "").unread.as_deref(),
            Some("journalctl gave 2 lines and none read as an opening"),
            "lines journalctl matched and the reader took none of read as an idle hour"
        );
        let idle = from(Some(1), "-- No entries --\n", "");
        assert_eq!(
            (idle.unread, idle.opens.len()),
            (None, 0),
            "an hour with no line of an opening read as a journal not read"
        );
        let some = format!("{moved}3.0 main quickshell[1]: launcher: opening usable 80 ms\n");
        assert_eq!(
            from(Some(0), &some, "").unread,
            None,
            "a line read beside others that aren't openings read as a journal not read"
        );
    }

    #[test]
    fn journalctl_is_asked_for_each_line_an_opening_is_read_from() {
        // No test runs journalctl, so its pattern is held to the reader:
        // each line read as an opening holds the tag and one of the
        // pattern's heads, and the pattern has no head nothing reads.
        let sought = sought();
        let heads: Vec<&str> = sought
            .strip_prefix("launcher: (")
            .and_then(|rest| rest.strip_suffix(')'))
            .expect("the tag, then the heads in one group")
            .split('|')
            .collect();
        assert_eq!(heads.len(), 3, "{sought}");
        for head in heads {
            let line = format!("1.0 main quickshell[1]: launcher: {head}12 ms from x");
            assert_eq!(
                timed(&line).len(),
                1,
                "journalctl is asked for `{head}`, which nothing reads as an opening"
            );
        }
    }

    #[test]
    fn a_journal_read_in_part_keeps_its_openings_beside_why() {
        let stdout = "1000.0 laptop quickshell[1]: launcher: opening presented 41 ms\n\
                      1001.0 laptop quickshell[1]: launcher: opening presented 7 ms\n";
        let read = from(
            Some(0),
            stdout,
            "Journal file x.journal~ is truncated, ignoring file.\n",
        );
        assert_eq!(read.opens, [(1000.0, 41.0), (1001.0, 7.0)]);
        assert!(
            read.unread
                .as_deref()
                .is_some_and(|why| why.contains("truncated")),
            "the skipped file is said: {:?}",
            read.unread
        );
        let whole = from(Some(0), stdout, "");
        assert_eq!((whole.opens.len(), whole.unread), (2, None));
    }

    #[test]
    fn each_opening_s_time_until_it_could_be_used_is_read_beside_its_time_on_screen() {
        // The first two as the shell's journal held an opening's lines on
        // 5 December 2026, the second's cut short past its colon.
        let stdout = "1796512362.1 main quickshell-hands-over[799048]:   INFO qml: launcher: \
                      opening presented 32 ms from the chord; 2 frames at 120 Hz from its \
                      swap to the screen (swapped 516943817.5, shown 516943834.1 monotonic \
                      ms)\n\
                      1796512362.3 main quickshell-hands-over[799048]:   INFO qml: launcher: \
                      opening usable 241 ms from the chord, its longest stall 82 ms, 160 ms \
                      in: keeping a line from notices 59, joining 3; its thread ran 62 ms\n\
                      1796512604.2 main quickshell-hands-over[799048]: launcher: opening \
                      presented 28 ms from the ask\n\
                      1796512604.4 main quickshell-hands-over[799048]: launcher: opening \
                      usable 190 ms from the ask, its longest stall 48 ms, 142 ms in: x\n\
                      1796512700.0 main quickshell-hands-over[799048]: launcher: opening \
                      usable soon\n\
                      1796512701.0 main quickshell-hands-over[799048]: launcher: opening \
                      closed before it was timed, though niri presented it\n";
        let read = from(Some(0), stdout, "");
        assert_eq!(
            read.opens,
            [(1_796_512_362.1, 32.0), (1_796_512_604.2, 28.0)],
            "a usable line, or one closed untimed, was read as a time on screen"
        );
        assert_eq!(
            (read.usable, read.untold.len(), read.over),
            (vec![241.0, 190.0], 0, 0),
            "a usable time wasn't read from its line's head, from the chord or the ask, or \
             a line saying no time, or a presented one, was"
        );
    }

    #[test]
    fn an_opening_never_told_usable_is_at_least_its_wait_less_the_telling() {
        // The launcher's other line for an opening, as it writes it when
        // its thread never calmed in 15 s, when he shut it first, after
        // seconds of a stall or with a pick 61 ms in, and when another
        // opening was asked over it. Whatever ended its watch, it wasn't
        // usable 133 ms before, or the launcher would have said so.
        let stdout = "1.0 main quickshell[1]:   INFO qml: launcher: opening usable 80 ms from \
                      the chord, its longest stall 12 ms\n\
                      2.0 main quickshell[1]:   INFO qml: launcher: opening not usable 15016 \
                      ms from the chord, its longest stall 9000 ms, 200 ms in: joining 3\n\
                      3.0 main quickshell[1]:   INFO qml: launcher: opening not usable 3000 \
                      ms from the ask, its longest stall 2900 ms, 40 ms in: joining 3, \
                      closed first; its thread ran 2800 ms of the stall\n\
                      4.0 main quickshell[1]:   INFO qml: launcher: opening not usable 61 ms \
                      from the chord, its longest stall 0 ms, closed first\n\
                      5.0 main quickshell[1]:   INFO qml: launcher: opening not usable soon\n\
                      6.0 main quickshell[1]:   INFO qml: launcher: opening not usable 61 ms \
                      from the chord, its longest stall 0 ms\n";
        let read = from(Some(0), stdout, "");
        assert_eq!(
            (read.usable, read.untold, read.over),
            (vec![80.0], vec![14_883.0, 2867.0, 0.0, 0.0], 0),
            "an opening given up on, or shut after seconds, isn't at least its wait less \
             the 133 ms the launcher takes to tell, or one a quick pick or a second ask \
             ended inside that reads as late, or goes uncounted"
        );
        assert!(
            read.opens.is_empty(),
            "a line of when it could be used read as on screen"
        );
    }

    #[test]
    fn a_journal_not_read_whole_can_t_tell_but_keeps_its_spans() {
        // Three openings a side, the call's four times slower: worse,
        // when the journal was read whole.
        let mut opens = opened(&[910.0, 930.0, 950.0], 10.0);
        opens.extend(opened(&[1010.0, 1030.0, 1050.0], 40.0));
        let whole = Read {
            opens,
            ..Read::default()
        };
        let kept = written(&whole, 1000, 1100);
        assert_eq!(kept["worse"], json!(true), "{kept}");
        assert!(
            kept.get("unread").is_none(),
            "a whole read says nothing: {kept}"
        );
        let part = Read {
            unread: Some("journalctl ended with code 2".to_string()),
            ..whole
        };
        let kept = written(&part, 1000, 1100);
        assert_eq!(
            kept["worse"],
            Value::Null,
            "part of an hour can't tell: {kept}"
        );
        assert_eq!(kept["unread"], json!("journalctl ended with code 2"));
        assert_eq!(
            (
                kept["before"]["opens"].clone(),
                kept["during"]["opens"].clone()
            ),
            (json!(3), json!(3)),
            "the spans read are kept beside why: {kept}"
        );
    }

    #[test]
    fn an_even_span_s_median_is_its_middle_two_s_mean() {
        let mut split = opened(&[910.0, 930.0, 950.0], 30.0);
        split.extend([
            (1010.0, 20.0),
            (1020.0, 20.0),
            (1030.0, 200.0),
            (1040.0, 200.0),
        ]);
        let seen = beside(&split, 1000, 1100);
        assert_eq!(seen.during.p50, Some(110.0));
        assert_eq!(
            seen.worse,
            Some(true),
            "half the call's openings ten times slower is worse"
        );
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
    }

    #[test]
    fn the_call_s_span_is_set_against_the_same_span_before_it() {
        // The call ran from 1000 to 1100, so the span before is 900 to 1000.
        let opens = [
            (850.0, 900.0),
            (900.0, 20.0),
            (950.0, 25.0),
            (999.0, 30.0),
            (1000.0, 40.0),
            (1050.0, 42.0),
            (1100.0, 46.0),
            (1101.0, 900.0),
        ];
        let seen = beside(&opens, 1000, 1100);
        assert_eq!(
            seen.before,
            Span {
                opens: 3,
                p50: Some(25.0),
                p99: Some(30.0)
            }
        );
        assert_eq!(
            seen.during,
            Span {
                opens: 3,
                p50: Some(42.0),
                p99: Some(46.0)
            }
        );
        assert_eq!(
            seen.worse,
            Some(true),
            "a median of 42 ms against 25 before is past 1.5 times"
        );
        let mut even = opened(&[910.0, 930.0, 950.0], 30.0);
        even.extend(opened(&[1010.0, 1030.0, 1050.0], 45.0));
        assert_eq!(
            beside(&even, 1000, 1100).worse,
            Some(false),
            "45 ms against 30 ms is exactly 1.5 times, not past it"
        );
    }

    #[test]
    fn one_slow_opening_on_either_side_doesn_t_decide_it() {
        let mut cold = opened(&[910.0, 930.0, 950.0], 30.0);
        cold.extend([(1010.0, 20.0), (1030.0, 20.0), (1050.0, 400.0)]);
        let seen = beside(&cold, 1000, 1100);
        assert_eq!(seen.during.p99, Some(400.0), "the slow opening still shows");
        assert_eq!(
            seen.worse,
            Some(false),
            "one cold opening during isn't the call"
        );
        let mut slowed = vec![(910.0, 30.0), (930.0, 30.0), (950.0, 400.0)];
        slowed.extend([(1010.0, 200.0), (1030.0, 210.0), (1050.0, 220.0)]);
        assert_eq!(
            beside(&slowed, 1000, 1100).worse,
            Some(true),
            "one slow opening before doesn't hide a call that slowed every one"
        );
    }

    #[test]
    fn too_few_openings_on_either_side_can_t_be_told() {
        let full = opened(&[910.0, 930.0, 950.0], 30.0);
        let thin = opened(&[1010.0, 1050.0], 400.0);
        let short_during: Vec<_> = full.iter().chain(&thin).copied().collect();
        assert_eq!(
            beside(&short_during, 1000, 1100).worse,
            None,
            "two openings during, however slow, can't be told"
        );
        let thin_before = opened(&[910.0, 950.0], 30.0);
        let full_during = opened(&[1010.0, 1030.0, 1050.0], 400.0);
        let short_before: Vec<_> = thin_before.iter().chain(&full_during).copied().collect();
        assert_eq!(
            beside(&short_before, 1000, 1100).worse,
            None,
            "two openings before can't be told"
        );
        let none = beside(&[], 1000, 1100);
        assert_eq!(
            none.during,
            Span {
                opens: 0,
                p50: None,
                p99: None
            }
        );
        assert_eq!(none.worse, None, "no openings at all can't be told");
        let backwards = beside(&[(950.0, 30.0), (1050.0, 30.0)], 1100, 1000);
        assert_eq!(
            (
                backwards.before.opens,
                backwards.during.opens,
                backwards.worse
            ),
            (0, 0, None),
            "ends the wrong way round read as can't tell"
        );
    }

    #[test]
    fn the_journal_counts_as_read_only_when_journalctl_said_nothing_on_stderr() {
        assert_eq!(answered(Some(0), ""), Ok(()));
        assert_eq!(
            answered(Some(1), "\n"),
            Ok(()),
            "a grep that matched nothing"
        );
        assert_eq!(
            answered(Some(1), "No journal files were found.\nsecond\n"),
            Err("journalctl ended with code 1: No journal files were found.".to_string())
        );
        assert_eq!(
            answered(
                Some(0),
                "Journal file x.journal~ is truncated, ignoring file.\n"
            ),
            Err(
                "journalctl ended with code 0: Journal file x.journal~ is truncated, \
                 ignoring file."
                    .to_string()
            ),
            "a skipped file may hold some of the hour"
        );
        assert_eq!(
            answered(Some(2), ""),
            Err("journalctl ended with code 2".to_string())
        );
        assert_eq!(
            answered(None, ""),
            Err("journalctl was ended by a signal".to_string())
        );
        let long = "x".repeat(500);
        assert_eq!(
            answered(Some(1), &long),
            Err(format!(
                "journalctl ended with code 1: {}",
                "x".repeat(SAID)
            )),
            "a long reason is cut to one short line"
        );
        assert_eq!(
            answered(Some(1), &"é".repeat(300)),
            Err(format!(
                "journalctl ended with code 1: {}",
                "é".repeat(SAID)
            )),
            "the cut falls between characters, never inside one"
        );
    }

    #[test]
    fn the_run_carries_the_spans_in_the_shape_its_readers_take() {
        let seen = beside(&[(950.0, 30.0)], 1000, 1100);
        assert_eq!(
            serde_json::to_value(&seen).unwrap(),
            json!({
                "before": {"opens": 1, "p50": 30.0, "p99": 30.0},
                "during": {"opens": 0, "p50": null, "p99": null},
                "worse": null,
            })
        );
    }
}

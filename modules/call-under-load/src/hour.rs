//! The hour's figures in cadence's shape, `apps-under-load/hour.json`
//! in the state home, and a line for each run in `history.jsonl` beside
//! it. Cadence reads the first (modules/cadence/src/hour/measures/apps.rs);
//! the second is kept for a person looking back.

use crate::figures::Call;
use crate::history::Waits;
use crate::launcher::{Read as Opened, STALLED, USABLE_WITHIN};
use serde::Serialize;
use serde_json::{Value, json};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Who answers for these figures, as cadence names owners.
const OWNER: &str = "5193FV";
/// Who answers for the launcher's.
const LAUNCHER: &str = "XY9H5C";
/// How long the launcher takes until it's on screen, and until it can be
/// used: its list drawn and its keys taken, the time his hands feel.
const ON_SCREEN: &str = "launcher open ms p99";
/// The most an opening may take until it is on screen, in ms.
const SHOWN_WITHIN: f64 = 50.0;
const USABLE: &str = "launcher usable ms p99";
/// How many of the lines journalctl gave as an opening's the hour could
/// take no time from, held to none: a count of the reader's own misses,
/// so a launcher whose words it has stopped reading is owed as a figure
/// and not said in a note beside two that read as fine.
const UNTIMED: &str = "launcher lines the hour couldn't time";
/// How many openings over a viewer hung, held to none: another road in
/// than his chord, with another cause when it hangs, so it is no part
/// of his chord's figures and answers to who keeps that command line.
const VIEWER_HANGS: &str = "launcher hangs under a viewer's command line";
/// Who answers for a viewer's command line.
const VIEWERS: &str = "Y2YBTS";
/// The one sound figure cadence always reads, higher being better.
const HEARD: &str = "call sound heard and counted";
/// Each app's wait figure: the p99 across the hour's 10 s windows of each
/// window's worst drawing-thread wait, which the name says, so no one
/// reads it as the p99 of every wakeup.
const CHROME_WAIT: &str = "Chrome worst wait per 10 s p99 ms";
const SLACK_WAIT: &str = "Slack worst wait per 10 s p99 ms";
/// Each app's figure for the time a drawing thread was blocked in the
/// kernel: the p99 across the hour's 10 s windows of the most any one was.
const CHROME_BLOCKED: &str = "Chrome most blocked per 10 s p99 ms";
const SLACK_BLOCKED: &str = "Slack most blocked per 10 s p99 ms";
/// Joel's own calls' figure, in ms of waiting per second.
const REAL: &str = "real call sending wait p99 ms per s";
/// How many of them the watch couldn't read.
const REAL_BLIND: &str = "real calls with no sending thread found";
/// How long since the watch last could tell whether a call was on.
const REAL_WATCH: &str = "real call watch minutes since it could tell";
/// Past this many minutes, the watch has stopped or can't tell.
const WATCH_LATE: f64 = 10.0;
/// The most the watch's minutes read: a day, so one that never could tell
/// reads as that rather than minutes since 1970.
const DAY_MINUTES: u64 = 24 * 60;
/// How far, in tenths, a figure may sit past a whole tenth and still be
/// read as on it: a ten-thousandth, which is 10 ns of a time. The page's
/// times carry error near 1e-8 ms, far inside it, and the page's clock
/// steps by at least 5 microseconds. A wait from lag-watch can sit 10 ns
/// past a tenth and read as on it, which no reader could tell apart.
const NOISE: f64 = 1e-4;

/// What stands in for Joel's voice, said beside the sound's figures. The
/// far end plays on this machine too, under the same load, so what it
/// made up counts its own playing as well as the near end's sending.
const SOUND: &str = "Chromium's fake microphone, a beep each second, sent as Opus; \
                     the far end plays it on this machine, into a fake output";

/// One figure, as cadence reads it.
#[derive(Debug, PartialEq, Serialize)]
#[expect(
    clippy::struct_field_names,
    reason = "cadence reads each figure's name as its measure key"
)]
pub struct Measure {
    pub measure: &'static str,
    pub now: Option<f64>,
    pub target: f64,
    pub lower_is_better: bool,
    pub owner: &'static str,
    pub behind: Vec<String>,
}

fn measure(
    measure: &'static str,
    now: Option<f64>,
    target: f64,
    lower_is_better: bool,
    behind: Vec<String>,
) -> Measure {
    // Rounded to the tenth cadence shows, toward the worse side, so a
    // figure just past its target never shows as on it. The nudge keeps a
    // whole tenth's float error from moving it a tenth.
    let tenth = |x: f64| {
        let tenths = x * 10.0;
        let whole = if lower_is_better {
            (tenths - NOISE).ceil()
        } else {
            (tenths + NOISE).floor()
        };
        (whole + 0.0) / 10.0
    };
    Measure {
        measure,
        // A figure that isn't a number reads as unread, never on target.
        now: now.filter(|x| x.is_finite()).map(tenth),
        target,
        lower_is_better,
        owner: OWNER,
        behind,
    }
}

/// What a wait's figure leaves out, said beside it.
fn left_out(app: &str, waits: &Waits) -> Vec<String> {
    let mut said = vec![format!(
        "Joel's {app}: each 10 s window's worst drawing-thread wait, from lag-watch, {} windows",
        waits.windows
    )];
    if waits.lowered > 0 {
        said.push(format!("hidden tabs left out in {} windows", waits.lowered));
    }
    if waits.unwatched > 0 {
        said.push(format!(
            "some of it unwatched in {} windows",
            waits.unwatched
        ));
    }
    said
}

/// What an app's time blocked stands for, or why it's unread.
fn kept_blocked(app: &str, waits: &Waits) -> Vec<String> {
    if waits.blocked_windows == 0 {
        return vec![format!(
            "Joel's {app}: unread, since the kernel keeps no time blocked without \
             kernel.sched_schedstats"
        )];
    }
    vec![format!(
        "Joel's {app}: each 10 s window's most any drawing thread was blocked in the kernel, \
         on a lock, a page read back or reclaim, from lag-watch, {} windows",
        waits.blocked_windows
    )]
}

/// The call's sound as four figures, each saying what stood in for Joel's
/// voice and, when sound went unheard or a figure is missing, why.
fn sound(call: &Call) -> Vec<Measure> {
    let call_sound = |first: &str| {
        let mut said = vec![first.to_string(), SOUND.to_string()];
        let heard = if call.heard { "heard, but" } else { "unheard" };
        said.extend(call.sound_why.iter().map(|why| format!("{heard}: {why}")));
        said
    };
    vec![
        // A figure cadence reads whatever the sound did, since it drops a
        // figure with no reading: a call that heard none, or heard some
        // but couldn't count it all, files a fault carrying why, rather
        // than its other sound figures dropping off unread.
        measure(
            HEARD,
            Some(if call.heard && call.sound_why.is_none() {
                1.0
            } else {
                0.0
            }),
            1.0,
            false,
            call_sound(
                "1 when the far end played the near end's sound and every figure of it was \
                 counted, 0 when not",
            ),
        ),
        // Past 1% made up, a voice starts to sound clipped; past 30 ms of
        // jitter, a call's buffer has to grow or drop sound to keep up.
        measure(
            "call sound concealed %",
            call.concealed,
            1.0,
            true,
            call_sound("the share the far end made up for late or lost sound"),
        ),
        measure(
            "call sound jitter p99 ms",
            call.jitter_p99,
            30.0,
            true,
            call_sound("how unevenly the sound's packets reached the far end"),
        ),
        measure(
            "call sound packets lost",
            call.lost,
            0.0,
            true,
            call_sound("a count, lost between two programs on one machine, so only under load"),
        ),
    ]
}

/// The launcher's four figures from the openings `read` in the shell's
/// journal: the hour's p99 until on screen and until it could be used,
/// which is its slowest in an hour of under a hundred openings, how
/// many lines gave the hour no time (see `untimed`), and how many
/// openings over a viewer hung (see `viewers_hung`); each note says
/// when the journal wasn't read whole, and why. An opening the
/// launcher never told usable counts as the earliest its line says it
/// could have been, where that is past the bar: it was at least that
/// late. A viewer's command line is counted apart and held to no bar:
/// the first three are his chord's alone, the figures the launcher's
/// own work is judged by, and a viewer's hang is the fourth's.
/// A journal read in part still files what it gave, beside why: a file
/// journalctl skips is skipped each hour until it's removed, and a
/// figure unread for as long would hold a mended launcher's ask open.
/// Lines journalctl gave that the reader took for no opening's are
/// counted in the notes of both times and of a viewer's hangs, so a
/// figure of part of them says so.
fn launcher(read: &Opened) -> [Measure; 4] {
    let p99 = |took: &[f64]| crate::figures::percentile(took, 99);
    let noted = |mut behind: Vec<String>| {
        if let Some(why) = &read.unread {
            behind.push(format!("the shell's journal wasn't read whole: {why}"));
        }
        if read.passed_over > 0 {
            behind.push(format!(
                "{} of the lines journalctl gave didn't read as the launcher's own",
                read.passed_over
            ));
        }
        behind
    };
    let on_screen: Vec<f64> = read.opens.iter().map(|(_, ms)| *ms).collect();
    let mut shown = vec![format!(
        "{} openings in the last hour, chord or ask to on screen",
        read.opens.len()
    )];
    if read.shown_over > 0 {
        shown.push(format!(
            "{} of them said a time on screen past {} s, a hang's or a stepped clock's, \
             each read as that",
            read.shown_over,
            crate::launcher::LONGEST / 1000.0
        ));
    }
    // Past the bar, the slowest is named, so its owner needn't look.
    let slowest = read.slowest.as_ref().filter(|one| one.shown > SHOWN_WITHIN);
    shown.extend(slowest.map(crate::launcher::slowest::Slowest::said));
    shown.extend(viewers_shown(read));
    shown.extend(frames_said(read));
    let shown = noted(shown);
    let late = read.untold.iter().filter(|least| **least > USABLE_WITHIN);
    let timed: Vec<f64> = read.usable.iter().chain(late).copied().collect();
    let usable = noted(usable_said(read, timed.len() - read.usable.len()));
    let mut hangs = viewers_hung(read);
    hangs.behind = noted(std::mem::take(&mut hangs.behind));
    let of = |owner, figure| Measure { owner, ..figure };
    [
        of(
            LAUNCHER,
            measure(ON_SCREEN, p99(&on_screen), SHOWN_WITHIN, true, shown),
        ),
        of(
            LAUNCHER,
            measure(USABLE, p99(&timed), USABLE_WITHIN, true, usable),
        ),
        of(LAUNCHER, untimed(read)),
        of(VIEWERS, hangs),
    ]
}

/// How many openings over a viewer hung among those `read`: a second
/// or more until usable, told so or by the earliest its line says, or
/// never told usable a second or more in, or behind a stall, with no
/// earliest time of a second or more. With it the worst time of those
/// that gave one and the first line of those that gave none past a
/// second, so what hung shows, and how many of a viewer's lines the
/// reader couldn't read, which are counted with the lines not timed.
/// A journal not read whole that shows none can't say there were
/// none, nor can an hour where one of a viewer's lines didn't read,
/// and each reads as unread; why the journal wasn't read whole is
/// said by the launcher's notes.
fn viewers_hung(read: &Opened) -> Measure {
    let timed = read.viewer_hangs();
    let count = timed.len() + read.viewer_slow;
    let mut behind = vec![format!(
        "{count} of the {} openings over a viewer in the last hour hung, his chord's \
         counted in no part of this",
        read.viewer.len() + read.viewer_untold
    )];
    if let Some(worst) = timed.iter().copied().reduce(f64::max) {
        behind.push(format!(
            "{} took a second or more until usable, told so or by the earliest its line \
             says, the worst {worst} ms{}",
            timed.len(),
            past_the_longest(read.viewer_over)
        ));
    }
    if read.viewer_slow > 0 {
        behind.push(format!(
            "{} were never told usable a second or more in, or behind a stall of {STALLED} \
             ms or more, and said no earliest time of a second or more",
            read.viewer_slow
        ));
    }
    if let Some(line) = &read.first_viewer_slow {
        // Words from outside the launcher, their own quotes turned.
        behind.push(format!(
            "the first that said no such time: \"{}\"",
            line.replace(['"', '`'], "'")
        ));
    }
    if read.viewer_unread > 0 {
        behind.push(format!(
            "{} more of a viewer's lines gave no time the hour could read, and are counted \
             in «{UNTIMED}»",
            read.viewer_unread
        ));
    }
    let told = count > 0 || (read.unread.is_none() && read.viewer_unread == 0);
    let now = told.then(|| f64::from(u32::try_from(count).unwrap_or(u32::MAX)));
    measure(VIEWER_HANGS, now, 0.0, true, behind)
}

/// How many of the lines journalctl gave as an opening's the hour took
/// no time from, among those `read`, with what kind each was and the
/// first line of each kind that didn't read, so what moved shows. A
/// journal not read whole that shows none can't say there were none,
/// and reads as unread, never as on target.
fn untimed(read: &Opened) -> Measure {
    let count = read.untimed();
    let mut behind = vec![format!(
        "{count} of the lines journalctl gave as an opening's in the last hour gave the \
         hour no time"
    )];
    let past = format!(
        "said a usable time past {} s, which the launcher doesn't write",
        crate::launcher::LONGEST / 1000.0
    );
    let long = format!("ran a second or more and said no earliest time past {USABLE_WITHIN} ms");
    let stalled = format!(
        "said no earliest time past {USABLE_WITHIN} ms behind a stall of {STALLED} ms or \
         more that ended before his pick or the line's end"
    );
    for (many, what) in [
        (
            read.passed_over + read.none_own,
            "didn't read as the launcher's own",
        ),
        (
            read.unshaped,
            "didn't read past the wait as the launcher writes one",
        ),
        (read.usable_over, past.as_str()),
        (read.hung, long.as_str()),
        (read.stalled, stalled.as_str()),
    ] {
        if many > 0 {
            behind.push(format!("{many} {what}"));
        }
    }
    for (what, first) in [
        ("the first not the launcher's own", &read.first_passed),
        ("the first not reading past its wait", &read.first_unshaped),
        ("the first saying no time past the bar", &read.first_slow),
    ] {
        // Words from outside the launcher, quoted with their own quotes
        // turned, so no line a reader builds of this can end in them and
        // pass for the reader's own.
        if let Some(line) = first {
            behind.push(format!("{what}: \"{}\"", line.replace(['"', '`'], "'")));
        }
    }
    if let Some(why) = &read.unread {
        behind.push(format!("the shell's journal wasn't read whole: {why}"));
    }
    let told = count > 0 || read.unread.is_none();
    let now = told.then(|| f64::from(u32::try_from(count).unwrap_or(u32::MAX)));
    measure(UNTIMED, now, 0.0, true, behind)
}

/// What the usable figure counts among the openings `read`, `late` of
/// them never told usable and past the bar all the same, and what it
/// leaves out, so an hour whose openings never could be used, or whose
/// lines the hour no longer finds or no longer reads, doesn't read as
/// one he never opened the launcher in.
fn usable_said(read: &Opened, late: usize) -> Vec<String> {
    let mut said = vec![format!(
        "{} openings in the last hour, chord or ask to its list drawn and its keys taken",
        read.usable.len() + late
    )];
    if late > 0 {
        said.push(format!(
            "{late} of them were shut, asked again or given up on before the launcher told \
             them usable, each counted as the earliest its line says it could have been: \
             the launcher's own time, up to the first thing he did"
        ));
    }
    let untimed = read.untold.len() - late;
    if untimed > 0 {
        said.push(format!(
            "{untimed} more are untimed, their lines not saying they were late: a quick \
             pick's closing or a quick second ask ends one so"
        ));
    }
    if read.hung > 0 {
        said.push(format!(
            "{} of those ran a second or more and said no time past {USABLE_WITHIN} ms: a \
             slow opening its line can't time",
            read.hung
        ));
    }
    if read.stalled > 0 {
        said.push(format!(
            "{} of those said no time past {USABLE_WITHIN} ms behind a stall of {STALLED} ms \
             or more that ended before his pick or the line's end: the opening's work or \
             his keys', which its line can't tell apart",
            read.stalled
        ));
    }
    if read.unshaped > 0 {
        said.push(format!(
            "{} more are untimed, their lines not reading past the wait as the launcher \
             writes one: its words there may have changed",
            read.unshaped
        ));
    }
    let longest = crate::launcher::LONGEST / 1000.0;
    if read.over > 0 {
        said.push(format!(
            "{} of them waited past {longest} s by their lines' least, a hang's or a \
             stepped clock's, each read as that",
            read.over
        ));
    }
    if read.usable_over > 0 {
        said.push(format!(
            "{} more said a usable time past {longest} s, which the launcher doesn't \
             write, and are left untimed",
            read.usable_over
        ));
    }
    said.extend(viewers_said(read));
    // One opening may be on screen, and not yet said, as the hour is read.
    // A viewer's is in neither count: its line on screen is kept apart
    // as its usable one is, one the reader couldn't read among them.
    let told = read.usable.len() + read.untold.len() + read.unshaped + read.usable_over;
    let told = told.saturating_sub(read.viewer_unread);
    if read.opens.len() > told + 1 {
        said.push(format!(
            "{} openings were on screen, and only {told} said whether they could be used",
            read.opens.len()
        ));
    }
    said
}

/// What the figure on screen leaves out as a viewer's command line
/// among the openings `read`, with how many of those times were past
/// the longest an opening is counted as taking, each read as that.
fn viewers_shown(read: &Opened) -> Option<String> {
    let slowest = read.viewer_shown.iter().copied().reduce(f64::max)?;
    let over = past_the_longest(read.viewer_shown_over);
    Some(format!(
        "{} more were a viewer's command line, not his chord's, and are counted apart, \
         held to no bar here: the slowest on screen in {slowest} ms{over}",
        read.viewer_shown.len()
    ))
}

/// What ends a note of a viewer's times where `many` of them said one
/// past the longest an opening is counted as taking, and nothing where
/// none did.
fn past_the_longest(many: usize) -> String {
    if many == 0 {
        return String::new();
    }
    format!(
        ", {many} of them saying a time past {} s, a hang's or a stepped clock's, each \
         read as that",
        crate::launcher::LONGEST / 1000.0
    )
}

/// How many frame's lines among those `read` couldn't say whether
/// theirs was a viewer's opening, each read as his chord's: reworded,
/// every viewer's opening would be, on screen and usable alike.
fn frames_said(read: &Opened) -> Option<String> {
    (read.frames_unsaid > 0).then(|| {
        format!(
            "{} of the lines of an opening's first frame named no rows made, so none could \
             say whether its opening was a viewer's, and each was read as his chord's: the \
             launcher's words there may have changed",
            read.frames_unsaid
        )
    })
}

/// What the usable figure leaves out as a viewer's command line among
/// the openings `read`, and where those that hung are counted: in a
/// figure of their own (`viewers_hung`), and in no figure of his
/// chord's. With it, how many frame's lines couldn't say whether
/// theirs was a viewer's.
fn viewers_said(read: &Opened) -> Vec<String> {
    let mut said = Vec::new();
    let viewers = read.viewer.len() + read.viewer_untold;
    if viewers > 0 {
        let slowest = read.viewer.iter().copied().reduce(f64::max).map_or_else(
            || "none of them told usable".to_owned(),
            |ms| format!("the slowest told usable in {ms} ms"),
        );
        said.push(format!(
            "{viewers} more were a viewer's command line, not his chord's, and are counted \
             apart, held to no bar here: {slowest}"
        ));
    }
    if let Some(latest) = read.viewer_late.iter().copied().reduce(f64::max) {
        said.push(format!(
            "{} of those were never told usable and could have been no sooner than their \
             lines say, the latest {latest} ms{}",
            read.viewer_late.len(),
            past_the_longest(read.viewer_over)
        ));
    }
    let hung = read.viewer_hangs().len() + read.viewer_slow;
    if hung > 0 {
        said.push(format!(
            "{hung} of the viewer's openings hung, a second or more until usable or never \
             told usable that long in or behind a stall: each is counted in «{VIEWER_HANGS}» \
             and in no figure of his chord's"
        ));
    }
    said.extend(frames_said(read));
    said
}

/// The hour's figures: the call's, the apps' waits and the launcher's
/// four, from the openings `opened` in the shell's journal.
pub fn measures(
    call: &Call,
    stand_in: &str,
    chrome: &Waits,
    slack: &Waits,
    opened: &Opened,
) -> Vec<Measure> {
    let call_too = |first: &str| vec![first.to_string(), stand_in.to_string()];
    let mut all = vec![
        measure(
            "call camera fps p10",
            call.camera,
            30.0,
            false,
            call_too("the camera's source"),
        ),
        measure(
            "call sent fps p10",
            call.sent,
            30.0,
            false,
            call_too("VP9 encoded in software"),
        ),
        measure(
            "call far end got fps p10",
            call.got,
            30.0,
            false,
            call_too("decoded"),
        ),
        measure(
            "call freezes per 10 min",
            call.freezes,
            0.0,
            true,
            call_too(&call.frozen_s.map_or_else(
                || "how long it froze is unread".to_string(),
                |s| format!("{s} s frozen in the run"),
            )),
        ),
    ];
    all.extend(sound(call));
    all.extend([
        measure(
            "call click to next frame p99 ms",
            call.clicks_p99,
            50.0,
            true,
            vec![
                "a click every 5 s on the test call's own Chromium tab, not Joel's Chrome"
                    .to_string(),
            ],
        ),
        measure(
            CHROME_WAIT,
            chrome.worst_p99,
            2.0,
            true,
            left_out("Chrome", chrome),
        ),
        measure(
            SLACK_WAIT,
            slack.worst_p99,
            2.0,
            true,
            left_out("Slack", slack),
        ),
        // Past 50 ms blocked in ten seconds, the click's own target, a
        // window could have missed several frames running.
        measure(
            CHROME_BLOCKED,
            chrome.blocked_p99,
            50.0,
            true,
            kept_blocked("Chrome", chrome),
        ),
        measure(
            SLACK_BLOCKED,
            slack.blocked_p99,
            50.0,
            true,
            kept_blocked("Slack", slack),
        ),
    ]);
    all.extend(launcher(opened));
    all
}

/// Writes the hour for cadence, whole or not at all, with the run beside
/// its figures, and adds the run's line to the history beside it. Cadence
/// reads only the figures; the run says what lies behind them, the
/// launcher's openings during the test and just before it among them.
pub fn write(folder: &Path, at: u64, measures: &[Measure], run: &Value) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let hour = json!({"at": at, "measures": measures, "run": run});
    // Named for this run, so a run by hand beside the hour's can't take it.
    let part = folder.join(format!("hour.json.{}.part", std::process::id()));
    fs::write(&part, serde_json::to_vec_pretty(&hour)?)?;
    fs::rename(&part, folder.join("hour.json"))?;
    let figures: serde_json::Map<String, Value> = measures
        .iter()
        .map(|m| (m.measure.to_string(), json!(m.now)))
        .collect();
    let line = json!({"at": at, "run": run, "measures": figures});
    append(&folder.join("history.jsonl"), &line)
}

/// Adds one line to the history, as a single write, so the hour's run
/// and the call watch can't interleave their lines.
pub fn append(history: &Path, line: &Value) -> io::Result<()> {
    if let Some(folder) = history.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(history)?;
    file.write_all(format!("{line}\n").as_bytes())
}

/// Joel's own calls' figures, as of `at`: the worst of their sending
/// threads' p99 wait for a CPU, from the calls `heard` names, with the
/// load and the thread behind it said, unread when no call was ever
/// watched; how many calls since `since`, the last hour written, the watch
/// couldn't read in a call app it found; and how long since the watch,
/// which said `clear`, last could tell whether a call was on.
pub fn real(calls: &[crate::watch::Real], since: u64, clear: Option<u64>, at: u64) -> Vec<Measure> {
    let p99 = |call: &&crate::watch::Real| call.sending_p99.unwrap_or(0.0);
    let worst = calls
        .iter()
        .filter(|call| call.sending_p99.is_some())
        .max_by(|a, b| p99(a).total_cmp(&p99(b)));
    let read = calls
        .iter()
        .filter(|call| call.sending_p99.is_some())
        .count();
    let heard = calls.iter().filter(|call| !appless(call)).count();
    let mut behind = vec![format!(
        "Joel's own calls, {read} of {heard} read: the p99 of each 5 s tick's slowest sending \
         thread's wait for a CPU per second, in his call apps, which in a call under 8 \
         minutes is its worst tick",
    )];
    if let Some(call) = worst {
        behind.push(format!(
            "the worst ended {} min ago, {} of its {} ticks read, {} of them past {} ms/s or \
             load {}, its 15-minute load up to {:.0}, its slowest thread {}",
            at.saturating_sub(call.ended) / 60,
            call.read,
            call.ticks,
            call.flagged,
            crate::watch::LATE_MS,
            crate::watch::HEAVY,
            call.load15_max,
            call.worst_who.as_deref().unwrap_or("unread"),
        ));
        if call.unsure {
            behind.push("it was closed when a-call-is-on couldn't tell for 3 min".to_string());
        }
        if call.cut {
            behind.push("it was cut short when the watch stopped".to_string());
        }
    }
    vec![
        measure(
            REAL,
            worst.and_then(|call| call.sending_p99),
            crate::watch::LATE_MS,
            true,
            behind,
        ),
        blind(calls, since, at),
        watched(clear, at),
    ]
}

/// Whether the watch found none of his call apps open during a call it
/// couldn't read: the microphone in use outside a call, or a call in a
/// browser his terminal started, which isn't watched.
fn appless(call: &crate::watch::Real) -> bool {
    call.apps.is_empty() && call.sending_p99.is_none()
}

/// How many calls that ended after `since` the watch couldn't read in a
/// call app it found, each said with when it ended and in which apps, so
/// one such call files a fault for its own hour and not for the day its
/// figure stands. One with no call app open is said, and not counted.
fn blind(calls: &[crate::watch::Real], since: u64, at: u64) -> Measure {
    let fresh: Vec<&crate::watch::Real> = calls
        .iter()
        .filter(|call| call.ended > since && call.sending_p99.is_none())
        .collect();
    let (none_open, unread): (Vec<_>, Vec<_>) = fresh.into_iter().partition(|c| appless(c));
    let mut behind = vec![
        "Joel's calls since the last hour with a call app open but no sending thread read, \
         so their waits are unread; the microphone in use outside a call while a call app \
         is open reads so, and so does a call in Zoom, whose threads aren't named as \
         Chromium's or Tuple's, unless Chrome, Slack or Tuple holds a sending thread \
         then, when it reads as that thread's waits and isn't counted here"
            .to_string(),
    ];
    behind.extend(unread.iter().map(|call| {
        format!(
            "one ended {} min ago, in {}",
            at.saturating_sub(call.ended) / 60,
            call.apps.join(" and ")
        )
    }));
    if !none_open.is_empty() {
        behind.push(format!(
            "{} with no call app of his open, left out: the microphone in use outside a call, \
             or a call in a browser his terminal started",
            none_open.len()
        ));
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of calls is far below f64's exact range"
    )]
    let count = unread.len() as f64;
    measure(REAL_BLIND, Some(count), 0.0, true, behind)
}

/// How many minutes since the watch last could tell whether a call was on,
/// at most a day, so a watch that stopped, never started or hung files a
/// fault rather than reading as a day with no calls. One that never said
/// reads as a day. The hour itself runs only when a-call-is-on can tell,
/// so this shows a watch that can't only once the hour can.
fn watched(clear: Option<u64>, at: u64) -> Measure {
    let cap = DAY_MINUTES;
    let minutes = clear.map_or(cap, |clear| (at.saturating_sub(clear) / 60).min(cap));
    let behind = if clear.is_none() {
        "the watch has never said when it could tell: it hasn't run".to_string()
    } else {
        format!(
            "the watch asks every 30 s; past {WATCH_LATE:.0} min it has stopped, hung or can't \
             tell, and a day or more reads as {cap}"
        )
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "a day's minutes are far below f64's exact range"
    )]
    let minutes = minutes as f64;
    measure(REAL_WATCH, Some(minutes), WATCH_LATE, true, vec![behind])
}

#[cfg(test)]
#[path = "hour_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "hour_slow_tests.rs"]
mod slow_tests;

#[cfg(test)]
#[path = "hour_viewer_tests.rs"]
mod viewer_tests;

#[cfg(test)]
#[path = "hour_slowest_tests.rs"]
mod slowest_tests;

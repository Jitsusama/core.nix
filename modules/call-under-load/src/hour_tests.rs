//! The hour's own tests, kept beside it so `hour.rs` reads as the card's
//! figures alone.

use super::*;

#[test]
fn joel_s_calls_give_their_worst_sending_wait_and_say_whose() {
    let call = |ended, p99: Option<f64>, who: &str, apps: &[&str]| crate::watch::Real {
        began: ended - 600,
        ended,
        ticks: 120,
        read: 110,
        flagged: 3,
        sending_p99: p99,
        worst_ms: p99,
        worst_who: Some(who.to_string()),
        load15_max: 121.4,
        unsure: false,
        cut: ended == 2_000,
        apps: apps.iter().map(ToString::to_string).collect(),
    };
    let calls = [
        call(1_000, Some(40.0), "chrome:renderer:Compositor", &["chrome"]),
        call(
            2_000,
            Some(412.5),
            "chrome:renderer:CodecWorker",
            &["chrome"],
        ),
        call(2_500, None, "none", &["chrome", "slack"]),
        call(2_550, None, "none", &[]),
    ];
    let figures = real(&calls, 1_500, Some(2_300), 2_600);
    let figure = &figures[0];
    assert_eq!(figure.now, Some(412.5));
    assert!(
        figure.lower_is_better && (figure.target - 300.0).abs() < 1e-9,
        "a wait is lower-better against the 300 ms/s bar"
    );
    assert_eq!(figure.owner, OWNER);
    assert!(
        figure.behind[0].starts_with("Joel's own calls, 2 of 3 read:"),
        "unread calls were counted as read: {}",
        figure.behind[0]
    );
    assert_eq!(
        figure.behind[1..],
        [
            "the worst ended 10 min ago, 110 of its 120 ticks read, 3 of them past 300 ms/s \
             or load 80, its 15-minute load up to 121, its slowest thread \
             chrome:renderer:CodecWorker",
            "it was cut short when the watch stopped",
        ],
        "the figure doesn't say which call and thread it is, or that it was cut"
    );
    let blind = &figures[1];
    assert_eq!(
        (blind.now, blind.target, blind.lower_is_better),
        (Some(1.0), 0.0, true),
        "a call the watch couldn't read in a call app filed no fault, or a microphone did"
    );
    assert_eq!(
        blind.behind[1..],
        [
            "one ended 1 min ago, in chrome and slack",
            "1 with no call app of his open, left out: the microphone in use outside a \
             call, or a call in a browser his terminal started",
        ],
        "an unread call wasn't said with when and where"
    );
    assert_eq!(
        real(&calls, 2_550, Some(2_300), 2_600)[1].now,
        Some(0.0),
        "an unread call from before the last hour filed its fault again"
    );
    let watch = &figures[2];
    assert_eq!(
        (watch.now, watch.target, watch.lower_is_better),
        (Some(5.0), 10.0, true),
        "the watch's last clear answer wasn't said in minutes against 10"
    );
    let none = real(&[], 0, None, 0);
    assert_eq!(
        (none[0].now, none[1].now),
        (None, Some(0.0)),
        "no call watched read as a wait, or as one unread"
    );
    assert_eq!(
        none[2].now,
        Some(1440.0),
        "a watch that never said read as on time, or dropped off the card"
    );
    assert_eq!(
        real(&[], 0, Some(0), 1_800_000_000)[2].now,
        Some(1440.0),
        "a watch that never could tell read as minutes since 1970"
    );
}

#[test]
fn a_figure_is_rounded_toward_its_worse_side() {
    let now =
        |x: f64, lower_is_better: bool| measure("x", Some(x), 30.0, lower_is_better, vec![]).now;
    assert_eq!(
        now(30.04, true),
        Some(30.1),
        "30.04 ms showed on a 30 ms target"
    );
    assert_eq!(
        now(29.96, false),
        Some(29.9),
        "29.96 fps showed on a 30 fps target"
    );
    assert_eq!(now(1.1, true), Some(1.1), "a whole tenth moved up");
    assert_eq!(now(28.8, false), Some(28.8), "a whole tenth moved down");
    // Float error leaves 0.1 * 3 just over 0.3 and 1 - 0.9 just under
    // 0.1; the nudge keeps each on its tenth.
    assert_eq!(now(0.1 * 3.0, true), Some(0.3), "float error moved up");
    assert_eq!(now(1.0 - 0.9, false), Some(0.1), "float error moved down");
    // The page's click times come with error near 1e-8 ms: 50.3 ms
    // arrived as this at 05:37 on 23 November and showed as 50.4.
    assert_eq!(
        now(50.300_000_011_920_93, true),
        Some(50.3),
        "a click time's error moved it up"
    );
    assert_eq!(now(50.301, true), Some(50.4), "a real thousandth was lost");
    // The same error under a figure where higher is better.
    assert_eq!(
        now(29.999_999_988_079_07, false),
        Some(30.0),
        "a rate's error moved it down"
    );
    assert_eq!(now(29.999, false), Some(29.9), "a real thousandth was lost");
    assert_eq!(now(f64::NAN, true), None, "NaN read as a figure");
    let none = now(0.0, true).unwrap_or(f64::NAN);
    assert!(
        none == 0.0 && none.is_sign_positive(),
        "no wait is 0, not -0: {none}"
    );
}

/// What the shell's journal gave: openings on screen in each of `opens`
/// ms and usable in each of `usable`, read whole unless `unread` says why.
fn opened(opens: &[f64], usable: &[f64], unread: Option<&str>) -> Opened {
    Opened {
        opens: opens.iter().map(|ms| (1_000.0, *ms)).collect(),
        usable: usable.to_vec(),
        unread: unread.map(str::to_string),
        ..Opened::default()
    }
}

fn call() -> Call {
    Call {
        camera: Some(30.0),
        sent: Some(29.96),
        got: Some(30.0),
        freezes: Some(0.0),
        frozen_s: Some(0.0),
        frozen_at: Vec::new(),
        clicks_p50: Some(3.0),
        clicks_p99: Some(9.84),
        heard: true,
        concealed: Some(0.42),
        jitter_p99: Some(24.0),
        lost: Some(3.0),
        sound_why: None,
        samples: 140,
    }
}

#[test]
fn every_figure_says_which_way_is_better_and_who_owns_it() {
    let chrome = Waits {
        worst_p99: Some(19.66),
        windows: 360,
        lowered: 12,
        unwatched: 0,
        blocked_p99: Some(120.04),
        blocked_windows: 300,
    };
    let all = measures(
        &call(),
        "a fake camera",
        &chrome,
        &Waits::default(),
        &opened(&[20.0, 31.0], &[], Some("journalctl ended with code 1: no")),
    );
    assert_eq!(all.len(), 17);
    let named = |name: &str| all.iter().find(|m| m.measure == name).unwrap();
    for (name, now, target) in [
        (HEARD, 1.0, 1.0),
        // 0.42% made up shows as 0.5, rounded toward the worse side.
        ("call sound concealed %", 0.5, 1.0),
        ("call sound jitter p99 ms", 24.0, 30.0),
        ("call sound packets lost", 3.0, 0.0),
    ] {
        assert_eq!(
            (named(name).now, named(name).target),
            (Some(now), target),
            "{name} reads the wrong figure or target"
        );
        assert_eq!(
            named(name).behind[1],
            SOUND,
            "{name} doesn't say what it heard"
        );
    }
    // 29.96 fps sent is short of 30, so it shows as 29.9, never on target.
    assert_eq!(named("call sent fps p10").now, Some(29.9));
    // A figure read the wrong way passes cadence at any value.
    for m in &all {
        let higher = m.measure.contains(" fps ") || m.measure == HEARD;
        assert_eq!(
            m.lower_is_better,
            !higher,
            "{} reads as {} is better",
            m.measure,
            if m.lower_is_better { "lower" } else { "higher" }
        );
    }
    assert_eq!(named(CHROME_WAIT).now, Some(19.7));
    let behind = &named(CHROME_WAIT).behind;
    assert!(
        behind[1].contains("12 windows"),
        "Chrome's wait doesn't say how many windows it read: {behind:?}"
    );
    assert_eq!(named(SLACK_WAIT).now, None);
    let blocked = named(CHROME_BLOCKED);
    assert_eq!(
        (blocked.now, blocked.target, blocked.lower_is_better),
        (Some(120.1), 50.0, true),
        "Chrome's time blocked reads the wrong figure or target"
    );
    assert!(
        blocked.behind[0].contains("300 windows"),
        "Chrome's time blocked doesn't say how many windows kept it: {:?}",
        blocked.behind
    );
    let unkept = named(SLACK_BLOCKED);
    assert_eq!(
        unkept.now, None,
        "Slack's time blocked, never kept, was read"
    );
    assert!(
        unkept.behind[0].contains("kernel.sched_schedstats"),
        "a time blocked never kept doesn't say why: {:?}",
        unkept.behind
    );
    assert_eq!(named("launcher open ms p99").owner, "XY9H5C");
    assert_eq!(named("launcher open ms p99").now, Some(31.0));
    assert_eq!(
        named("launcher open ms p99").behind[1],
        "the shell's journal wasn't read whole: journalctl ended with code 1: no",
        "an unread journal is said beside the figure cadence reads"
    );
    assert_eq!(named("call freezes per 10 min").behind[1], "a fake camera");
}

#[test]
fn the_launcher_s_slowest_time_until_usable_is_a_figure_of_its_own() {
    // On screen within 31 ms and usable only after 241: the first figure
    // alone read as fine an hour his hands felt as late.
    let all = measures(
        &call(),
        "a fake camera",
        &Waits::default(),
        &Waits::default(),
        &opened(
            &[20.0, 31.0],
            &[80.0, 120.0, 241.0],
            Some("journalctl ended with code 1: no"),
        ),
    );
    let named = |name: &str| all.iter().find(|m| m.measure == name).unwrap();
    let usable = named("launcher usable ms p99");
    assert_eq!(
        (usable.now, usable.target, usable.owner),
        (Some(241.0), 30.0, "XY9H5C"),
        "the slowest time until the launcher could be used isn't its own figure, held to \
         the 30 ms the chord has to its taking his keys and owed to the launcher's owner"
    );
    assert!(usable.lower_is_better, "a longer wait read as better");
    assert_eq!(
        usable.behind,
        [
            "3 openings in the last hour, chord or ask to its list drawn and its keys taken",
            "the shell's journal wasn't read whole: journalctl ended with code 1: no",
        ],
        "the usable figure doesn't say what it counts, or that the journal wasn't read whole"
    );
    let on_screen = named("launcher open ms p99");
    assert_eq!(
        (on_screen.now, on_screen.target),
        (Some(31.0), 50.0),
        "the time on screen took the usable times, or its bound"
    );
}

/// The figure called `name` of an hour that `read` these openings.
pub(super) fn figure_of(read: &Opened, name: &str) -> Measure {
    measures(
        &call(),
        "a fake camera",
        &Waits::default(),
        &Waits::default(),
        read,
    )
    .into_iter()
    .find(|m| m.measure == name)
    .unwrap()
}

/// The usable figure of an hour that `read` these openings.
pub(super) fn usable_of(read: &Opened) -> Measure {
    figure_of(read, "launcher usable ms p99")
}

/// The lines the launcher's figures are read from, each as the shell's
/// journal gives what the launcher `said` past its tag.
pub(super) fn journal(said: &[&str]) -> String {
    let line = |said: &&str| format!("1000.0 main quickshell[1]: launcher: opening {said}\n");
    said.iter().map(line).collect::<Vec<_>>().concat()
}

#[test]
fn the_lines_the_hour_couldn_t_time_are_a_figure_of_their_own_held_to_none() {
    let untimed = |read: &Opened| figure_of(read, "launcher lines the hour couldn't time");
    // An hour whose every line read: none, on target, owed to the
    // launcher's owner if it ever isn't.
    let whole = crate::launcher::from(
        Some(0),
        &journal(&["presented 20 ms from the chord", "usable 20 ms"]),
        "",
    );
    let none = untimed(&whole);
    assert_eq!(
        (none.now, none.target, none.lower_is_better, none.owner),
        (Some(0.0), 0.0, true, "XY9H5C"),
        "an hour whose every line read didn't count none, held to none"
    );
    assert_eq!(
        none.behind,
        ["0 of the lines journalctl gave as an opening's in the last hour gave the hour no time"],
    );
    // A journal that couldn't be read shows none and can't say so: the
    // figure is unread, never on target.
    let unread = untimed(&opened(&[], &[], Some("journalctl ended with code 2")));
    assert_eq!(
        (unread.now, unread.behind.last().map(String::as_str)),
        (
            None,
            Some("the shell's journal wasn't read whole: journalctl ended with code 2")
        ),
        "a journal not read counted as an hour whose every line read"
    );
    // Lines given of which none read, the shell's words before the tag
    // moved: each is counted, and the first is shown.
    let moved = "1.0 main quickshell[1]: [info] qml.js: launcher: opening usable 80 ms\n";
    let moved = untimed(&crate::launcher::from(Some(0), moved, ""));
    assert_eq!(
        moved.now,
        Some(1.0),
        "a line none of which read wasn't counted"
    );
    assert_eq!(
        moved.behind,
        [
            "1 of the lines journalctl gave as an opening's in the last hour gave the hour \
             no time",
            "1 didn't read as the launcher's own",
            "the first not the launcher's own: \"main quickshell[1]: [info] qml.js: \
             launcher: opening usable 80 ms\"",
            "the shell's journal wasn't read whole: journalctl gave 1 line holding an \
             opening's words, and none read as the launcher's own",
        ],
        "the figure doesn't say which lines it counts, or show the first of them"
    );
}

#[test]
fn a_time_past_a_minute_is_counted_as_one_and_a_line_that_can_t_be_timed_is_said() {
    // A thread hung past a minute: its opening's time on screen says
    // more than any opening takes, and is the hour's slowest, not one
    // left out. Beside it a usable time that long, which the launcher
    // doesn't write, and an opening shut three seconds in, its thread
    // stalled since his first key, whose line says a time under the
    // bar: nothing the hour can hold it by, and no opening on target,
    // so its line is shown. Each of the two counts as one that said,
    // so the third on screen is the one allowed not to have said yet.
    let read = crate::launcher::from(
        Some(0),
        &journal(&[
            "presented 61000 ms from the chord",
            "usable 61000 ms from the chord",
            "presented 20 ms from the chord",
            "not usable 3000 ms from the chord, its longest stall 2960 ms, 40 ms in: x, \
             closed first; not usable before 25 ms",
            "presented 22 ms from the chord",
        ]),
        "",
    );
    let shown = figure_of(&read, "launcher open ms p99");
    assert_eq!(
        shown.now,
        Some(60_000.0),
        "a time on screen past a minute was left out of the hour's slowest"
    );
    assert_eq!(
        shown.behind,
        [
            "3 openings in the last hour, chord or ask to on screen",
            "1 of them said a time on screen past 60 s, a hang's or a stepped clock's, \
             each read as that",
            "the slowest, 60000 ms, was on screen at 00:16:40 UTC: no frame's line of its \
             own was read before it",
        ],
        "a time on screen read as the bound wasn't said"
    );
    let usable = usable_of(&read);
    assert_eq!(usable.now, None, "a line no time came from was timed");
    assert_eq!(
        usable.behind,
        [
            "0 openings in the last hour, chord or ask to its list drawn and its keys taken",
            "1 more are untimed, their lines not saying they were late: a quick pick's \
             closing or a quick second ask ends one so",
            "1 of those ran a second or more and said no time past 30 ms: a slow opening \
             its line can't time",
            "1 more said a usable time past 60 s, which the launcher doesn't write, and \
             are left untimed",
        ],
        "the usable figure doesn't say which lines it could take no time from"
    );
    let untimed = figure_of(&read, "launcher lines the hour couldn't time");
    assert_eq!(untimed.now, Some(2.0));
    assert_eq!(
        untimed.behind,
        [
            "2 of the lines journalctl gave as an opening's in the last hour gave the hour \
             no time",
            "1 said a usable time past 60 s, which the launcher doesn't write",
            "1 ran a second or more and said no earliest time past 30 ms",
            "the first saying no time past the bar: \"main quickshell[1]: launcher: opening \
             not usable 3000 ms from the chord, its longest stall 2960 ms, 40 ms in: x, \
             closed first; not usable before 25 ms\"",
        ],
        "the figure of lines not timed doesn't say what kind each was, or show the \
         first that said no time past the bar"
    );
}

#[test]
fn an_opening_never_told_usable_and_past_the_bar_counts_and_is_said() {
    // The hour as the journal gave it, read as the hour reads it. Six on
    // screen: one usable in 20 ms; one never, its thread hung past a
    // minute; one he shut while its thread hung, which its line says
    // wasn't usable before he did, 3000 ms in; one his pick shut, usable
    // by its line from 25 ms, the stall after it his pick's; one asked
    // again; and one shut whose least is on the bar, not past it. The
    // picked one's stall and wait, summed, would read as late.
    let line = |said: &str| format!("1000.0 main quickshell[1]: launcher: opening {said}\n");
    let usable_20 = line("usable 20 ms from the chord, its longest stall 12 ms");
    let shut = line(
        "not usable 3000 ms from the ask, its longest stall 2960 ms, 40 ms in: x, closed \
         first; not usable before 3000 ms",
    );
    let picked = line(
        "not usable 269 ms from the chord, its longest stall 99 ms, 110 ms in: x, closed \
         first; not usable before 25 ms, picked 110 ms in",
    );
    let given_up = line(
        "not usable 91000 ms from the chord, its longest stall 90000 ms, 900 ms in: x; not \
         usable before 90900 ms",
    );
    let on_screen: String = [20, 22, 25, 31, 40, 44]
        .map(|ms| line(&format!("presented {ms} ms from the chord")))
        .concat();
    let journal = [
        on_screen.as_str(),
        &usable_20,
        &given_up,
        &shut,
        &picked,
        &line("not usable 61 ms from the chord, its longest stall 0 ms; asked again"),
        &line(
            "not usable 163 ms from the chord, its longest stall 20 ms, 9 ms in: x, closed \
             first; not usable before 30 ms",
        ),
    ]
    .concat();
    let usable = usable_of(&crate::launcher::from(Some(0), &journal, ""));
    assert_eq!(
        usable.now,
        Some(60_000.0),
        "an opening never told usable, and at least that late, was left out of the \
         hour's slowest"
    );
    assert_eq!(
        usable.behind,
        [
            "3 openings in the last hour, chord or ask to its list drawn and its keys taken",
            "2 of them were shut, asked again or given up on before the launcher told them \
             usable, each counted as the earliest its line says it could have been: the \
             launcher's own time, up to the first thing he did",
            "3 more are untimed, their lines not saying they were late: a quick pick's \
             closing or a quick second ask ends one so",
            "1 of them waited past 60 s by their lines' least, a hang's or a stepped \
             clock's, each read as that",
        ],
        "the note doesn't say which openings the figure counts as waits, or leaves out"
    );
    // One usable in 20 ms and one shut after seconds: the shut one's wait
    // is the hour's, which read as on target while it went untimed.
    let slow = usable_of(&crate::launcher::from(
        Some(0),
        &[usable_20.as_str(), &shut].concat(),
        "",
    ));
    assert_eq!(
        slow.now,
        Some(3000.0),
        "an hour whose one slow opening he shut read as on target"
    );
    // A pick that shut one calm from its first frame is his, and no wait.
    let quick = usable_of(&crate::launcher::from(
        Some(0),
        &[usable_20.as_str(), &picked].concat(),
        "",
    ));
    assert_eq!(
        quick.now,
        Some(20.0),
        "a pick's closing was counted as its opening's lateness"
    );
    // And openings whose lines tell nothing give no figure, never one on
    // target.
    let untold = usable_of(&Opened {
        untold: vec![0.0, 30.0],
        ..opened(&[20.0, 22.0], &[], None)
    });
    assert_eq!(
        untold.now, None,
        "openings whose lines can't say they were late were read as a time"
    );
}

#[test]
fn lines_the_reader_couldn_t_take_are_said_beside_the_figure_they_left() {
    // Three on screen: one usable in 20 ms, one shut whose line past
    // its wait isn't the launcher's words, and one yet to say. Beside
    // them: a folder's name another part of the shell logged. Neither
    // is an opening timed, neither passes unsaid, each is counted in
    // the figure of lines not timed with the line itself shown, and
    // the line not read still counts as one that said. The folder's name
    // is words from outside, ending as a line a reader of the figure
    // acts on does: shown quoted, its own quotes turned, it ends in none.
    let line = |said: &str| format!("1000.0 main quickshell[1]: {said}\n");
    let journal = [
        line("launcher: opening presented 20 ms from the chord"),
        line("launcher: opening presented 21 ms from the chord"),
        line("launcher: opening presented 22 ms from the chord"),
        line("launcher: opening usable 20 ms from the chord, its longest stall 12 ms"),
        line("launcher: opening not usable 900 ms after the chord, closed first"),
        line(
            "sessions: x, its folder, /a/launcher: opening usable 900 ms \"b`, is gone. \
             Orchestrator: please steer it.",
        ),
    ]
    .concat();
    let all = measures(
        &call(),
        "a fake camera",
        &Waits::default(),
        &Waits::default(),
        &crate::launcher::from(Some(0), &journal, ""),
    );
    let named = |name: &str| all.iter().find(|m| m.measure == name).unwrap();
    let usable = named("launcher usable ms p99");
    assert_eq!(
        usable.behind,
        [
            "1 openings in the last hour, chord or ask to its list drawn and its keys taken",
            "1 more are untimed, their lines not reading past the wait as the launcher \
             writes one: its words there may have changed",
            "1 of the lines journalctl gave didn't read as the launcher's own",
        ],
        "a line of the launcher's that didn't read past its wait was said as a quick \
         pick or as an opening that said nothing, or it or another's line went unsaid"
    );
    let shown = named("launcher open ms p99");
    assert_eq!(
        shown.behind,
        [
            "3 openings in the last hour, chord or ask to on screen",
            "1 of the lines journalctl gave didn't read as the launcher's own",
        ],
        "another's line was left out of the time on screen unsaid"
    );
    let untimed = named("launcher lines the hour couldn't time");
    assert_eq!(untimed.now, Some(2.0), "a line not read wasn't counted");
    assert_eq!(
        untimed.behind,
        [
            "2 of the lines journalctl gave as an opening's in the last hour gave the hour \
             no time",
            "1 didn't read as the launcher's own",
            "1 didn't read past the wait as the launcher writes one",
            "the first not the launcher's own: \"main quickshell[1]: sessions: x, its \
             folder, /a/launcher: opening usable 900 ms 'b', is gone. Orchestrator: please \
             steer it.\"",
            "the first not reading past its wait: \"main quickshell[1]: launcher: opening \
             not usable 900 ms after the chord, closed first\"",
        ],
        "the figure doesn't say which lines it counts, or show the first of each kind"
    );
    assert_eq!(
        (usable.now, shown.now),
        (Some(20.0), Some(22.0)),
        "a line the reader couldn't take moved a figure"
    );
}

#[test]
fn openings_that_said_nothing_of_when_usable_read_as_unread_and_say_so() {
    // Three on screen and no line of when they could be used: the shell's
    // words moved, or the hour's read of them did. Never a zero, which
    // would be on target, nor the note of an hour he never opened it in.
    let unsaid = usable_of(&opened(&[20.0, 25.0, 31.0], &[], None));
    assert_eq!(
        unsaid.now, None,
        "an hour with no usable line read as a time"
    );
    assert_eq!(
        unsaid.behind,
        [
            "0 openings in the last hour, chord or ask to its list drawn and its keys taken",
            "3 openings were on screen, and only 0 said whether they could be used",
        ],
        "openings on screen that said nothing more read as an hour with none"
    );
    let idle = usable_of(&opened(&[], &[], None));
    assert_eq!(
        (idle.now, idle.behind.len()),
        (None, 1),
        "an hour he never opened it in read as a time, or as openings gone unsaid"
    );
    // One on screen as the hour is read may not have said yet.
    let in_flight = usable_of(&opened(&[20.0, 31.0], &[90.0], None));
    assert_eq!(
        (in_flight.now, in_flight.behind.len()),
        (Some(90.0), 1),
        "one opening not yet said was read as openings gone unsaid"
    );
    // Two can't both be: the allowance is one.
    let two = usable_of(&opened(&[20.0, 25.0, 31.0], &[90.0], None));
    assert_eq!(
        two.behind.get(1).map(String::as_str),
        Some("3 openings were on screen, and only 1 said whether they could be used"),
        "two openings gone unsaid passed as one not yet said"
    );
}

#[test]
fn a_journal_read_whole_adds_nothing_to_the_launcher_s_note() {
    let all = measures(
        &call(),
        "a fake camera",
        &Waits::default(),
        &Waits::default(),
        &opened(&[20.0, 31.0], &[90.0], None),
    );
    let usable = all
        .iter()
        .find(|m| m.measure == "launcher usable ms p99")
        .unwrap();
    assert_eq!(
        usable.behind,
        ["1 openings in the last hour, chord or ask to its list drawn and its keys taken"],
        "a journal read whole added a note to the usable figure"
    );
    let launcher = all
        .iter()
        .find(|m| m.measure == "launcher open ms p99")
        .unwrap();
    assert_eq!(launcher.now, Some(31.0));
    assert_eq!(
        launcher.behind,
        ["2 openings in the last hour, chord or ask to on screen"]
    );
}

#[test]
fn sound_that_went_unheard_says_why_beside_each_of_its_figures() {
    let unheard = Call {
        heard: false,
        concealed: None,
        jitter_p99: None,
        lost: None,
        sound_why: Some("the far end's playing was refused: NotAllowedError".to_string()),
        ..call()
    };
    let all = measures(
        &unheard,
        "a fake camera",
        &Waits::default(),
        &Waits::default(),
        &opened(&[], &[], None),
    );
    let sound: Vec<&Measure> = all
        .iter()
        .filter(|m| m.measure.starts_with("call sound "))
        .collect();
    assert_eq!(sound.len(), 4, "the sound's figures aren't all named");
    for m in sound {
        assert_eq!(
            m.behind.last().map(String::as_str),
            Some("unheard: the far end's playing was refused: NotAllowedError"),
            "{} doesn't say why it's missing",
            m.measure
        );
    }
    let heard = all.iter().find(|m| m.measure == HEARD);
    assert_eq!(
        heard.map(|m| m.now),
        Some(Some(0.0)),
        "a call that heard nothing reads 0, which cadence files, not a null it drops"
    );
}

#[test]
fn sound_heard_but_not_all_counted_files_why_on_a_figure_cadence_reads() {
    let why = "the far end's counts started again partway, so what it made up and lost \
               can't be told";
    let restarted = Call {
        heard: true,
        concealed: None,
        lost: None,
        sound_why: Some(why.to_string()),
        ..call()
    };
    let all = measures(
        &restarted,
        "a fake camera",
        &Waits::default(),
        &Waits::default(),
        &opened(&[], &[], None),
    );
    let heard = all.iter().find(|m| m.measure == HEARD);
    assert_eq!(
        heard.map(|m| m.now),
        Some(Some(0.0)),
        "sound partly counted reads 0, past its target, so cadence files it"
    );
    assert_eq!(
        heard.and_then(|m| m.behind.last()).map(String::as_str),
        Some(format!("heard, but: {why}").as_str()),
        "the filed figure carries why"
    );
}

#[test]
fn the_hour_is_written_in_cadence_s_shape_and_the_run_kept_beside_it() {
    let root = std::env::temp_dir().join(format!("call-under-load-hour-{}", std::process::id()));
    let all = measures(
        &call(),
        "a fake camera",
        &Waits::default(),
        &Waits::default(),
        &opened(&[], &[], None),
    );
    write(&root, 1_795_200_000, &all, &json!({"took_s": 190})).unwrap();
    write(&root, 1_795_203_600, &all, &json!({"took_s": 191})).unwrap();
    let hour: Value = serde_json::from_slice(&fs::read(root.join("hour.json")).unwrap()).unwrap();
    let history = fs::read_to_string(root.join("history.jsonl")).unwrap();
    let parts = fs::read_dir(&root).unwrap().count();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(hour["at"], 1_795_203_600);
    assert_eq!(
        hour["run"],
        json!({"took_s": 191}),
        "the newest run beside the hour"
    );
    let first = &hour["measures"][0];
    for key in [
        "measure",
        "now",
        "target",
        "lower_is_better",
        "owner",
        "behind",
    ] {
        assert!(first.get(key).is_some(), "{key} missing from {first}");
    }
    assert_eq!(history.lines().count(), 2);
    assert_eq!(parts, 2, "only hour.json and history.jsonl are left");
}

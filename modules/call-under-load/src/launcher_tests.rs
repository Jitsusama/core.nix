//! The launcher reader's own tests, kept beside it so `launcher.rs` reads
//! as the reading alone.

use super::*;

/// What the launcher said of its openings in `lines`, as journalctl's
/// short-unix writes them, each with its line's seconds.
fn timed(lines: &str) -> Vec<(f64, Said)> {
    lines
        .lines()
        .filter_map(|line| {
            let (at, text) = stamped(line)?;
            Some((at, said(text)?))
        })
        .collect()
}

/// What the hour reads of one `not usable` line, `said` from past its
/// head.
fn untold(said: &str) -> Read {
    let line = format!("1.0 main quickshell[1]:   INFO qml: launcher: opening not usable {said}\n");
    from(Some(0), &line, "")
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
                 1795303701.5 laptop quickshell[2101]: launcher: opening presented 9 msec\n\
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
    // A thread hung past a minute says its give-up, and its time on
    // screen, with a number over the bound: the hour's worst, which
    // mustn't be the one left out. A usable time that long the launcher
    // doesn't write. The seventh was shut as its thread came free past
    // a minute: its line tells nothing, so it is no wait read as the
    // bound, and is counted as one that hung. The eighth was shut past
    // a minute with its thread free, and the last gave up on the bound
    // itself, which is no time past it.
    let stdout = "1.0 main quickshell[1]: launcher: opening usable 60000 ms\n\
                  2.0 main quickshell[1]: launcher: opening usable 60001 ms\n\
                  3.0 main quickshell[1]: launcher: opening not usable 91000 ms\n\
                  4.0 main quickshell[1]: launcher: opening usable 1e300 ms\n\
                  5.0 main quickshell[1]: launcher: opening presented 60001 ms\n\
                  6.0 main quickshell[1]: launcher: opening presented 60000 ms\n\
                  7.0 main quickshell[1]: launcher: opening not usable 70000 ms from the \
                  chord, its longest stall 69950 ms, 40 ms in: x, closed first\n\
                  8.0 main quickshell[1]: launcher: opening not usable 70000 ms from the \
                  chord, its longest stall 60 ms, 500 ms in: x, closed first\n\
                  9.0 main quickshell[1]: launcher: opening not usable 60100 ms\n";
    let read = from(Some(0), stdout, "");
    assert_eq!(
        (read.usable.as_slice(), read.untold.as_slice(), read.over),
        (&[60_000.0][..], &[LONGEST, 0.0, LONGEST, LONGEST][..], 2),
        "a time at the bound wasn't taken as said, a wait past it wasn't read as the \
         bound, or a usable time past it was timed; or a wait past it went unsaid, a \
         line telling nothing was said as a wait read as the bound, or a wait on \
         the bound was said as one past it"
    );
    assert_eq!(
        (read.usable_over, read.hung, read.untimed()),
        (2, 1, 3),
        "a usable time past any opening's was counted as a wait, or it or a close \
         pressed over a thread hung a minute wasn't counted as a line no time came from"
    );
    assert_eq!(
        (read.opens, read.shown_over, read.unread),
        (vec![(5.0, LONGEST), (6.0, LONGEST)], 1, None),
        "a time on screen past any opening's was left out or went unsaid, or one at \
         the bound wasn't read or was said as past it"
    );
}

#[test]
fn a_line_that_ends_on_a_long_stall_and_can_t_say_how_late_is_counted_apart() {
    // What the line can't say: shut while its thread still hung, or
    // asked again over one that did. A second or more is no pick's
    // closing, so the hour counts it, though it can give it no time.
    for (said, hung) in [
        // Shut as a stall of 2960 ms ended, and of a second, at the line.
        (
            "3000 ms from the chord, its longest stall 2960 ms, 40 ms in: x, closed first",
            1,
        ),
        (
            "1041 ms from the chord, its longest stall 1000 ms, 40 ms in: x, closed first",
            1,
        ),
        // One that began a little past calm leaves a least of some ms,
        // as far under the bar as none: counted by the bar, to the ms.
        (
            "3070 ms from the chord, its longest stall 2960 ms, 100 ms in: x, closed first",
            1,
        ),
        (
            "2130 ms from the chord, its longest stall 2000 ms, 120 ms in: x, closed first",
            1,
        ),
        // A ms past the bar is a wait the hour holds against it, timed.
        (
            "2131 ms from the chord, its longest stall 2000 ms, 120 ms in: x, closed first",
            0,
        ),
        // A ms under a second is under the count.
        (
            "1040 ms from the chord, its longest stall 999 ms, 40 ms in: x, closed first",
            0,
        ),
        // Asked again over a thread that hung four seconds, and over
        // one that never hung.
        (
            "5000 ms from the chord, its longest stall 4000 ms, 500 ms in: x",
            1,
        ),
        (
            "5000 ms from the chord, its longest stall 60 ms, 500 ms in: x",
            0,
        ),
        // A pick's closing, and a long stall the line can time.
        (
            "216 ms from the chord, its longest stall 106 ms, 110 ms in: closing 91, closed \
             first",
            0,
        ),
        (
            "3000 ms from the ask, its longest stall 2900 ms, 40 ms in: x, closed first",
            0,
        ),
    ] {
        let read = untold(said);
        assert_eq!(
            (read.hung, read.untimed(), read.untold.len()),
            (hung, hung, 1),
            "`{said}` was or wasn't counted as ending on a stall too long to be a \
             pick's, or was lost as an opening that said"
        );
    }
}

#[test]
fn the_first_line_of_each_kind_not_read_is_kept_short_and_plain() {
    // What moved shows only in the line itself: the first the reader
    // passed over and the first that didn't read past its wait, each
    // cut to one short line with no mark a terminal would act on.
    let long = "y".repeat(300);
    // The byte that opens a colour, set apart from the `[31m` after it:
    // spelled as one, a colour's sequence reads to the commands' check
    // as ink this crate draws by hand, and this file isn't one it takes
    // for tests.
    let escape = '\x1b';
    let stdout = format!(
        "1.0 main quickshell[1]: sessions: {escape}[31mx\t/a/launcher: opening usable 9 ms {long}\n\
         2.0 main quickshell[1]: sessions: second launcher: opening usable 9 ms\n\
         3.0 main quickshell[1]: launcher: opening not usable 61 ms after the chord\n\
         4.0 main quickshell[1]: launcher: opening not usable 62 ms after the chord\n\
         5.0 main quickshell[1]: launcher: opening usable 80 ms\n"
    );
    let read = from(Some(0), &stdout, "");
    let passed = read.first_passed.as_deref().unwrap_or_default();
    assert!(
        passed.starts_with("main quickshell[1]: sessions:  [31mx /a/launcher: opening"),
        "the first line passed over wasn't the one kept, or kept its marks: {passed:?}"
    );
    assert_eq!(
        passed.chars().count(),
        SAID,
        "a long line passed over wasn't cut to one short line"
    );
    assert_eq!(
        read.first_unshaped.as_deref(),
        Some("main quickshell[1]: launcher: opening not usable 61 ms after the chord"),
        "the first line not reading past its wait wasn't the one kept"
    );
    assert_eq!(
        (read.passed_over, read.unshaped, read.untimed()),
        (2, 2, 4),
        "a line kept for showing was counted more or less than once"
    );
    let whole = from(
        Some(0),
        "5.0 main quickshell[1]: launcher: opening usable 80 ms\n",
        "",
    );
    assert_eq!(
        (
            whole.first_passed.as_deref(),
            whole.first_unshaped.as_deref(),
            whole.untimed()
        ),
        (None, None, 0),
        "an hour whose every line read kept one as not read"
    );
}

#[test]
fn lines_given_of_which_none_reads_say_the_journal_wasn_t_read() {
    // journalctl matched them, so the shell's words before the tag
    // may have moved: both figures would go dark as an hour he never
    // opened it.
    let one = "1.0 main quickshell[1]: [info] qml.js: launcher: opening usable 80 ms\n";
    let moved = format!(
        "{one}2.0 main quickshell[1]: [info] qml.js: launcher: opening presented 9 \
         ms\n"
    );
    assert_eq!(
        (
            from(Some(0), &moved, "").unread.as_deref(),
            from(Some(0), one, "").unread.as_deref()
        ),
        (
            Some(
                "journalctl gave 2 lines holding an opening's words, and none read as \
                 the launcher's own"
            ),
            Some(
                "journalctl gave 1 line holding an opening's words, and none read as \
                 the launcher's own"
            )
        ),
        "lines journalctl matched and the reader took none of read as an idle hour"
    );
    // journalctl's own reason names the file to remove: it is kept.
    let skipped = from(
        Some(0),
        &moved,
        "Journal file x.journal~ is truncated, ignoring file.\n",
    );
    assert!(
        skipped
            .unread
            .as_deref()
            .is_some_and(|why| why.contains("truncated")),
        "journalctl's own reason was lost to lines none of which read"
    );
    // Counted once either way: beside journalctl's reason as passed
    // over, and under the reader's own reason as none read.
    let unsaid = from(Some(0), &moved, "");
    assert_eq!(
        (skipped.passed_over, skipped.none_own, skipped.untimed()),
        (2, 0, 2),
        "lines none of which read, beside journalctl's own reason, went uncounted"
    );
    assert_eq!(
        (unsaid.passed_over, unsaid.none_own, unsaid.untimed()),
        (0, 2, 2),
        "lines none of which read weren't counted as lines no time came from, or \
         were counted twice"
    );
    let idle = from(Some(1), "-- No entries --\n", "");
    assert_eq!(
        (idle.unread, idle.opens.len()),
        (None, 0),
        "an hour with no line of an opening read as a journal not read"
    );
    let some = format!("{moved}3.0 main quickshell[1]: launcher: opening usable 80 ms\n");
    let some = from(Some(0), &some, "");
    assert_eq!(
        (
            some.unread,
            some.passed_over,
            from(Some(0), &moved, "").passed_over
        ),
        (None, 2, 0),
        "a line read beside others that aren't openings read as a journal not read, \
         or the others weren't counted beside it, or were counted twice where none \
         read"
    );
}

#[test]
fn journalctl_s_pattern_is_the_tag_then_each_head_whole() {
    // No test runs journalctl. Its pattern is made from the heads the
    // reader reads by, so none can be asked for and unread; what is
    // left to hold is its shape: the tag, then the heads in one group,
    // none holding a mark the group would read as its own.
    let sought = sought();
    let heads: Vec<&str> = sought
        .strip_prefix("launcher: (")
        .and_then(|rest| rest.strip_suffix(')'))
        .expect("the tag, then the heads in one group")
        .split('|')
        .collect();
    assert_eq!(heads.len(), 3, "{sought}");
    for head in heads {
        assert!(
            head.chars().all(|c| c.is_ascii_lowercase() || c == ' '),
            "`{head}` holds a mark journalctl's pattern could read as its own"
        );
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

/// Lines the launcher writes of an opening it never told usable, each
/// from past `opening not usable `: the least its reader takes it to
/// have been usable in, 0 where it tells nothing and none where it is no
/// line at all, and whether it read past its wait as no line of the
/// launcher's.
const UNTOLD: &[(&str, &[f64], usize)] = &[
    // Given up on, its thread the opening's alone until then.
    (
        "15016 ms from the chord, its longest stall 9000 ms, 200 ms in: joining 3",
        &[14_916.0],
        0,
    ),
    // Given up on at a tick its line rounds to the 15 s itself.
    (
        "15000 ms from the chord, its longest stall 9000 ms, 200 ms in: x",
        &[14_900.0],
        0,
    ),
    // Shut 60 ms after a stall of its own that ended 2940 ms in.
    (
        "3000 ms from the ask, its longest stall 2900 ms, 40 ms in: joining 3, closed \
         first; its thread ran 2800 ms of the stall",
        &[2940.0],
        0,
    ),
    // Shut by a pick 61 ms in, before a tick had come.
    (
        "61 ms from the chord, its longest stall 0 ms, closed first",
        &[0.0],
        0,
    ),
    ("soon", &[], 0),
    // Asked again, 61 ms in and seconds in: neither line can say.
    ("61 ms from the chord, its longest stall 0 ms", &[0.0], 0),
    (
        "5000 ms from the chord, its longest stall 60 ms, 500 ms in: x",
        &[0.0],
        0,
    ),
    // Calm from its first frame 25 ms in and picked at 110, its closing
    // holding the thread until the tick 216 ms in: the stall that ends
    // at the line is his pick's, not the opening's.
    (
        "216 ms from the chord, its longest stall 106 ms, 110 ms in: closing 91, closed \
         first",
        &[10.0],
        0,
    ),
    // The same, its three numbers each rounded apart, so the stall
    // reads as ending a ms before the line: still his pick's.
    (
        "217 ms from the chord, its longest stall 106 ms, 110 ms in: closing 91, closed \
         first",
        &[11.0],
        0,
    ),
    // Shut seconds in, its thread never calm, its ticks 60 ms apart.
    (
        "3000 ms from the chord, its longest stall 60 ms, 500 ms in: x, closed first",
        &[2840.0],
        0,
    ),
    // A stall of its own to 440 ms in, then shut, its closing shorter.
    (
        "700 ms from the chord, its longest stall 400 ms, 40 ms in: x, closed first",
        &[440.0],
        0,
    ),
    // A stall that ended 20 ms before the line, within a tick of it: a
    // closing's could end so, and it isn't taken as the opening's own.
    (
        "700 ms from the chord, its longest stall 400 ms, 280 ms in: x, closed first",
        &[200.0],
        0,
    ),
    // One that ended a tick before the line, to the ms, isn't either;
    // a ms sooner and it is.
    (
        "700 ms from the chord, its longest stall 400 ms, 267 ms in: x, closed first",
        &[200.0],
        0,
    ),
    (
        "700 ms from the chord, its longest stall 400 ms, 266 ms in: x, closed first",
        &[666.0],
        0,
    ),
    // A gap under a tick's is taken off as a tick's: on the bar here.
    (
        "163 ms from the chord, its longest stall 20 ms, 9 ms in: x, closed first",
        &[30.0],
        0,
    ),
    // A gap a ms past a tick's is a stall, and its end the opening's.
    (
        "500 ms from the chord, its longest stall 34 ms, 400 ms in: x, closed first",
        &[434.0],
        0,
    ),
    // A gap of a tick's own is none.
    (
        "500 ms from the chord, its longest stall 33 ms, 400 ms in: x, closed first",
        &[367.0],
        0,
    ),
    // Given up on, a name in it holding the words: it wasn't shut.
    (
        "15016 ms from the chord, its longest stall 9000 ms, 200 ms in: a, closed first \
         b 3",
        &[14_916.0],
        0,
    ),
    // Nor where a name holds them twice running.
    (
        "15016 ms from the chord, its longest stall 9000 ms, 200 ms in: a, closed first, \
         closed first b 3",
        &[14_916.0],
        0,
    ),
    // Given up on, its words past the wait changed: nothing else waits
    // 15 s, so it is a give-up still, and timed.
    ("15016 ms after the chord", &[14_916.0], 0),
    // A name holding the words and the mark after them too reads as
    // shut, and counts for less: from where its stall ended.
    (
        "15016 ms from the chord, its longest stall 9000 ms, 200 ms in: a, closed \
         first; b 3",
        &[9200.0],
        0,
    ),
    // Shut, its stall said somewhere a name could put it: no line of
    // the launcher's shape, so it isn't one that tells nothing.
    (
        "900 ms from the chord, x, its longest stall 20 ms, closed first",
        &[],
        1,
    ),
    // Nor is one whose words past its wait have changed.
    ("61 ms after the chord", &[], 1),
    // Shut 120 ms in, its longest gap a tick's own: no stall ended 70
    // ms in, so it tells nothing.
    (
        "120 ms from the chord, its longest stall 20 ms, 50 ms in: x, closed first",
        &[0.0],
        0,
    ),
    // Shut, a number after its stall that isn't where it began: its
    // words there have changed, and a stall read without where it
    // began would pass a slow opening he shut as a quick pick.
    (
        "700 ms from the chord, its longest stall 400 ms, 40 ms of it x, closed first",
        &[],
        1,
    ),
    // Nor one whose stall runs on into words that aren't its own.
    (
        "700 ms from the chord, its longest stall 400 ms of it, closed first",
        &[],
        1,
    ),
    // Asked again before any stall, a collection in the opening: the
    // collector's words come straight after a stall with no name.
    (
        "61 ms from the chord, its longest stall 0 ms; the collector 0 ms of the stall, 2 of \
         the opening",
        &[0.0],
        0,
    ),
    // Shut, its closing's words straight after a stall with no name.
    (
        "61 ms from the chord, its longest stall 0 ms, closed first; its thread ran 2 ms",
        &[0.0],
        0,
    ),
    // What the line can't say. Shut while its thread still hung, the
    // stall ending at the line as a pick's closing does: untimed.
    (
        "3000 ms from the chord, its longest stall 2960 ms, 40 ms in: x, closed first",
        &[0.0],
        0,
    ),
    // And calm from 25 ms in, a row that acts at once picked at 110.
    // Its run held the thread to the tick 170 ms in, and its closing,
    // a frame later and the longer, to the line: only the closing is
    // taken off, so his pick counts as 70 ms of the opening's. This is
    // the limit of what the line says, not what the hour would wish.
    (
        "269 ms from the chord, its longest stall 99 ms, 170 ms in: x, closed first",
        &[70.0],
        0,
    ),
    // The same pick, its run the longer and its closing short: the
    // stall is the run's, ending 209 ms in and more than a tick before
    // the line, so it reads as the opening's own and his pick's whole
    // run counts against an opening calm from 25. The limit again.
    (
        "269 ms from the chord, its longest stall 99 ms, 110 ms in: x, closed first",
        &[209.0],
        0,
    ),
];

#[test]
fn an_opening_never_told_usable_is_at_least_what_its_line_allows() {
    // The launcher's other line for an opening, as it writes it when
    // its thread never calmed in 15 s, when he shut it first, and when
    // another opening was asked over it. Each is read alone, so a case
    // that fails names its own line.
    for (said, least, unshaped) in UNTOLD {
        let read = untold(said);
        assert_eq!(
            (read.untold.as_slice(), read.unshaped),
            (*least, *unshaped),
            "`{said}` wasn't read as at least that late, as telling nothing, or as no \
             line of the launcher's shape"
        );
        assert_eq!(
            (read.usable.len(), read.opens.len(), read.over),
            (0, 0, 0),
            "`{said}` was read as a usable time, as on screen, or as past any opening's"
        );
    }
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

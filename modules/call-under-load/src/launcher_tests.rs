//! The launcher reader's own tests, kept beside it so `launcher.rs` reads
//! as the reading alone.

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
    // A thread hung past a minute says its give-up with a number over
    // the bound: the hour's worst, which mustn't be the one left out.
    // A usable time that long the launcher doesn't write, and a time on
    // screen that long is left out and said. The last was shut as its
    // thread came free past a minute: its line tells nothing, so it is
    // no wait read as the bound.
    let stdout = "1.0 main quickshell[1]: launcher: opening usable 60000 ms\n\
                  2.0 main quickshell[1]: launcher: opening usable 60001 ms\n\
                  3.0 main quickshell[1]: launcher: opening not usable 91000 ms\n\
                  4.0 main quickshell[1]: launcher: opening usable 1e300 ms\n\
                  5.0 main quickshell[1]: launcher: opening presented 60001 ms\n\
                  6.0 main quickshell[1]: launcher: opening presented 60000 ms\n\
                  7.0 main quickshell[1]: launcher: opening not usable 70000 ms from the \
                  chord, its longest stall 69950 ms, 40 ms in: x, closed first\n";
    let read = from(Some(0), stdout, "");
    assert_eq!(
        (read.usable, read.untold, read.over),
        (vec![60_000.0], vec![0.0, LONGEST, 0.0, 0.0], 3),
        "a time at the bound wasn't taken as said, a wait past it wasn't read as the \
         bound, or a usable time past it was timed; or one of the three went unsaid, \
         or a line telling nothing was said as a wait read as the bound"
    );
    assert_eq!(
        (read.opens, read.shown_over, read.unread),
        (vec![(6.0, 60_000.0)], 1, None),
        "a time on screen past any opening's was read as one or went unsaid, or one \
         at the bound wasn't read"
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
    let skipped = "Journal file x.journal~ is truncated, ignoring file.\n";
    assert!(
        from(Some(0), &moved, skipped)
            .unread
            .is_some_and(|why| why.contains("truncated")),
        "journalctl's own reason was lost to lines none of which read"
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
    // Shut, a number after its stall that isn't where it began.
    (
        "700 ms from the chord, its longest stall 400 ms, 40 ms of it x, closed first",
        &[200.0],
        0,
    ),
    // What the line can't say. Shut while its thread still hung, the
    // stall ending at the line as a pick's closing does: untimed.
    (
        "3000 ms from the chord, its longest stall 2960 ms, 40 ms in: x, closed first",
        &[0.0],
        0,
    ),
    // And calm from 25 ms in, a row that acts at once picked at 110:
    // its run held the thread to the tick 170 ms in, and its closing,
    // a frame later, to the line. Only the closing is taken off, so
    // his pick counts as 70 ms of the opening's.
    (
        "269 ms from the chord, its longest stall 99 ms, 170 ms in: x, closed first",
        &[70.0],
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
        let line =
            format!("1.0 main quickshell[1]:   INFO qml: launcher: opening not usable {said}\n");
        let read = from(Some(0), &line, "");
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

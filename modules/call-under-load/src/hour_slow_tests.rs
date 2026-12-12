//! The tests of what the hour says of an opening whose keys sat behind
//! a stall, kept apart from the hour's own: they change with what the
//! launcher's line says of a stall and of his pick.

use super::VIEWER_HANGS;
use super::tests::{figure_of, journal, usable_of};

#[test]
fn an_opening_whose_keys_sat_behind_a_stall_is_counted_and_its_line_shown() {
    // His pick shut it under a second in, its fill holding the thread
    // from his first key until just before he picked, which the sum the
    // hour once made read 860 ms late. Its line says a time under the
    // bar, so the hour can give it none: it is counted, as an opening
    // that said and as a line not timed, and shown. Beside it one shut
    // three seconds in, counted as its own kind, after it and so not
    // the one shown.
    let read = crate::launcher::from(
        Some(0),
        &journal(&[
            "presented 21 ms from the chord",
            "not usable 900 ms from the chord, its longest stall 800 ms, 60 ms in: filling \
             780, closed first; not usable before 25 ms, picked 870 ms in",
            "presented 20 ms from the chord",
            "not usable 3000 ms from the chord, its longest stall 2960 ms, 40 ms in: x, \
             closed first; not usable before 25 ms",
            "presented 22 ms from the chord",
        ]),
        "",
    );
    let usable = usable_of(&read);
    assert_eq!(usable.now, None, "a line no time came from was timed");
    assert_eq!(
        usable.behind,
        [
            "0 openings in the last hour, chord or ask to its list drawn and its keys taken",
            "2 more are untimed, their lines not saying they were late: a quick pick's \
             closing or a quick second ask ends one so",
            "1 of those ran a second or more and said no time past 30 ms: a slow opening \
             its line can't time",
            "1 of those said no time past 30 ms behind a stall of 100 ms or more that \
             ended before his pick or the line's end: the opening's work or his keys', \
             which its line can't tell apart",
        ],
        "the usable figure doesn't say an opening's keys sat behind a stall"
    );
    let untimed = figure_of(&read, "launcher lines the hour couldn't time");
    assert_eq!(untimed.now, Some(2.0));
    assert_eq!(
        untimed.behind,
        [
            "2 of the lines journalctl gave as an opening's in the last hour gave the hour \
             no time",
            "1 ran a second or more and said no earliest time past 30 ms",
            "1 said no earliest time past 30 ms behind a stall of 100 ms or more that ended \
             before his pick or the line's end",
            "the first saying no time past the bar: \"main quickshell[1]: launcher: opening \
             not usable 900 ms from the chord, its longest stall 800 ms, 60 ms in: filling \
             780, closed first; not usable before 25 ms, picked 870 ms in\"",
        ],
        "the figure of lines not timed doesn't count the one behind a stall, or show \
         the first that said no time past the bar"
    );
}

#[test]
fn a_quick_pick_s_own_stall_is_neither_counted_nor_shown() {
    // A pick's closing a fifth of a second in: the stall is his pick's
    // work, ending as the line is written. Nothing is said of it past
    // its being untimed, and the figure of lines not timed stays none.
    let read = crate::launcher::from(
        Some(0),
        &journal(&[
            "presented 21 ms from the chord",
            "not usable 216 ms from the chord, its longest stall 106 ms, 110 ms in: closing \
             91, closed first; not usable before 25 ms, picked 110 ms in",
        ]),
        "",
    );
    assert_eq!(
        usable_of(&read).behind,
        [
            "0 openings in the last hour, chord or ask to its list drawn and its keys taken",
            "1 more are untimed, their lines not saying they were late: a quick pick's \
             closing or a quick second ask ends one so",
        ],
        "a quick pick's closing was said to be behind a stall"
    );
    let untimed = figure_of(&read, "launcher lines the hour couldn't time");
    assert_eq!(untimed.now, Some(0.0));
    assert_eq!(
        untimed.behind,
        [
            "0 of the lines journalctl gave as an opening's in the last hour gave the hour \
             no time"
        ],
        "a quick pick's closing was counted as a line the hour couldn't time"
    );
}

/// A frame's line as the launcher writes one, `over` what it says after
/// its place.
fn frame(over: &str) -> String {
    format!(
        "took 52 ms to its frame, 9 ms working (searching 4), then 2 settling, 30 waiting \
         for a frame and 11 drawing it, 32 rows made (Applications 12, Windows 9), into \
         programs{over}; 60 ms from the chord, heard 3 ms after it"
    )
}

// On 11 December six of the openings past 30 ms were the command line
// over swayimg, 107 ms at 20:09:12Z among them, which is not his chord
// for the launcher; from #9925 the frame's line says which they are.
#[test]
fn an_opening_over_a_viewer_is_counted_apart_from_his_chords() {
    let (chord, viewer) = (frame(""), frame(", over swayimg"));
    let lines = journal(&[
        &viewer,
        "presented 60 ms from the chord",
        "usable 107 ms from the chord, its longest stall 40 ms, 20 ms in: opening 13",
        &chord,
        "usable 21 ms from the chord, its longest stall 0 ms",
        &viewer,
        "not usable 900 ms from the chord, its longest stall 0 ms, closed first",
        // A source named as the mark is none, nor is a span's name past
        // the `;`.
        "took 9 ms to its frame, 1 ms working (x), then 0 settling, 3 waiting for a frame \
         and 2 drawing it, 3 rows made (a, over b 3); 20 ms from the chord, heard 1 ms \
         after it; its working ran x, over y",
        "usable 25 ms from the chord, its longest stall 0 ms",
    ]);
    let read = crate::launcher::from(Some(0), &lines, "");
    assert_eq!(
        (&read.usable[..], &read.viewer[..], read.viewer_untold),
        (&[21.0, 25.0][..], &[107.0][..], 1),
        "a viewer's command line was counted among his chord's openings, or one of his \
         chord's apart"
    );
    assert_eq!(
        (read.passed_over, read.untold.len(), read.hung),
        (0, 0, 0),
        "a frame's line read as none of the launcher's, or a viewer's shut line was \
         counted with his chord's"
    );
    let usable = usable_of(&read);
    assert_eq!(
        usable.now,
        Some(25.0),
        "a viewer's line was held to his chord's bar"
    );
    let apart = "2 more were a viewer's command line, not his chord's, and are counted \
                 apart, held to no bar here: the slowest told usable in 107 ms";
    assert!(
        usable.behind.iter().any(|said| said == apart),
        "the figure doesn't say what it counts apart: {:?}",
        usable.behind
    );
}

// At 00:36:31Z on 12 December the hour's «launcher open ms p99: 66
// against at most 50» was a viewer's command line over swayimg; his
// chord's five presented in 40 ms or under.
#[test]
fn a_viewers_line_on_screen_is_no_opening_of_his_chords() {
    let (chord, viewer) = (frame(""), frame(", over swayimg"));
    let lines = journal(&[
        &viewer,
        "presented 66 ms from the chord",
        "usable 70 ms from the chord, its longest stall 0 ms",
        &chord,
        "presented 40 ms from the chord",
        "usable 21 ms from the chord, its longest stall 0 ms",
        // A viewer's line shut before it was told usable spends the
        // frame's word too, so the chord after it is his.
        &viewer,
        "presented 55 ms from the chord",
        "not usable 300 ms from the chord, its longest stall 0 ms, closed first",
        "presented 15 ms from the chord",
    ]);
    let read = crate::launcher::from(Some(0), &lines, "");
    let opens: Vec<f64> = read.opens.iter().map(|(_, ms)| *ms).collect();
    assert_eq!(
        (&opens[..], &read.viewer_shown[..]),
        (&[40.0, 15.0][..], &[66.0, 55.0][..]),
        "a viewer's line on screen was counted among his chord's openings, or one of his \
         chord's apart"
    );
    let shown = figure_of(&read, "launcher open ms p99");
    assert_eq!(
        shown.now,
        Some(40.0),
        "a viewer's line on screen was held to his chord's bar"
    );
    assert_eq!(
        shown.behind,
        [
            "2 openings in the last hour, chord or ask to on screen",
            "2 more were a viewer's command line, not his chord's, and are counted apart, \
             held to no bar here: the slowest on screen in 66 ms",
        ],
        "the figure on screen doesn't say what it counts apart"
    );
    let short = usable_of(&read)
        .behind
        .iter()
        .any(|said| said.contains("openings were on screen, and only"));
    assert!(
        !short,
        "a viewer's line was counted among those that said whether they could be used, \
         though its line on screen is no opening's"
    );
}

// Held to no bar, a viewer's opening still shows a hang, in a figure of
// its own that answers to who keeps the viewer's command line: his
// chord's figures are the launcher's own work's alone (0AC8C136's word
// of 12 December).
#[test]
fn a_viewers_line_that_hung_or_sat_behind_a_stall_still_shows() {
    let viewer = frame(", over mpv");
    let hung = "not usable 3000 ms from the chord, its longest stall 2960 ms, 40 ms in: x, \
                closed first; not usable before 25 ms";
    let lines = journal(&[
        // Shut a third of a second in behind no stall: it tells nothing.
        &viewer,
        "not usable 300 ms from the chord, its longest stall 0 ms, closed first",
        &viewer,
        hung,
        &viewer,
        "not usable 900 ms from the chord, its longest stall 800 ms, 60 ms in: filling \
         780, closed first; not usable before 25 ms, picked 870 ms in",
        // A usable time no opening takes, and a line reworded past its
        // wait, are no viewer's to keep quiet: each is counted as any
        // opening's would be.
        &viewer,
        "usable 70000 ms from the chord, its longest stall 0 ms",
        &viewer,
        "not usable 500 ms from the chord, and then some other words",
    ]);
    let read = crate::launcher::from(Some(0), &lines, "");
    assert_eq!(
        (
            read.viewer_untold,
            read.viewer_slow,
            read.hung,
            read.stalled
        ),
        (3, 2, 0, 0),
        "a viewer's line that hung, or sat behind a stall, was not counted as slow, or was \
         counted as his chord's"
    );
    assert_eq!(
        (
            read.usable_over,
            read.unshaped,
            read.untimed(),
            read.viewer_unread
        ),
        (1, 1, 2, 2),
        "a viewer's line the reader couldn't read was kept quiet as a viewer's, or its \
         hang was counted among his chord's lines not timed"
    );
    let hangs = figure_of(&read, VIEWER_HANGS);
    assert_eq!(
        (hangs.now, hangs.owner),
        (Some(2.0), "Y2YBTS"),
        "a viewer's hang gave its own figure nothing, or answers to another"
    );
    let said = [
        "2 of the 3 openings over a viewer in the last hour hung, his chord's counted in \
         no part of this"
            .to_owned(),
        "2 were never told usable a second or more in, or behind a stall of 100 ms or \
         more, and said no earliest time of a second or more"
            .to_owned(),
        format!(
            "the first that said no such time: \"main quickshell[1]: launcher: opening {hung}\""
        ),
        "2 more of a viewer's lines gave no time the hour could read, and are counted in \
         «launcher lines the hour couldn't time»"
            .to_owned(),
    ];
    assert_eq!(
        hangs.behind, said,
        "the figure of a viewer's hangs doesn't count them, or show the first"
    );
    let usable = usable_of(&read);
    let said = "2 of the viewer's openings hung, a second or more until usable or never \
                told usable that long in or behind a stall: each is counted in «launcher \
                hangs under a viewer's command line» and in no figure of his chord's";
    assert!(
        usable.behind.iter().any(|line| line == said),
        "the usable figure doesn't say where a viewer's hang is counted: {:?}",
        usable.behind
    );
}

// Reworded before its rows, a frame's line would pass every viewer's
// opening for his chord's with nothing said.
#[test]
fn a_frames_line_that_names_no_rows_made_is_said() {
    let lines = journal(&[
        "took 52 ms to its frame, 9 ms working (searching 4), over swayimg",
        "usable 107 ms from the chord, its longest stall 0 ms",
        &frame(""),
        "usable 21 ms from the chord, its longest stall 0 ms",
    ]);
    let read = crate::launcher::from(Some(0), &lines, "");
    assert_eq!(
        (&read.usable[..], read.frames_unsaid, read.passed_over),
        (&[107.0, 21.0][..], 1, 0),
        "a frame's line that names no rows made wasn't counted, or its opening wasn't \
         read as his chord's"
    );
    let said = "1 of the lines of an opening's first frame named no rows made, so none \
                could say whether its opening was a viewer's, and each was read as his \
                chord's: the launcher's words there may have changed";
    let usable = usable_of(&read);
    assert!(
        usable.behind.iter().any(|line| line == said),
        "the usable figure doesn't say a frame's line couldn't tell: {:?}",
        usable.behind
    );
}

#[test]
fn a_frames_word_of_a_viewer_holds_only_for_the_lines_that_follow_it_soon() {
    // The shell started again after a viewer's frame, so the next line
    // to tell an opening usable is another opening's, minutes on; and a
    // frame's word is spent, for each kind of line, by the first of
    // that kind it tells of, or by the next frame's line where its own
    // opening's never came.
    let line = |at: f64, said: &str| format!("{at} main quickshell[1]: launcher: opening {said}\n");
    let viewer = frame(", over mpv");
    let lines = [
        line(1.0, &viewer),
        line(200.0, "usable 80 ms from the chord"),
        line(300.0, &viewer),
        line(301.0, "usable 90 ms from the ask"),
        line(302.0, "usable 22 ms from the chord"),
        line(400.0, &viewer),
        line(401.0, &frame("")),
        line(402.0, "presented 19 ms from the chord"),
        line(403.0, "usable 23 ms from the chord"),
    ]
    .concat();
    let read = crate::launcher::from(Some(0), &lines, "");
    assert_eq!(
        (&read.usable[..], &read.viewer[..]),
        (&[80.0, 22.0, 23.0][..], &[90.0][..]),
        "a frame's word of a viewer was held for a line minutes on, for two lines, or \
         past his chord's own frame"
    );
    assert_eq!(
        (read.opens.len(), read.viewer_shown.len()),
        (1, 0),
        "his chord's line on screen after a viewer's lost opening was counted apart"
    );
}

// A viewer's opening shut before it was told usable whose line says it
// could have been no sooner than most of a second was dropped whole,
// and one behind a stall was shown as «saying no time past the bar»
// though it said one (#9951's round). One that hung a second or more
// in, or sat behind a stall, is a hang still, whatever time under a
// second its line says (#9975's round).
#[test]
fn a_viewers_line_never_told_usable_keeps_the_earliest_it_says() {
    let viewer = frame(", over swayimg");
    let lines = journal(&[
        // Shut under a second in behind no stall: late, and no hang.
        &viewer,
        "not usable 700 ms from the chord, its longest stall 0 ms, closed first; not usable \
         before 650 ms",
        &viewer,
        "not usable 900 ms from the chord, its longest stall 800 ms, 60 ms in: filling \
         780, closed first; not usable before 870 ms, picked 880 ms in",
        &viewer,
        "not usable 3000 ms from the chord, its longest stall 0 ms, closed first; not \
         usable before 400 ms",
    ]);
    let read = crate::launcher::from(Some(0), &lines, "");
    assert_eq!(
        (&read.viewer_late[..], read.viewer_untold, read.viewer_slow),
        (&[650.0, 870.0, 400.0][..], 3, 2),
        "a viewer's line that says an earliest time past the bar lost it, or one that \
         hung or sat behind a stall under a second wasn't counted as slow"
    );
    assert_eq!(
        read.first_slow, None,
        "a viewer's line was kept as the first of his chord's saying no time"
    );
    let usable = usable_of(&read);
    let said = "3 of those were never told usable and could have been no sooner than \
                their lines say, the latest 870 ms";
    assert!(
        usable.behind.iter().any(|line| line == said),
        "the usable figure doesn't say how late a viewer's line was: {:?}",
        usable.behind
    );
    let untimed = figure_of(&read, "launcher lines the hour couldn't time");
    let hangs = figure_of(&read, VIEWER_HANGS);
    assert_eq!(
        (usable.now, untimed.now, hangs.now),
        (None, Some(0.0), Some(2.0)),
        "a viewer's line under a second was held to his chord's bar, or its hang was \
         counted among his chord's lines and not in its own figure"
    );
    let first = "the first that said no such time: \"main quickshell[1]: launcher: opening not \
                 usable 900 ms from the chord, its longest stall 800 ms, 60 ms in: filling \
                 780, closed first; not usable before 870 ms, picked 880 ms in\"";
    assert!(
        hangs.behind.iter().any(|line| line == first),
        "the figure of a viewer's hangs counts one it shows no line of: {:?}",
        hangs.behind
    );
}

// A second is the line between a viewer's hang the hour gives a time
// and one it can only count; both are its own figure's, and an hour of
// them alone gives his chord's figures nothing.
#[test]
fn a_viewers_hang_is_counted_under_a_second_and_timed_at_one() {
    let viewer = frame(", over mpv");
    let hung = |before: u32| {
        format!(
            "not usable 3000 ms from the chord, its longest stall 0 ms, closed first; not \
             usable before {before} ms"
        )
    };
    // The bar still parts a time kept as late from one that says none.
    let (past_it, on_the_bar, under, at) = (hung(31), hung(30), hung(999), hung(1000));
    let lines = journal(&[
        &viewer,
        &past_it,
        &viewer,
        &on_the_bar,
        &viewer,
        &under,
        &viewer,
        &at,
    ]);
    let read = crate::launcher::from(Some(0), &lines, "");
    assert_eq!(
        (
            &read.viewer_late[..],
            read.viewer_slow,
            &read.viewer_hangs()[..]
        ),
        (&[31.0, 999.0, 1000.0][..], 3, &[1000.0][..]),
        "a viewer's hang with an earliest time of a second was counted as untimed, one \
         just under it wasn't, or one on the bar was kept as late"
    );
    let quoted = |first: &Option<String>, before: &str| {
        first.as_ref().is_some_and(|line| line.ends_with(before))
    };
    assert!(
        read.first_slow.is_none() && quoted(&read.first_viewer_slow, "before 31 ms"),
        "the first viewer's hang isn't the one kept, or was kept as his chord's: {:?} {:?}",
        read.first_slow,
        read.first_viewer_slow
    );
    let hangs = figure_of(&read, VIEWER_HANGS);
    let said = [
        "4 of the 4 openings over a viewer in the last hour hung, his chord's counted in \
         no part of this"
            .to_owned(),
        "1 took a second or more until usable, told so or by the earliest its line says, \
         the worst 1000 ms"
            .to_owned(),
        "3 were never told usable a second or more in, or behind a stall of 100 ms or \
         more, and said no earliest time of a second or more"
            .to_owned(),
        format!(
            "the first that said no such time: \"main quickshell[1]: launcher: opening \
             {past_it}\""
        ),
    ];
    assert_eq!(
        (hangs.now, &hangs.behind[..]),
        (Some(4.0), &said[..]),
        "a viewer's hangs aren't each counted once in their own figure"
    );
    let usable = usable_of(&read);
    let untimed = figure_of(&read, "launcher lines the hour couldn't time");
    let count = "0 openings in the last hour, chord or ask to its list drawn and its keys \
                 taken";
    assert_eq!(
        (usable.now, usable.behind[0].as_str(), untimed.now),
        (None, count, Some(0.0)),
        "an hour of a viewer's hangs alone moved a figure of his chord's"
    );
}

// A viewer's line is a hang from a second in, with an earliest time
// under a second or with none, and none a millisecond short of it
// where no stall held it.
#[test]
fn a_viewers_line_shut_a_second_in_is_a_hang_and_one_just_short_is_none() {
    let viewer = frame(", over mpv");
    let shut = |waited: u32| {
        format!(
            "not usable {waited} ms from the chord, its longest stall 0 ms, closed first; \
             not usable before 500 ms"
        )
    };
    let (short, at) = (shut(999), shut(1000));
    let no_time = "not usable 1000 ms from the chord, its longest stall 0 ms, closed first";
    let lines = journal(&[&viewer, &short, &viewer, &at, &viewer, no_time]);
    let read = crate::launcher::from(Some(0), &lines, "");
    assert_eq!(
        (read.viewer_untold, read.viewer_slow, &read.viewer_late[..]),
        (3, 2, &[500.0, 500.0][..]),
        "a viewer's line shut a second in wasn't counted as a hang, or one just short was"
    );
    assert_eq!(
        read.viewer_hangs(),
        Vec::<f64>::new(),
        "a viewer's hang with no time of a second or more was given one"
    );
    assert!(
        read.first_viewer_slow
            .as_ref()
            .is_some_and(|line| line.contains("not usable 1000 ms")),
        "the hang quoted isn't the line shut a second in: {:?}",
        read.first_viewer_slow
    );
}

// A viewer's opening the shell hung under for seconds raised nothing
// where the launcher later told it usable: it is a hang, counted with
// its time in the viewer's own figure and not in his chord's.
#[test]
fn a_viewers_line_a_second_or_more_until_usable_is_a_hang_of_its_own() {
    let (chord, viewer) = (frame(""), frame(", over mpv"));
    let lines = journal(&[
        &viewer,
        "presented 60 ms from the chord",
        "usable 4200 ms from the chord, its longest stall 4100 ms, 30 ms in: x",
        &chord,
        "usable 21 ms from the chord, its longest stall 0 ms",
        &viewer,
        "usable 107 ms from the chord, its longest stall 40 ms, 20 ms in: opening 13",
        &viewer,
        "not usable 3000 ms from the chord, its longest stall 0 ms, closed first; not \
         usable before 2400 ms",
        // A second is the line: one just under it is no hang.
        &viewer,
        "usable 999 ms from the chord, its longest stall 0 ms",
        &viewer,
        "usable 1000 ms from the chord, its longest stall 0 ms",
    ]);
    let read = crate::launcher::from(Some(0), &lines, "");
    assert_eq!(
        (&read.usable[..], &read.viewer[..], &read.viewer_late[..]),
        (
            &[21.0][..],
            &[4200.0, 107.0, 999.0, 1000.0][..],
            &[2400.0][..]
        ),
        "a viewer's line was counted among his chord's, or lost its time"
    );
    assert_eq!(
        (&read.viewer_hangs()[..], read.viewer_slow),
        (&[4200.0, 1000.0, 2400.0][..], 0),
        "a viewer's opening a second or more until usable wasn't taken as a hang, one \
         under a second was, or one timed was counted as untimed too"
    );
    let (usable, hangs) = (usable_of(&read), figure_of(&read, VIEWER_HANGS));
    assert_eq!(
        (usable.now, hangs.now),
        (Some(21.0), Some(3.0)),
        "a viewer's hang moved his chord's usable figure, or gave its own nothing"
    );
    let count = "1 openings in the last hour, chord or ask to its list drawn and its keys \
                 taken";
    let said = [
        "3 of the 5 openings over a viewer in the last hour hung, his chord's counted in \
         no part of this",
        "3 took a second or more until usable, told so or by the earliest its line says, \
         the worst 4200 ms",
    ];
    assert_eq!(
        (usable.behind[0].as_str(), &hangs.behind[..]),
        (count, &said.map(str::to_owned)[..]),
        "the usable figure counts a viewer's hang, or the viewer's figure doesn't say \
         how many hung and the worst"
    );
    let whose = "3 of the viewer's openings hung, a second or more until usable or never \
                 told usable that long in or behind a stall: each is counted in «launcher \
                 hangs under a viewer's command line» and in no figure of his chord's";
    assert!(
        usable.behind.iter().any(|line| line == whose),
        "the usable figure doesn't say where a viewer's hangs with a time are counted: {:?}",
        usable.behind
    );
}

// His chord's openings on screen and never said usable must show beside
// whole viewer's lines: a viewer's line the reader couldn't read is none
// of those that said whether one of his chord's could be used.
#[test]
fn his_chords_openings_that_never_said_usable_show_beside_a_viewers_lines() {
    let (chord, viewer) = (frame(""), frame(", over swayimg"));
    let lines = journal(&[
        &chord,
        "presented 20 ms from the chord",
        &chord,
        "presented 21 ms from the chord",
        &chord,
        "presented 22 ms from the chord",
        &viewer,
        "presented 50 ms from the chord",
        "usable 40 ms from the chord, its longest stall 0 ms",
        &viewer,
        "presented 51 ms from the chord",
        "not usable 500 ms from the chord, and then some other words",
        &viewer,
        "presented 52 ms from the chord",
        "usable 70000 ms from the chord, its longest stall 0 ms",
    ]);
    let read = crate::launcher::from(Some(0), &lines, "");
    assert_eq!(
        (
            read.opens.len(),
            read.viewer_shown.len(),
            read.viewer_unread
        ),
        (3, 3, 2),
        "a viewer's line on screen was counted as his chord's, or one the reader couldn't \
         read wasn't counted as a viewer's"
    );
    let said = "3 openings were on screen, and only 0 said whether they could be used";
    let usable = usable_of(&read);
    assert!(
        usable.behind.iter().any(|line| line == said),
        "a viewer's lines hid that his chord's openings never said whether they could be \
         used: {:?}",
        usable.behind
    );
}

// The launcher writes an opening's line on screen as niri answers and
// its usable line at a tick of its own watch, so under a hang niri's
// answer may come after: it is the viewer's all the same.
#[test]
fn a_viewers_line_on_screen_after_its_usable_line_is_still_the_viewers() {
    let viewer = frame(", over swayimg");
    let both = [
        &viewer,
        "usable 40 ms from the chord, its longest stall 0 ms",
        "presented 300 ms from the chord",
    ];
    let read = crate::launcher::from(Some(0), &journal(&both), "");
    assert_eq!(
        (&read.viewer_shown[..], &read.viewer[..], read.over_viewer),
        (&[300.0][..], &[40.0][..], None),
        "a viewer's line on screen written after its usable line was counted as his \
         chord's, or the frame's word outlived its two lines"
    );
}

// One shut before niri presented it writes no line on screen, so the
// frame's word waits for one: his chord's own frame ends it.
#[test]
fn a_viewers_opening_shut_before_it_was_on_screen_leaves_his_chords_lines_his() {
    let (chord, viewer) = (frame(""), frame(", over swayimg"));
    let lines = journal(&[
        &viewer,
        "not usable 300 ms from the chord, its longest stall 0 ms, closed first",
        &chord,
        "presented 20 ms from the chord",
        "usable 21 ms from the chord, its longest stall 0 ms",
    ]);
    let read = crate::launcher::from(Some(0), &lines, "");
    let opens: Vec<f64> = read.opens.iter().map(|(_, ms)| *ms).collect();
    assert_eq!(
        (&opens[..], read.viewer_shown.len(), &read.usable[..]),
        (&[20.0][..], 0, &[21.0][..]),
        "a viewer's word, kept for a line on screen that never came, took his chord's"
    );
    assert_eq!(
        (read.viewer_untold, read.untold.len()),
        (1, 0),
        "the viewer's shut line was counted as his chord's"
    );
}

// A frame's word of a viewer lapses for a line on screen a minute on,
// and ends at a frame's line that can't say what it was opened over;
// the figure on screen says so as the usable one does.
#[test]
fn a_viewers_word_lapses_for_a_line_on_screen_and_ends_at_a_frame_that_cant_say() {
    let line = |at: f64, said: &str| format!("{at} main quickshell[1]: launcher: opening {said}\n");
    let viewer = frame(", over mpv");
    let lines = [
        line(1.0, &viewer),
        line(62.0, "presented 44 ms from the chord"),
        line(100.0, &viewer),
        line(
            100.5,
            "took 52 ms to its frame, 9 ms working (searching 4), over mpv",
        ),
        line(101.0, "presented 45 ms from the chord"),
        line(101.2, "usable 20 ms from the chord"),
    ]
    .concat();
    let read = crate::launcher::from(Some(0), &lines, "");
    let opens: Vec<f64> = read.opens.iter().map(|(_, ms)| *ms).collect();
    assert_eq!(
        (&opens[..], read.viewer_shown.len(), &read.usable[..]),
        (&[44.0, 45.0][..], 0, &[20.0][..]),
        "a frame's word of a viewer held for a line on screen a minute on, or past a \
         frame's line that names no rows made"
    );
    let said = "1 of the lines of an opening's first frame named no rows made, so none \
                could say whether its opening was a viewer's, and each was read as his \
                chord's: the launcher's words there may have changed";
    let shown = figure_of(&read, "launcher open ms p99");
    assert!(
        shown.behind.iter().any(|line| line == said),
        "the figure on screen doesn't say a frame's line couldn't tell: {:?}",
        shown.behind
    );
}

// A viewer's time past the longest an opening is counted as taking was
// cut to it with no word, the cut time given as one measured.
#[test]
fn a_viewers_time_past_the_longest_is_read_as_that_and_said() {
    let viewer = frame(", over mpv");
    let lines = journal(&[
        &viewer,
        "presented 70000 ms from the chord",
        "not usable 90000 ms from the chord, its longest stall 0 ms; not usable before \
         80000 ms",
        // On screen past the longest and usable at once: one more past
        // it on screen than until usable, so each note's count is its own.
        &viewer,
        "presented 65000 ms from the chord",
        "usable 20 ms from the chord, its longest stall 0 ms",
    ]);
    let read = crate::launcher::from(Some(0), &lines, "");
    let past = |many: u8| {
        format!(
            ", {many} of them saying a time past 60 s, a hang's or a stepped clock's, each \
             read as that"
        )
    };
    let over = past(1);
    let shown = figure_of(&read, "launcher open ms p99");
    assert_eq!(
        shown.behind[1..],
        [format!(
            "2 more were a viewer's command line, not his chord's, and are counted apart, \
             held to no bar here: the slowest on screen in 60000 ms{}",
            past(2)
        )],
        "a viewer's time on screen past the longest was cut to it with no word"
    );
    let late = format!(
        "1 of those were never told usable and could have been no sooner than their lines \
         say, the latest 60000 ms{over}"
    );
    let (usable, hangs) = (usable_of(&read), figure_of(&read, VIEWER_HANGS));
    let worst = format!(
        "1 took a second or more until usable, told so or by the earliest its line says, \
         the worst 60000 ms{over}"
    );
    assert!(
        usable.now.is_none()
            && usable.behind.contains(&late)
            && hangs.now == Some(1.0)
            && hangs.behind.contains(&worst),
        "a viewer's earliest time past the longest was cut to it with no word, or gave \
         its own figure nothing: {:?} {:?}",
        usable.behind,
        hangs.behind
    );
}

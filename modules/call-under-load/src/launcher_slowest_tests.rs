//! The tests of which opening the reader keeps as the slowest on
//! screen and of what it takes from that opening's frame's line.

use super::{Frame, Slowest};
use crate::launcher::from;

/// A line of the shell's journal written at `at` s, the launcher
/// saying `said` of an opening.
fn line(at: &str, said: &str) -> String {
    format!("{at} main quickshell[1]: launcher: opening {said}\n")
}

/// A frame's line as the launcher writes one: `took` ms to its frame,
/// and `said` after the rows it made.
fn frame(took: &str, said: &str) -> String {
    format!(
        "took {took} ms to its frame, 19 ms working (searching 4), then 2 settling, 1 waiting \
         for a frame and 13 drawing it, 9 rows made (Capture 5, Windows 4){said}; 36 ms from \
         the chord, heard 1 ms after it"
    )
}

/// What the reader kept as the slowest of the journal's `lines`.
fn slowest(lines: &[String]) -> Option<Slowest> {
    from(Some(0), &lines.concat(), "").slowest
}

// On 15 December 2026 the hour's one opening, at 16:24:40Z, was the
// first since the shell started, into Capture: 35 ms to its frame and
// 59 on screen. A viewer's opening slower than it is no chord's, and
// one as slow after it doesn't take its place.
#[test]
fn the_slowest_of_his_chords_openings_is_kept_with_what_its_frames_line_said() {
    let kept = ", drawn from what was kept, at its size after 1 frames and 3 ms, into programs";
    let first = ", the first since the shell started, into Capture";
    let read = slowest(&[
        line("59070.0", &frame("12", kept)),
        line("59070.1", "presented 22 ms from the chord"),
        line("59080.0", &frame("35", first)),
        line("59080.2", "presented 59 ms from the chord"),
        line("59090.0", &frame("70", ", into programs, over swayimg")),
        line("59090.1", "presented 80 ms from the chord"),
        line("59095.0", "presented 59 ms from the chord"),
    ]);
    assert_eq!(
        read,
        Some(Slowest {
            at: 59080.2,
            shown: 59.0,
            frame: Some(Frame {
                took: 35.0,
                first: true,
                kept: false,
                into: Some("Capture".to_owned()),
            }),
        }),
        "the slowest opening kept isn't the first of his chord's slowest, or it lost what \
         its frame's line said"
    );
    let quick = slowest(&[
        line("59070.0", &frame("12", kept)),
        line("59070.1", "presented 22 ms from the chord"),
    ]);
    assert_eq!(
        quick.and_then(|one| one.frame),
        Some(Frame {
            took: 12.0,
            first: false,
            kept: true,
            into: Some("programs".to_owned()),
        }),
        "a frame's line saying it was drawn from what was kept, and not the first, read \
         otherwise"
    );
}

// A frame's line speaks of the one opening after it: not of one whose
// line on screen came a minute on, nor of a second line on screen, nor
// of a chord's opening once a viewer's frame's line came between.
#[test]
fn a_frames_line_is_no_word_of_an_opening_that_isnt_its_own() {
    let late = slowest(&[
        line("1000.0", &frame("35", "")),
        line("1060.5", "presented 70 ms from the chord"),
    ]);
    assert_eq!(
        late.map(|one| (one.shown, one.frame)),
        Some((70.0, None)),
        "a frame's line written over a minute before an opening's line on screen was \
         taken for that opening's"
    );
    let second = slowest(&[
        line("1000.0", &frame("35", "")),
        line("1000.1", "presented 20 ms from the chord"),
        line("1000.9", "presented 70 ms from the chord"),
    ]);
    assert_eq!(
        second.map(|one| (one.shown, one.frame)),
        Some((70.0, None)),
        "a frame's line spent by one line on screen was taken for the next opening's too"
    );
    let viewers = slowest(&[
        line("1000.0", &frame("35", "")),
        line("1001.0", &frame("70", ", over swayimg")),
        line("1001.1", "presented 80 ms from the chord"),
        line(
            "1001.2",
            "usable 90 ms from the chord, its longest stall 0 ms",
        ),
        line("1002.0", "presented 70 ms from the chord"),
    ]);
    assert_eq!(
        viewers.map(|one| (one.shown, one.frame)),
        Some((70.0, None)),
        "a chord's frame's line outlived a viewer's frame's line after it, or a viewer's \
         opening was kept as his chord's slowest"
    );
}

// What follows the rows made is read only there: a source named like
// the launcher's words, or the same words past the `;`, say nothing.
// A place's name comes from the shell's line, so it is said plain and
// short.
#[test]
fn a_frames_words_are_read_only_past_the_rows_it_made_and_a_place_is_said_plain() {
    let of = |said: &str| {
        slowest(&[
            line("1000.0", said),
            line("1000.1", "presented 70 ms from the chord"),
        ])
        .and_then(|one| one.frame)
    };
    let bare = Frame {
        took: 35.0,
        first: false,
        kept: false,
        into: None,
    };
    assert_eq!(
        of(
            "took 35 ms to its frame, 9 rows made (x, into nowhere, the first since the \
             shell started 9); 36 ms from the chord, into later, drawn from what was kept"
        ),
        Some(bare.clone()),
        "a source's name among the rows made, or words past the `;`, were read as the \
         frame's own"
    );
    assert_eq!(
        of("took 35 ms to its frame, 19 ms working"),
        Some(bare.clone()),
        "a frame's line that names no rows made said more than its time"
    );
    let long = "a".repeat(60);
    assert_eq!(
        of(&frame("35", &format!(", into \"b`{long}"))),
        Some(Frame {
            into: Some(format!("b{}", "a".repeat(39))),
            ..bare
        }),
        "a place's name kept a quote or a backtick of the line's, or ran past 40 characters"
    );
}

#[test]
fn the_slowest_is_said_in_one_line_with_its_clock_and_its_frame() {
    let mut one = Slowest {
        at: 59080.2,
        shown: 59.0,
        frame: Some(Frame {
            took: 35.0,
            first: true,
            kept: false,
            into: Some("Capture".to_owned()),
        }),
    };
    assert_eq!(
        one.said(),
        "the slowest, 59 ms, was on screen at 16:24:40 UTC: its frame's line says 35 ms to \
         its frame, the first since the shell started, into Capture, not drawn from what was \
         kept",
        "the slowest opening's line doesn't say when, its frame's time, that it was the \
         shell's first, or where it opened"
    );
    one.frame = Some(Frame {
        took: 12.5,
        first: false,
        kept: true,
        into: None,
    });
    // A day and three seconds past the epoch: the clock is the day's.
    one.at = 86_403.0;
    assert_eq!(
        one.said(),
        "the slowest, 59 ms, was on screen at 00:00:03 UTC: its frame's line says 12.5 ms to \
         its frame, drawn from what was kept",
        "an opening drawn from what was kept, into no named place, was said otherwise, or \
         its clock isn't the day's"
    );
    one.frame = None;
    assert_eq!(
        one.said(),
        "the slowest, 59 ms, was on screen at 00:00:03 UTC: no frame's line of its own was \
         read before it",
        "an opening with no frame's line read before it didn't say so"
    );
}

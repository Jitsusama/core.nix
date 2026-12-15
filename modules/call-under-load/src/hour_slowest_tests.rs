//! The tests of the note that names the hour's slowest opening on
//! screen, read from a journal's lines through to the figure.

use super::tests::figure_of;

/// The figure on screen of an hour whose journal held one frame's line
/// and then an opening on screen in `ms`.
fn shown(ms: &str) -> super::Measure {
    let line = |at: &str, said: &str| format!("{at} main quickshell[1]: launcher: {said}\n");
    let lines = [
        line(
            "59080.0",
            "opening took 35 ms to its frame, 19 ms working (searching 4), then 2 settling, \
             1 waiting for a frame and 13 drawing it, 9 rows made (Capture 9), the first \
             since the shell started, into Capture; 36 ms from the chord, heard 1 ms after it",
        ),
        line(
            "59080.2",
            &format!("opening presented {ms} ms from the chord"),
        ),
    ];
    let read = crate::launcher::from(Some(0), &lines.concat(), "");
    figure_of(&read, "launcher open ms p99")
}

// On 15 December 2026 the hour's one opening read 59 ms against 50 and
// the figure said only «1 openings»: which opening, that it was the
// shell's first, and that 35 of the 59 were to its frame took its owner
// three reads of the shell's journal to say.
#[test]
fn an_hour_past_its_bar_on_screen_names_its_slowest_opening() {
    let late = shown("59");
    assert_eq!(
        (late.now, late.target),
        (Some(59.0), 50.0),
        "the hour's one opening isn't its figure on screen, held to 50 ms"
    );
    assert_eq!(
        late.behind,
        [
            "1 openings in the last hour, chord or ask to on screen",
            "the slowest, 59 ms, was on screen at 16:24:40 UTC: its frame's line says 35 ms \
             to its frame, the first since the shell started, into Capture, not drawn from \
             what was kept",
        ],
        "an hour past its bar on screen doesn't name its slowest opening, when it was and \
         what its frame's line said"
    );
}

#[test]
fn an_hour_on_its_bar_on_screen_names_no_opening() {
    let on = shown("50");
    assert_eq!(
        (on.now, &on.behind[..]),
        (
            Some(50.0),
            &["1 openings in the last hour, chord or ask to on screen".to_owned()][..]
        ),
        "an hour whose slowest opening was on the bar named it as one past it"
    );
}

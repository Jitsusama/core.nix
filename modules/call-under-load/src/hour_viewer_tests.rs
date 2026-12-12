//! The tests of the figure of a viewer's hangs by what the reader kept,
//! with no journal's lines: what it reads as with none, with a journal
//! not read whole, and what its notes say of lines from outside.

use super::tests::figure_of;
use super::{Opened, VIEWER_HANGS};

#[test]
fn an_hour_with_no_viewers_hang_reads_none_on_target_and_names_who_keeps_it() {
    let hangs = figure_of(&Opened::default(), VIEWER_HANGS);
    assert_eq!(
        (hangs.now, hangs.target, hangs.lower_is_better, hangs.owner),
        (Some(0.0), 0.0, true, "Y2YBTS"),
        "an hour read whole with no viewer's hang isn't none against none, lower the \
         better, or answers to another than the viewer's command line's keeper"
    );
    assert_eq!(
        hangs.behind,
        [
            "0 of the 0 openings over a viewer in the last hour hung, his chord's counted in \
          no part of this"
        ],
        "an hour with no viewer's hang said more than its count"
    );
}

// A journal that wasn't read whole and shows no hang can't say there
// were none: read as none on target, it would close a row a hang it
// never read should hold open.
#[test]
fn a_journal_not_read_whole_reads_no_viewers_hang_as_unread_and_a_hang_as_one() {
    let unread = Some("journalctl ended with code 1: no".to_owned());
    let none = figure_of(
        &Opened {
            unread: unread.clone(),
            passed_over: 2,
            ..Opened::default()
        },
        VIEWER_HANGS,
    );
    assert_eq!(
        none.now, None,
        "a journal not read whole that showed no viewer's hang read as none on target"
    );
    assert_eq!(
        none.behind[1..],
        [
            "the shell's journal wasn't read whole: journalctl ended with code 1: no",
            "2 of the lines journalctl gave didn't read as the launcher's own",
        ],
        "the figure of a viewer's hangs doesn't say why it is unread, or how many lines \
         the reader took for no opening's"
    );
    let one = figure_of(
        &Opened {
            unread,
            viewer: vec![4200.0],
            ..Opened::default()
        },
        VIEWER_HANGS,
    );
    assert_eq!(
        (one.now, one.behind.last().map(String::as_str)),
        (
            Some(1.0),
            Some("the shell's journal wasn't read whole: journalctl ended with code 1: no")
        ),
        "a hang read from a journal not read whole wasn't counted, or was said with no \
         word that more may have gone unread"
    );
}

// One of a viewer's lines the reader couldn't read may have been a
// hang: an hour that shows none beside one can't say there were none.
#[test]
fn a_viewers_line_that_didnt_read_leaves_no_hang_unread_and_one_counted() {
    let unread = Opened {
        viewer_unread: 1,
        ..Opened::default()
    };
    let none = figure_of(&unread, VIEWER_HANGS);
    assert_eq!(
        (none.now, none.behind.last().map(String::as_str)),
        (
            None,
            Some(
                "1 more of a viewer's lines gave no time the hour could read, and are \
                 counted in «launcher lines the hour couldn't time»"
            )
        ),
        "an hour where a viewer's line didn't read said no viewer's opening hung, or \
         didn't say the line"
    );
    let one = figure_of(
        &Opened {
            viewer: vec![1000.0],
            ..unread
        },
        VIEWER_HANGS,
    );
    assert_eq!(
        one.now,
        Some(1.0),
        "a hang read beside a viewer's line that didn't read wasn't counted"
    );
}

#[test]
fn a_line_from_outside_the_launcher_has_its_own_quotes_turned_in_the_note() {
    let hangs = figure_of(
        &Opened {
            viewer_untold: 1,
            viewer_slow: 1,
            first_viewer_slow: Some("its longest stall 2960 ms, 40 ms in: a \"b\" `c`".to_owned()),
            ..Opened::default()
        },
        VIEWER_HANGS,
    );
    assert_eq!(
        hangs.behind.last().map(String::as_str),
        Some(
            "the first that said no such time: \"its longest stall 2960 ms, 40 ms in: a 'b' 'c'\""
        ),
        "a quote in a line from outside the launcher ends the note's own, or opens code \
         in the card"
    );
}

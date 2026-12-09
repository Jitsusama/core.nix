//! A path from outside is said alike wherever it is said: plain, whole
//! and laid out as the list of stops lays its words out.

use terminal_kit::layout::spaced;

use super::super::{Beside, Typed, line, unfound, unseen};
use super::typed;

/// A path with why, as whoever left a file among the stops may shape
/// its name: runs of blanks, a tab, an escape, and a joiner the
/// terminal kit keeps from a terminal though it breaks no journal
/// line.
const PADDED: &str = "/state/stops/a  \t b\u{1b}[2K\u{34f}c    d.json: Is  a directory";

/// [`PADDED`] as it is said.
const CLOSED: &str = "/state/stops/a b [2Kc d.json: Is a directory";

#[test]
fn what_went_unread_is_said_plain_as_a_stop_that_may_stand() {
    assert_eq!(
        unseen("/state/stops/a\u{1b}[2K\nb.json: Is a directory\r\u{202e}(os error 21)"),
        "a stop that couldn't be read here may stand \
         (/state/stops/a [2K b.json: Is a directory (os error 21))",
        "a path and why it couldn't be read are said whole on one line, with nothing \
         in them that moves a terminal or turns the line around"
    );
    let long = format!("/state/stops/{}.json: Is a directory", "a".repeat(500));
    assert_eq!(
        unseen(&long),
        format!("a stop that couldn't be read here may stand ({long})"),
        "and whole however long the path is, so the record can be found by it"
    );
    assert_eq!(
        (
            unfound(Some("a.json: torn"), "the resume is kept".to_owned()),
            unfound(None, "the resume is kept".to_owned()),
        ),
        (
            "a stop that couldn't be read here may stand (a.json: torn); the resume is kept"
                .to_owned(),
            "the resume is kept".to_owned(),
        ),
        "a resume that found no stop says it first, before what it says of the resume \
         kept, and where nothing went unread says only that"
    );
}

#[test]
fn a_path_padded_with_blanks_is_said_closed_as_the_list_of_stops_draws_it() {
    let said = unseen(PADDED);
    assert_eq!(
        (said.as_str(), spaced(&said)),
        (
            format!("a stop that couldn't be read here may stand ({CLOSED})").as_str(),
            said.clone()
        ),
        "what the list, the journal and a resume that found no stop say of a path \
         closes each run of blanks in it to one and leaves out what the terminal \
         kit keeps from a terminal, so the kit, which draws the list, changes \
         nothing of it"
    );
    let beside = Beside {
        unread: Some(PADDED.to_owned()),
        unpaused: Some(PADDED.to_owned()),
        ..Beside::default()
    };
    let ids = ["stop-all-1".to_owned()];
    let left = [format!("{PADDED} frozen")];
    let said = line(&Typed {
        unplanned: Some(PADDED),
        beside: &beside,
        ..typed(&ids, &[], &left)
    });
    assert_eq!(
        (said.matches(CLOSED).count(), said.contains("  ")),
        (4, false),
        "a typed resume's line says it so too, in what is left, in why no plan was \
         read, in what a stop paused that went unread and in the stop that may \
         stand: {said:?}"
    );
}

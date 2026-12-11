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
const CLOSED: &str = "/state/stops/a b [2K c d.json: Is a directory";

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
         closes each run of blanks in it to one and has a blank where the terminal \
         kit keeps a character from a terminal, so the kit, which draws the list, \
         changes nothing of it"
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

#[test]
fn what_stood_between_two_words_of_a_path_never_joins_them_and_the_kit_changes_none() {
    let rows = [
        // A filler the kit keeps from a terminal, one character from a
        // record's own name.
        (
            "/s/stop-all-1\u{3164}.json: torn",
            "/s/stop-all-1 .json: torn",
        ),
        // Blanks that are no space, each alone.
        (
            "/s/a\u{a0}b\u{2800}c\u{115f}d.json: torn",
            "/s/a b c d.json: torn",
        ),
        // A soft hyphen and the selectors, which the kit lets by and
        // nothing draws, each one character from a record's own name:
        // each selector that stands alone and both ends of each run
        // of them that pineapple names.
        (
            "/s/stop-all-1\u{ad}.json: torn",
            "/s/stop-all-1 .json: torn",
        ),
        (
            "/s/stop-all-1\u{fe0f}.json or stop-all-1\u{e0100}.json: torn",
            "/s/stop-all-1 .json or stop-all-1 .json: torn",
        ),
        (
            "/s/stop-all-1\u{fe00}.json or stop-all-1\u{e01ef}.json: torn",
            "/s/stop-all-1 .json or stop-all-1 .json: torn",
        ),
        (
            "/s/stop-all-1\u{180b}.json or stop-all-1\u{180d}.json: torn",
            "/s/stop-all-1 .json or stop-all-1 .json: torn",
        ),
        (
            "/s/stop-all-1\u{180c}.json or stop-all-1\u{180f}.json: torn",
            "/s/stop-all-1 .json or stop-all-1 .json: torn",
        ),
        // The filler of a Hangul vowel, which the kit lets by to shape
        // that script and nothing draws after a letter of another.
        (
            "/s/stop-all-1\u{1160}.json: torn",
            "/s/stop-all-1 .json: torn",
        ),
        // A word that draws nothing between two blanks: a mark with no
        // letter to be drawn onto.
        ("/s/a \u{301} b.json: torn", "/s/a b.json: torn"),
        // England's flag, whose tags the kit lets by where they spell
        // it, and a joiner the kit leaves to shape a script: a journal
        // line keeps neither.
        (
            "/s/\u{1f3f4}\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}x.json: torn",
            "/s/\u{1f3f4} x.json: torn",
        ),
        ("/s/a\u{200d}b.json: torn", "/s/a b.json: torn"),
        // A blank at either end.
        (" /s/a.json: torn\t", "/s/a.json: torn"),
    ];
    for (path, told) in rows {
        let said = unseen(path);
        assert_eq!(
            (said.as_str(), spaced(&said)),
            (
                format!("a stop that couldn't be read here may stand ({told})").as_str(),
                said.clone()
            ),
            "{path:?} is said with one space wherever a blank of any kind, a character \
             kept from a terminal, one never drawn or a word that draws nothing stood, \
             and none at either end, so a name such a character parts from a record's \
             isn't said as the record's, and the kit, which draws the list, changes \
             nothing of it"
        );
    }
}

#[test]
fn no_character_is_taken_from_between_two_words_of_a_path_without_a_blank_left() {
    // Every character of the three planes that hold one that is no
    // letter of a script and not for private use, the first two and
    // the fourteenth, each inside a record's name of its own, a
    // thousand or so names to a path so the walk stays short.
    let every: Vec<char> = (0..0x2_0000)
        .chain(0xE_0000..0xF_0000)
        .filter_map(char::from_u32)
        .collect();
    let mut joined = Vec::new();
    for some in every.chunks(1024) {
        let record = |between: &char| format!("stop-all-1{between}.json");
        let names: Vec<String> = some.iter().map(record).collect();
        let said = unseen(&names.join(" | "));
        let told: Vec<&str> = said
            .strip_suffix(')')
            .and_then(|said| said.split_once('('))
            .map_or_else(Vec::new, |(_, told)| told.split(" | ").collect());
        if spaced(&said) != said || told.len() != names.len() {
            joined.push((some[0], some[some.len() - 1]));
            continue;
        }
        joined.extend(
            some.iter()
                .zip(names.iter().zip(told))
                .filter(|(_, (name, told))| *told != "stop-all-1 .json" && told != name)
                .map(|(between, _)| (*between, *between)),
        );
    }
    assert!(
        joined.is_empty(),
        "whatever one character of those planes stands inside a record's name, it \
         is said as a blank or it is said, so the name is never said by the \
         record's own characters, and the kit changes nothing of what is said; the \
         characters, or the first and last of \
         a path that came apart, of which that isn't so: {joined:?}"
    );
}

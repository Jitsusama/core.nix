//! What the journal is told of what a stop paused here that a look
//! couldn't read: once in the hour whether or not a stop stands, since
//! the look knows no stop for it, and its end.

use std::path::PathBuf;

use super::held::{failing, fails, told_of};
use super::*;
use crate::pause::standing::unpaused;
use crate::pause::{Unpaused, listed};

/// What a pause's record that gave none is told as being of.
const UNPAUSED: &str = "pause's record";

/// What is said once each record of a pause reads.
const READ_AGAIN: &str = "no record of what a stop paused here is left unread";

/// A look at which no stop stood and a pause's record went unread.
fn unread() -> Tended {
    Tended {
        unheld: vec![fails(UNPAUSED)],
        ..Tended::default()
    }
}

#[test]
fn a_pause_left_unread_is_told_once_in_the_hour_though_no_stop_stands_and_its_end_is_said() {
    let mut tending = Tending::default();
    assert_eq!(
        tending.lines(&unread(), 0),
        vec![told_of(UNPAUSED, 1)],
        "a look that couldn't read what a stop paused says so, as a warning"
    );
    assert_eq!(
        tending.lines(&unread(), MINUTE),
        Vec::<String>::new(),
        "the look after says nothing of it, though it found no stop standing: \
         what was told of it is kept from look to look all the same"
    );
    assert_eq!(
        tending.lines(&Tended::default(), 2 * MINUTE),
        vec![READ_AGAIN.to_owned()],
        "the look that reads each says so, with no stop standing and no starts asked"
    );
    assert_eq!(
        tending.lines(&Tended::default(), 3 * MINUTE),
        Vec::<String>::new(),
        "and says it once"
    );
}

#[test]
fn a_pause_that_reads_again_is_said_to_though_a_stops_record_cant_be_written() {
    let mut tending = Tending::default();
    tending.lines(&failing(&[UNPAUSED, "record"]), 0);
    assert_eq!(
        tending.lines(&failing(&["record"]), MINUTE),
        vec![READ_AGAIN.to_owned()],
        "what a look reads of each pause rests on nothing it writes, so its end \
         is said at a look that couldn't write a standing stop's record"
    );
}

#[test]
fn a_pause_left_unread_is_told_once_across_its_stops_resume() {
    let mut tending = Tending::default();
    assert_eq!(
        tending.lines(&failing(&[UNPAUSED]), 0),
        vec![told_of(UNPAUSED, 1)],
        "told while another stop stands"
    );
    assert_eq!(
        tending.lines(&unread(), MINUTE),
        Vec::<String>::new(),
        "that stop's resume, which starts the rest afresh, doesn't have it told again"
    );
    // Every look reads each pause, whatever of the stops it couldn't,
    // so a stop's own record left unread keeps no end of this back.
    let passed_by = Tended {
        left_unread: true,
        unheld: vec![fails("stop's record")],
        ..Tended::default()
    };
    assert_eq!(
        tending.lines(&passed_by, 2 * MINUTE),
        vec![READ_AGAIN.to_owned(), told_of("stop's record", 1)],
        "a look that reads each pause says so, though it left a stop's own record \
         unread, which holds every other end back"
    );
    assert_eq!(
        tending.lines(&Tended::default(), 3 * MINUTE),
        vec!["no stop's own record is left unread".to_owned()],
        "and it is said once: the look that leaves no record unread ends that alone"
    );
}

#[test]
fn the_warning_of_a_pause_unread_says_whole_what_went_unread_and_what_ends_it() {
    let records = |unread: &[&str]| unread.iter().map(|one| (*one).to_owned()).collect();
    let told = |folder: Option<&str>, unread: &[&str]| {
        let unread = Unpaused {
            folder: folder.map(str::to_owned),
            records: records(unread),
        };
        unpaused(&unread).map(|unheld| (unheld.what, unheld.why))
    };
    let of_records = |named: &str| {
        let why = format!(
            "couldn't read what a stop paused here ({named}); no look holds for that stop \
             or undoes what it paused, or keeps afresh what a stop said here pauses with \
             none kept, until it reads, so what it froze, stopped or refused \
             here may stay so once its stop is resumed; it is read again at each look, and \
             a file that will never read ends this once it is taken away, which undoes \
             nothing, and has the next look keep afresh, and hold by, what a stop said \
             here that stands pauses with none kept"
        );
        Some((UNPAUSED.to_owned(), why))
    };
    let of_folder = |named: &str| {
        let why = format!(
            "couldn't list what stops paused here {named}; no look holds for any stop \
             whose record there it didn't come to, or undoes what that stop paused, or \
             keeps afresh what a stop said here pauses with none kept, until \
             the folder lists whole, so what such a stop froze, stopped or refused here \
             may stay so once it is resumed; it is listed again at each look, and taking \
             a file away from it is no way out"
        );
        Some((UNPAUSED.to_owned(), why))
    };
    assert_eq!(
        [
            told(None, &[]),
            told(None, &["/p/a\nb \u{34f}  c.json:  torn"]),
            told(
                None,
                &["/p/a.json: torn", "/p/b.json: torn", "/p/c.json: torn"]
            ),
        ],
        [
            None,
            of_records("/p/a b c.json: torn"),
            of_records("/p/a.json: torn, and 2 more"),
        ],
        "nothing where each read; one record named alone, made plain with each \
         run of blanks in it closed; of several the first named and the rest \
         counted, with what ends it for a file"
    );
    assert_eq!(
        [
            told(Some("/p:  Permission\tdenied"), &[]),
            told(Some("/p: Input/output error"), &["/p/a.json: torn"]),
        ],
        [
            of_folder("(/p: Permission denied)"),
            of_folder("(/p: Input/output error), nor read 1 of the records it did list"),
        ],
        "a folder that didn't list whole is named ahead of any record, as any \
         stop's may be among what it didn't come to, and taking a file away is \
         said to be no way out of that"
    );
}

#[test]
fn a_listing_of_pauses_cut_short_keeps_what_it_gave_and_the_error_that_cut_it() {
    let file = |name: &str| Ok(PathBuf::from(name));
    let (whole, uncut) =
        listed([file("/p/b.json"), file("/p/.lock"), file("/p/a.json")].into_iter());
    assert!(
        whole == [PathBuf::from("/p/a.json"), PathBuf::from("/p/b.json")] && uncut.is_none(),
        "a listing that ends gives its records in their names' order, and no \
         error: {whole:?} {uncut:?}"
    );
    let failing = [
        file("/p/b.json"),
        Err(io::Error::other("the disk failed")),
        file("/p/a.json"),
    ];
    let (before, cut) = listed(failing.into_iter());
    assert!(
        before == [PathBuf::from("/p/b.json")]
            && cut.as_ref().map(ToString::to_string).as_deref() == Some("the disk failed"),
        "a listing that fails part-way gives what came before and the error, and \
         asks for nothing after: {before:?} {cut:?}"
    );
}

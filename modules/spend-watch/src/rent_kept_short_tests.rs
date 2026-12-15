//! What a pass tells the journal as it meets the samples file shorter
//! than its reading from the start was held to, and what comes of it
//! by what of the last sample stands.

use super::odd_tests::{a_line, lines};
use super::said_tests::{
    AGAIN, AHEAD_OF, HELD, PAST, STANDS, Told, freed, heard, heard_under_a_stamp_ahead, held_at,
    left, let_go, within,
};
use super::tests::{NOW, add, renting_at};
use super::*;

/// What a pass says as it meets the file holding `to` bytes, fewer
/// than the `from` its reading from the start was last held to, where
/// that reading goes on, and what `comes` of it by the mark.
fn met_short(from: u64, to: u64, comes: &str) -> String {
    format!(
        "the machines' samples file samples is met holding {to} bytes, fewer than the {from} \
         its reading from the start was last held to: it was cut short or written anew \
         inside that reading; {comes}"
    )
}

/// What comes of a file met holding `to` bytes under a last sample
/// stamped ahead: where the stamp is let go, by a line's end.
fn let_go_past(to: u64) -> String {
    format!(
        "the last sample counted is stamped ahead of the clock: while it stays ahead it is \
         let go for the first line that ends past {to} bytes, so a sample on that line or \
         after may be one counted before"
    )
}

// A file cut and written again inside a reading from the start is
// said by the length it has then, as it is counted by it: five lines
// read again a line at a pass, cut to the first after one pass, then
// grown by what it held. The pass that meets it short lowers the
// length kept, so the sample that lets the stamp go lies past it,
// though the file held it as the reading began, and seventy to
// fifty-five is counted a second time. The line says «past» with what
// the length can't know, and no case heard it: every case that lowers
// the length took without a journal (round 000448, F1). The pass that
// lowers the length says so, from what to what, since it alone knows
// the file was cut: said by the later line alone, a healthy recovery
// and a second count read the same (round 000454, F21, F2). Cut inside
// a line, the sample lies within the lowered length, and the line
// says that number (F9). The month is a second count kept on purpose:
// the watch can't know the writer wrote again what it held (F11).
// The stamp is let go by where a line ends, so the line says that,
// where «a sample taken past» the length pointed away from the
// sample cut through; and a file met short a second time is said by
// the length it was last held to, not as the one the reading began
// over, which only the first is (round 000457, F2, F6, F8, F11, F17).
// Cut twice and grown by a line the stamp is let go at, nothing is
// counted again: the month stays at its one count.
#[test]
fn a_file_cut_and_grown_again_inside_a_reading_is_said_by_the_length_it_has() {
    let five = lines(&[85.0, 70.0, 55.0, 40.0, 25.0]);
    let ending = lines(&[70.0]);
    let (half, rest) = ending.split_at(ending.len() / 2);
    let at_a_line = heard_under_a_stamp_ahead(&[
        (true, five.clone(), a_line()),
        (true, lines(&[85.0]), MOST),
        (false, lines(&[70.0, 55.0]), MOST),
    ]);
    let inside_a_line = heard_under_a_stamp_ahead(&[
        (true, five.clone(), a_line()),
        (true, lines(&[85.0]) + half, MOST),
        (false, rest.to_owned() + &lines(&[55.0]), MOST),
    ]);
    let twice = heard_under_a_stamp_ahead(&[
        (true, five, a_line()),
        (true, lines(&[85.0, 70.0, 55.0]), a_line()),
        (true, lines(&[85.0, 70.0]), MOST),
        (false, lines(&[55.0]), MOST),
    ]);
    let half = u64::try_from(half.len()).expect("half a line's length is a count of bytes");
    let forgot = || (Ok(0), left(AGAIN.0, 2 * a_line(), AGAIN.1, AHEAD_OF));
    let short = |from: u64, to: u64| {
        let said = met_short(from * a_line(), to, &let_go_past(to));
        (Ok(0), vec![said])
    };
    let wanted = |to: u64, after: &str| {
        let first = (Ok(1), vec![freed(a_line(), after)]);
        (vec![forgot(), short(5, to), first], 1.75)
    };
    let first = (Ok(0), vec![freed(2 * a_line(), PAST)]);
    let cut_twice = vec![
        forgot(),
        short(5, 3 * a_line()),
        short(3, 2 * a_line()),
        first,
    ];
    assert_eq!(
        (at_a_line, inside_a_line, twice),
        (
            wanted(a_line(), PAST),
            wanted(a_line() + half, &within(a_line() + half)),
            (cut_twice, 0.875)
        ),
        "a file cut and grown again inside a reading from the start wasn't said as it \
         was met short, by where a line ends and by the length it was last held to, or \
         its first sample wasn't said by the length it has, with what that length can't \
         know, as it counted seventy to fifty-five a second time"
    );
}

/// A fresh history under a clock that is right, five lines read a
/// line at a pass and the file then cut to its first: what each pass
/// did and said, the lowered length kept from being written for the
/// first so many `failing` after the cut.
fn cut_under_a_last_sample_that_stands(failing: usize) -> Vec<Told<Result<usize, bool>>> {
    let dir = tempfile::tempdir().expect("a folder is made");
    let renting = renting_at(&dir.path().join("samples.jsonl"));
    let history = History::memory();
    let five = lines(&[70.0, 55.0, 40.0, 25.0, 10.0]);
    add(&renting.samples, five.as_bytes());
    let pass = |most: u64| {
        let (did, said) = heard(&history, &renting, |say| {
            took(&history, &renting, NOW, most, say)
        });
        (did.map_err(|why| why.ends_with(HELD)), said)
    };
    let mut passes = vec![pass(a_line())];
    std::fs::write(&renting.samples, lines(&[70.0])).expect("the samples are cut");
    if failing > 0 {
        held_at(&history, ANEW);
        passes.extend((0..failing).map(|_| pass(MOST)));
        let_go(&history);
    }
    passes.extend([pass(MOST), pass(MOST)]);
    passes
}

// Under a last sample that stands, which is the watch's usual state,
// every sample at or before it is passed over, so nothing past the
// cut can be counted twice and no line of a first sample follows.
// The line said there that a sample past the cut «may be one counted
// before», and sent whoever read the journal to look for a second
// count that this state rules out; no case heard it, every one that
// did sitting under a stamp ahead (round 000457, F1, F7, F14, F15).
// It is said once the lowered length is kept and not before, so a
// pass whose history can't be written says nothing and the one that
// keeps it says it: said first, a failing pass said it every pass,
// and nothing held the order (F9).
#[test]
fn a_file_met_short_under_a_last_sample_that_stands_says_no_second_count_once_kept() {
    let quiet = || (Ok(0), Vec::new());
    let failed = || (Err(true), Vec::new());
    let short = || {
        let said = met_short(5 * a_line(), a_line(), STANDS);
        (Ok(0), vec![said])
    };
    assert_eq!(
        (
            cut_under_a_last_sample_that_stands(0),
            cut_under_a_last_sample_that_stands(2)
        ),
        (
            vec![quiet(), short(), quiet()],
            vec![quiet(), failed(), failed(), short(), quiet()]
        ),
        "a file met short under a last sample that stands was told a second count may \
         come, or wasn't said met short once, by the pass that kept its lowered length"
    );
}

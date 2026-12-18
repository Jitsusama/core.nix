//! The cases of the held counts made again before a yes stands past
//! a move of main: which moves bring the count, and what each
//! answer of it does to the yes.

use std::cell::RefCell;
use std::fs;

use super::tests::{moved, stopped_as};
use super::*;
use crate::ready::merged::held::FIGURES;

/// What became of a yes past a move of main: whether it stood, what
/// the head was told, whether each count asked was of the head at
/// the main that is, and the word the move is kept under.
type Became = (bool, Vec<String>, Vec<bool>, Option<&'static str>);

/// What becomes of the yes of a head that moves `on_head` past a
/// main that moved `on_main`, where the held counts made again
/// answer `answer` of the word "counted": the mains' names read as
/// AT and IS.
fn stood_past(
    name: &str,
    on_main: &[&str],
    on_head: &[&str],
    answer: fn(String) -> Counted,
) -> Became {
    let (repo, at, is, head) = moved(name, &[], on_main, on_head);
    let plain = |line: &str| line.replace(short(&at), "AT").replace(short(&is), "IS");
    let (asked, told) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let count = |commit: &str, main: &str| {
        asked.borrow_mut().push(commit == head && main == is);
        answer("counted".to_owned())
    };
    let past = Past::of_in(&repo, &head);
    let said = past.said_by(
        &at,
        &is,
        &|line| told.borrow_mut().push(plain(line)),
        &count,
    );
    let on = past.stood.borrow().as_ref().map(|stood| stood.on);
    let _ = fs::remove_dir_all(&repo);
    (said.is_some(), told.into_inner(), asked.into_inner(), on)
}

// As on 18 December: #15215 lowered the figure of repeated lines
// from 36943 to 36315 under weighings whose heads it never touched,
// and each yes stood past it by paths, with nothing counted.
#[test]
fn a_yes_stands_past_a_move_of_the_held_figures_only_once_the_counts_are_made_again() {
    for (name, on_main, on_head) in [
        ("counts-main", &[FIGURES][..], &["modules/c.nix"][..]),
        ("counts-head", &["modules/b.nix"][..], &[FIGURES, "c"][..]),
    ] {
        assert_eq!(
            stood_past(name, on_main, on_head, Counted::Stands),
            (true, vec!["counted".to_owned()], vec![true], Some(YES)),
            "a yes stood past a main that moved {on_main:?} under a head that moves \
             {on_head:?} with the held counts not made again at what the head lands as \
             on the main that is, or what they say wasn't told"
        );
    }
}

#[test]
fn a_head_that_lands_over_a_held_count_past_a_move_of_the_figures_is_stopped_and_told() {
    assert_eq!(
        stood_past("counts-crossed", &[FIGURES], &["c"], Counted::Crossed),
        (
            false,
            stopped_as(
                "the held counts, made again at what the head lands as on it, stop the \
                 yes: counted"
            ),
            vec![true],
            Some(STOPPED)
        ),
        "a yes stood though the head lands over a held count it raises, or the head \
         wasn't told what the counts said, or the move isn't kept as a stop"
    );
}

#[test]
fn a_count_that_cant_be_made_stops_only_the_yes_of_a_head_that_moves_the_figures() {
    assert_eq!(
        stood_past("counts-unmade-main", &[FIGURES], &["c"], Counted::Unmade),
        (
            true,
            vec![
                "counted; the yes stands uncounted, and the run on the main that holds \
                 the merge counts them"
                    .to_owned()
            ],
            vec![true],
            Some(YES)
        ),
        "a yes didn't stand, or stood unsaid, where main alone moved the figures and \
         the counts couldn't be made"
    );
    assert_eq!(
        stood_past(
            "counts-unmade-head",
            &["modules/b.nix"],
            &[FIGURES],
            Counted::Unmade
        ),
        (
            false,
            stopped_as(
                "counted; the head moves the figures every head is held to, so no yes \
                 stands uncounted for it"
            ),
            vec![true],
            Some(STOPPED)
        ),
        "a yes stood uncounted for a head that moves the figures every head is held \
         to, or the head wasn't told why it didn't"
    );
}

#[test]
fn a_move_of_main_that_leaves_the_held_figures_alone_has_no_count_made() {
    let beside = format!("{FIGURES}.orig");
    assert_eq!(
        stood_past(
            "counts-none",
            &["modules/b.nix", beside.as_str()],
            &["c"],
            Counted::Crossed
        ),
        (true, vec![], vec![], Some(YES)),
        "the held counts were made again past a move that left the figures alone, \
         under a head that doesn't move them, or their answer stopped its yes"
    );
}

//! What starts a failure's hour afresh in the journal though no give
//! worked: the carrier's note taking its write at last, and a machine
//! let go unasked. Until each did, the same failure met again within
//! the hour, in the same words, went untold.

use std::fs;

use pineapple::pause::carry::{AGAIN_MOST_MS, Looking};

use super::super::again::C1;
use super::super::carry::{heard, keep};
use super::super::realms::NO_LINKS;
use super::super::{machine, resumed, scratch};
use super::look;

#[test]
fn a_note_that_takes_its_write_at_last_is_told_and_its_failure_is_told_afresh() {
    let state = scratch("look-afresh-note");
    let mut here = machine();
    let mut looking = Looking::default();
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let way = state.join(format!("carried/{C1}.new"));
    let block = || fs::create_dir_all(&way).expect("a folder in the way of the note's write");
    block();
    let gave = format!("gave mac the stop {C1}");
    let unnoted = format!(
        "<4>couldn't note what was given or tried of the stop {C1}: the state folder's \
         carried/ took no write, so it is kept in mind until that takes one, and a restart \
         before then may leave a stop, a resume or an end ungiven, or a copy refused as \
         sent before the last: Is a directory (os error 21)"
    );
    let told = [10, 20].map(|at| look(&mut looking, &state, at, &mut here));
    assert_eq!(
        told,
        [vec![gave.clone(), unnoted.clone()], vec![]],
        "a note that takes no write is told of once, as the note's failure and no \
         give's, and not at the look after while it fails the same way"
    );
    fs::remove_dir(&way).expect("the way cleared");
    let told = [30, 40].map(|at| look(&mut looking, &state, at, &mut here));
    assert_eq!(
        told,
        [
            vec![format!(
                "noted what was given or tried of the stop {C1} as it stands, so it is \
                 kept in mind no longer"
            )],
            vec![]
        ],
        "the look that writes what was kept in mind says so, once"
    );
    // Heard again, so the Mac is given the stop as it now reads, and
    // the note of that takes no write either.
    block();
    keep(&state, C1, &heard("slack:C1:2.000000"));
    assert_eq!(
        look(&mut looking, &state, 50, &mut here),
        [gave, unnoted],
        "the note failing again within the hour, in the same words, is told: its hour \
         began afresh when it took its write"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_let_go_unasked_has_what_was_told_of_it_failing_forgotten() {
    let state = scratch("look-afresh-let-go");
    let mut here = machine();
    let (mut looking, _) = Looking::kept(&state, 0);
    look(&mut looking, &state, 0, &mut here);
    keep(&state, C1, &heard("slack:C1:1.000000"));
    here.unreached = Some(NO_LINKS);
    let failing = format!("<4>couldn't give mac the stop {C1}, tried again in ");
    let fails = |lines: &[String]| lines.len() == 1 && lines[0].starts_with(&failing);
    let first = look(&mut looking, &state, 1_000, &mut here);
    assert!(
        fails(&first),
        "no link carries the stop to the Mac: {first:?}"
    );
    resumed(&state, 2_000);
    let let_go = look(&mut looking, &state, 3_000, &mut here);
    assert_eq!(
        let_go,
        [format!(
            "let mac go without the resume of {C1}: nothing of the stop was ever put \
             there, by what this daemon saw since the stop began"
        )],
        "the Mac is owed no resume of a stop that never reached it"
    );
    // The same stop heard again, well within the hour of the line.
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let again = look(&mut looking, &state, AGAIN_MOST_MS / 2, &mut here);
    let why = |lines: &[String]| {
        let line = lines.first().cloned().unwrap_or_default();
        line.split_once("the same way: ")
            .map(|(_, why)| why.to_owned())
    };
    assert!(
        fails(&again) && why(&again).is_some() && why(&again) == why(&first),
        "the stop failing there again in the same words is told, the machine having \
         been let go between: {again:?} after {first:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

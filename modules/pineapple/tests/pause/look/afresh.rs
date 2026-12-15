//! What lets a failure be told again within its hour though no give
//! worked: the carrier's note kept in mind no longer, which keeps
//! the count of the hour's lines and says when they are spent, and
//! a machine let go unasked, whose hour starts afresh. Until each
//! did, the same failure met again within the hour, in the same
//! words, went untold.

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
        "the note failing again within the hour, in the same words, is told: its \
         write let the same words be told again"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_note_failing_and_written_by_turns_says_when_the_hours_lines_of_it_are_spent() {
    let state = scratch("look-afresh-spent");
    let mut here = machine();
    let mut looking = Looking::default();
    let way = state.join(format!("carried/{C1}.new"));
    // Heard again each turn, so the Mac is given the stop as it now
    // reads and the note of that takes no write, and then its write.
    let mut turn = |nth: u64| {
        fs::create_dir_all(&way).expect("a folder in the way of the note's write");
        keep(&state, C1, &heard(&format!("slack:C1:{nth}.000000")));
        let failing = look(&mut looking, &state, 10 * nth, &mut here);
        fs::remove_dir(&way).expect("the way cleared");
        (
            failing.len(),
            look(&mut looking, &state, 10 * nth + 5, &mut here),
        )
    };
    let turns: Vec<_> = (1..=5).map(&mut turn).collect();
    let noted = format!(
        "noted what was given or tried of the stop {C1} as it stands, so it is kept in \
         mind no longer"
    );
    let spent = format!(
        "{noted}, though the hour's 4 lines of the note taking no write as the stop's \
         are spent, so more of it goes untold until the oldest of them is an hour old \
         or the note takes no write as another's"
    );
    assert_eq!(
        turns,
        [
            (2, vec![noted.clone()]),
            (2, vec![noted.clone()]),
            (2, vec![noted]),
            (2, vec![spent]),
            (1, vec![])
        ],
        "each of four turns tells the give and the note's failure, and then its write; \
         the fourth write's line says the hour's lines are spent, so the fifth turn's \
         failure and write, both untold, don't leave the journal reading as written"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_note_unwritten_until_its_stop_ends_is_said_forgotten_and_none_is_left() {
    let state = scratch("look-afresh-forgotten");
    let mut here = machine();
    let mut looking = Looking::default();
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let way = state.join(format!("carried/{C1}.new"));
    fs::create_dir_all(&way).expect("a folder in the way of the note's write");
    let first = look(&mut looking, &state, 10, &mut here).len();
    // The way cleared, so the look that ends the stop can write the
    // note as it asks, and takes it away once the Mac took the end.
    fs::remove_dir(&way).expect("the way cleared");
    fs::remove_file(state.join(format!("stops/{C1}.json"))).expect("forgotten here");
    let ended = look(&mut looking, &state, 5_000, &mut here);
    assert_eq!(
        (
            first,
            ended,
            state.join(format!("carried/{C1}.json")).exists()
        ),
        (
            2,
            vec![
                format!("gave mac the end of {C1}"),
                format!(
                    "what was given or tried of the end of {C1} is kept in mind no \
                     longer: no machine is left to note of it, so no note of it is kept"
                )
            ],
            false
        ),
        "the note failed as the stop's and is forgotten as its end's: the line that \
         ends it is told across the two, and says what stands, which is no note, on \
         a folder that would have kept one"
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

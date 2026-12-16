//! The loop's tries: how long it waits between them, what it says of
//! a link that is lost, and what ends it.

use super::*;

#[tokio::test(start_paused = true)]
async fn waits_double_from_a_second_to_at_most_thirty() {
    let mut joining = Scripted::ending(&[
        (DROPPED, 0),
        (DROPPED, 0),
        (DROPPED, 0),
        (DROPPED, 0),
        (DROPPED, 0),
        (DROPPED, 0),
        (DROPPED, 0),
        (0, 0),
    ]);

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it joins"), 0, "the last try ended well");
    assert_eq!(
        joining.gaps(),
        [1, 2, 4, 8, 16, 30, 30],
        "each wait doubles, up to 30 seconds"
    );
    assert_eq!(
        joining.said,
        (1..=7).map(|tries| lost(0, tries)).collect::<Vec<_>>(),
        "saying so once for each try again, each counted"
    );
}

#[tokio::test(start_paused = true)]
async fn a_try_that_held_waits_only_a_second_again() {
    let mut joining = Scripted::ending(&[
        (DROPPED, 0),
        (DROPPED, 0),
        (DROPPED, 50),
        (DROPPED, 0),
        (0, 0),
    ]);

    rejoin("skiff", &mut joining, Waits::default(), never())
        .await
        .expect("it joins");

    assert_eq!(
        joining.gaps(),
        [1, 2, 50 + 1, 2],
        "a join that held 50 seconds waits a second once it drops, then doubles again"
    );
}

// SSH gives each address it tries the whole of its bound, so a try
// at a machine of two addresses, the way down, ends after twice
// the bound: as long as a join that held was taken to be, and its
// drop waited a second again however many had failed before it.
#[tokio::test(start_paused = true)]
async fn a_try_that_died_connecting_at_each_of_two_addresses_is_no_join_that_held() {
    let bound: u64 = (CONNECTS_WITHIN.split_once('='))
        .and_then(|(_, seconds)| seconds.parse().ok())
        .expect("a bound in seconds");
    let dead = 2 * bound;
    let mut joining =
        Scripted::ending(&[(DROPPED, dead), (DROPPED, dead), (DROPPED, dead), (0, 0)]);

    rejoin("skiff", &mut joining, Waits::default(), never())
        .await
        .expect("it joins");

    assert_eq!(
        joining.gaps(),
        [dead + 1, dead + 2, dead + 4],
        "each wait doubles after a try as long as SSH's bound at two addresses"
    );
}

// Joel's home (9 December 2026): the network was down some three
// minutes and each window on a session elsewhere said a line of
// SSH's and a line of its own a try, one beneath the other, none
// saying when the link went or how long it had been tried for.
// One line says both: when the link was lost, which stays as it
// was said first, and the tries since, which count.
#[tokio::test(start_paused = true)]
async fn a_link_lost_is_said_with_when_it_was_lost_and_a_count_of_the_tries_since() {
    let mut joining = Scripted::ending(&[(DROPPED, 0), (DROPPED, 3), (DROPPED, 0), (0, 0)]);

    rejoin("skiff", &mut joining, Waits::default(), never())
        .await
        .expect("it joins");

    assert_eq!(
        joining.said,
        [lost(0, 1), lost(0, 2), lost(0, 3)],
        "the time is the first drop's, though the second came four seconds on"
    );
}

// A try that held is a link found again: the drop that ends it is
// a link lost anew, with its own time and its tries counted from
// one.
#[tokio::test(start_paused = true)]
async fn a_link_lost_after_a_try_held_is_said_with_its_own_time_and_counted_from_one() {
    let mut joining = Scripted::ending(&[(DROPPED, 0), (DROPPED, 50), (DROPPED, 0), (0, 0)]);

    rejoin("skiff", &mut joining, Waits::default(), never())
        .await
        .expect("it joins");

    assert_eq!(
        joining.said,
        [lost(0, 1), lost(51, 1), lost(51, 2)],
        "the try that held 50 seconds ended 51 seconds in, and its drop is the first of its own"
    );
}

// Our council (000099): said as a try ended, the line cleared
// what that try had said the moment it failed, and nobody could
// read why. Said as the next begins, the wait between is the
// failed try's to be read in.
#[tokio::test(start_paused = true)]
async fn the_line_of_a_lost_link_is_said_as_the_try_it_counts_begins() {
    let mut joining = Scripted::ending(&[(DROPPED, 0), (DROPPED, 3), (DROPPED, 0), (0, 0)]);

    rejoin("skiff", &mut joining, Waits::default(), never())
        .await
        .expect("it joins");

    assert_eq!(
        joining.counted,
        joining.tried[1..],
        "each line is said the moment its try begins, once the wait before it is over, \
         and never as the try before it ends"
    );
}

#[tokio::test(start_paused = true)]
async fn a_code_other_than_a_drop_is_passed_on() {
    let mut joining = Scripted::ending(&[(DROPPED, 0), (3, 0)]);

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it joins"), 3, "as the join there ended");
    assert_eq!(joining.tried.len(), 2, "tried once more after the drop");
}

#[tokio::test(start_paused = true)]
async fn a_session_ended_there_ends_the_join_well() {
    let mut joining = Scripted {
        ends_at: Some(1),
        ..Scripted::ending(&[(DROPPED, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 0, "an ended session ends it well");
    assert_eq!(joining.said, ["Harbour work has ended."], "saying which");
    assert_eq!(joining.tried.len(), 1, "never trying again");
}

#[tokio::test(start_paused = true)]
async fn ctrl_c_while_waiting_ends_the_join() {
    let mut joining = Scripted::ending(&[(DROPPED, 0), (0, 0)]);
    // Ctrl+C is pressed half a second on, inside the first wait of a
    // second.
    let pressed = tokio::time::sleep(Duration::from_millis(500));

    let ended = rejoin("skiff", &mut joining, Waits::default(), pressed).await;

    assert_eq!(
        ended.expect("it ends"),
        INTERRUPTED,
        "as a shell says Ctrl+C"
    );
    assert_eq!(joining.tried.len(), 1, "never trying again");
}

#[tokio::test(start_paused = true)]
async fn the_terminal_is_put_back_before_each_line_said() {
    let mut joining = Scripted {
        ends_at: Some(2),
        ..Scripted::ending(&[(DROPPED, 0), (DROPPED, 0)])
    };

    rejoin("skiff", &mut joining, Waits::default(), never())
        .await
        .expect("it ends");

    assert_eq!(
        joining.told,
        [
            "(reset)",
            lost(0, 1).as_str(),
            "(reset)",
            "Harbour work has ended."
        ],
        "so a line isn't drawn on the screen the join there left, and Ctrl+C reads as itself"
    );
}

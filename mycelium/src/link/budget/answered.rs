//! A dial's turn whose far end answered and is no link, as a stream
//! of bytes a node sends beside its links: what the budget counts of
//! it from then on. Time stands still but for what a case waits on.

use super::*;

/// How long a case waits for a turn that should come, or that
/// shouldn't: more than every pace and every count's span.
const PATIENCE: Duration = Duration::from_secs(60);

/// A turn to dial `machine`, or none where none came in
/// [`PATIENCE`].
async fn turn(budget: &Budget, machine: &str) -> Option<Flight> {
    tokio::time::timeout(PATIENCE, budget.turn(machine, || ()))
        .await
        .ok()
}

// A machine's sshd counts a connection against its source only
// where it ended before login, and a stream answered logged in:
// seven of them in fifteen seconds hold the machine's next dial by
// nothing but the pace of two dials of one machine.
#[tokio::test(start_paused = true)]
async fn seven_turns_answered_hold_their_machines_next_dial_by_the_pace_alone() {
    let budget = Budget::default();
    for number in 0..UNHEARD_MOST {
        let mut flight = (turn(&budget, "kestrel").await)
            .unwrap_or_else(|| panic!("turn {number} to dial kestrel never came"));
        flight.answered();
    }
    let last = Instant::now();

    let next = turn(&budget, "kestrel").await;

    assert!(
        next.is_some(),
        "no turn to dial kestrel came in {PATIENCE:?} once {UNHEARD_MOST} were answered"
    );
    let waited = last.elapsed();
    assert!(
        waited < STARTS_APART_TO_ONE * 2,
        "the turn after {UNHEARD_MOST} answered came {waited:?} on, past the pace of two \
         dials of one machine: each was counted as one that ended before its login"
    );
}

// A turn given on is still one out unheard, and thirty-two of those
// hold every dial. One answered is out no longer: it frees a place,
// and only one, and nobody that waits on a link to stand is told.
#[tokio::test(start_paused = true)]
async fn a_turn_answered_is_out_unheard_no_longer_and_tells_of_no_link_stood() {
    let budget = Budget::default();
    let stood = budget.stood();
    let mut out = Vec::new();
    for number in 0..ALIVE_MOST {
        let machine = format!("skiff-{number}");
        let mut flight = (turn(&budget, &machine).await)
            .unwrap_or_else(|| panic!("turn {number} of {ALIVE_MOST} never came"));
        flight.gives_on();
        out.push(flight);
    }
    assert!(
        turn(&budget, "osprey").await.is_none(),
        "a turn came with {ALIVE_MOST} dials out unheard"
    );

    let mut answered = out.remove(0);
    answered.answered();

    let freed = turn(&budget, "osprey").await;
    assert!(
        freed.is_some(),
        "no turn came in {PATIENCE:?} once one of {ALIVE_MOST} dials out unheard was answered"
    );
    drop(answered);
    assert!(
        turn(&budget, "tern").await.is_none(),
        "a second turn came for one dial answered and then dropped: it was taken off the \
         count of dials out unheard twice"
    );
    assert_eq!(
        *stood.borrow(),
        0,
        "a dial answered that is no link was told as a link seen to stand"
    );
}

//! Proves when a take-back is said again: as its pace runs out, and at
//! once where whether the machine is fed changed since it was said,
//! through the arm a refused budget takes as through the function
//! itself.

use super::*;

// The pace of a take-back was held only for a machine fed nothing,
// and its being said again as a fed machine is cut only by a link
// test that waits out a look: so a rule due at every look for a fed
// machine, or one never due, went red there only by timing.
#[tokio::test(start_paused = true)]
async fn a_take_back_is_said_again_as_its_pace_runs_out_or_what_is_fed_changes() {
    let every = Duration::from_secs(600);
    let mut said_last = None;
    let mut due = |fed: bool| taken_back(&mut said_last, every, fed).is_some();
    assert!(due(true), "nothing said yet, it is said");
    assert!(!due(true), "and no more while the machine is fed still");
    tokio::time::advance(Duration::from_secs(300)).await;
    assert!(due(false), "a machine fed no more is told at once");
    assert!(!due(false), "and no more while it is fed nothing still");
    // Said again within the first saying's pace, so a pace kept from
    // a saying before it would be out too soon below.
    tokio::time::advance(Duration::from_secs(200)).await;
    assert!(due(true), "one fed again is told at once");
    tokio::time::advance(Duration::from_secs(599)).await;
    // The first was said 1,099 seconds ago by now, and the last 599.
    assert!(
        !due(true),
        "within its pace, counted from when it was last said, it is said no more"
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    assert!(due(true), "and its pace out, it is said again");
    assert!(!due(true), "which starts its pace anew");
    for fed in [true, false] {
        let mut handed = Some(Said::now(true));
        assert!(
            taken_back(&mut handed, every, fed).is_some(),
            "a budget handed is taken back whatever the machine is fed"
        );
    }
}

// A machine whose budget is refused is why a take-back carries tokens, and
// no test passed that arm a machine fed: one that recorded it as fed
// nothing would say a cut after only as the pace ran out, the machine
// keeping its tokens until then.
#[test]
fn a_refused_budgets_take_back_is_said_again_once_its_machine_is_fed_no_more() {
    let every = Duration::from_secs(3600);
    let mut here = Noted::of(Arc::new(Lender::handed(false, false)), "skiff");
    let refused = || Unhanded::Refused("spend-watch won't let room be spent".to_owned());
    let mut said_last = Some(Said::now(true));
    assert!(
        unhanded(&mut here, refused(), &mut said_last, every, true)
            .is_some_and(|hands| hands.is_taken_back()),
        "a budget refused is taken back from a machine fed"
    );
    assert!(
        unhanded(&mut here, refused(), &mut said_last, every, true).is_none(),
        "and said no more while it is fed still"
    );
    assert!(
        unhanded(&mut here, refused(), &mut said_last, every, false)
            .is_some_and(|hands| hands.is_taken_back()),
        "the machine fed no more, as a cut leaves it, is told at the next look"
    );
}

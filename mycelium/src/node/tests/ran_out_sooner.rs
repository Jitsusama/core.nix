//! What dials a way in sooner than its hour where its machine says
//! the account this machine logs in by has run out there, how often,
//! and what the log says of it for each kind of way (council
//! 000020: F15, F17, F4, F8).

use super::*;

/// What SSH said at each dial of one home's machine, for four days.
const SAID: &str = "Your account has expired; please contact your system administrator.";

/// What the log says once of a way that says [`SAID`], before what
/// would dial it sooner.
fn told() -> String {
    format!(
        "a way in to a machine gone says the account this machine logs in by has run out \
         there ({SAID}), so it is dialled again each 60 minutes for as long as it says so"
    )
}

/// A way in that says [`SAID`] at each dial with no link up, kept
/// linked by a node of skiff's in `dir` for a machine `whose` says:
/// what keeps it, and its dials.
fn kept(
    dir: &Path,
    whose: Whose,
) -> (
    tokio::task::JoinHandle<Linked>,
    mpsc::UnboundedReceiver<tokio::time::Instant>,
) {
    let (dialled, dials) = mpsc::unbounded_channel();
    let way = Saying {
        said: refused::Said::RanOut(SAID.to_owned()),
        ..Saying::gone(dialled, false)
    };
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        Memory::default(),
        membership,
        (None, starting_in(dir), Refusals::default()),
        whose,
        || false,
    ));
    (keeping, dials)
}

// A file names many machines and is written afresh as any of them
// comes or goes. Each writing dialled every way saying this at once,
// so a file written each few minutes had them dialled oftener than
// the ten minutes they were dialled at before. The first writing
// dials it at once, as the person who mended the account wrote it;
// one after it waits ten minutes from that dial.
#[tokio::test(start_paused = true)]
async fn a_file_written_over_and_over_dials_a_way_whose_login_ran_out_each_ten_minutes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (naming, named) = link::discovery::naming(1);
    let (keeping, mut dials) = kept(dir.path(), Whose::Given(named));
    let first = dials.recv().await.expect("the link is dialled");
    // Its hour's wait is under way.
    tokio::time::sleep(Duration::from_secs(300)).await;
    naming.afresh(2);
    let second = tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("named afresh, it is dialled at once")
        .expect("the link is kept");
    assert!(
        second.duration_since(first) < Duration::from_secs(400),
        "a wait under way is cut short: {:?}",
        second.duration_since(first)
    );
    naming.afresh(3);
    let third = dials.recv().await.expect("and again");
    let between = third.duration_since(second);
    assert!(
        between >= Duration::from_secs(590) && between < Duration::from_secs(3600),
        "named afresh again, it waits ten minutes from its last such dial: {between:?}"
    );
    keeping.abort();
}

// The line is said once, and is hours back in the log by the time
// somebody mends the account, so it says what dials the way now for
// a machine named for good too.
#[tokio::test(start_paused = true)]
async fn a_way_named_for_good_whose_login_ran_out_says_what_dials_it_sooner() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let named = Named::for_good();
    let (keeping, mut dials) = kept(dir.path(), Whose::Given(named));
    let first = dials.recv().await.expect("the link is dialled");
    let second = dials.recv().await.expect("and again");
    assert!(
        second.duration_since(first) >= Duration::from_secs(3600),
        "an hour stands between two dials: {:?}",
        second.duration_since(first)
    );
    let line = format!("{}, or sooner once the node starts again", told());
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|one| **one == line).count(),
        1,
        "said once, with what dials it sooner: {said:?}"
    );
    keeping.abort();
}

// A machine the node made has nothing that names it afresh: it is
// dialled each hour and the line says no more. And no dial of a way
// that says so is said to have failed, which was a line each dial.
#[tokio::test(start_paused = true)]
async fn a_way_to_a_machine_the_node_made_whose_login_ran_out_is_dialled_each_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (keeping, mut dials) = kept(dir.path(), Whose::Made);
    let hour = Duration::from_secs(3600);
    let first = dials.recv().await.expect("the link is dialled");
    let second = dials.recv().await.expect("and again");
    let third = dials.recv().await.expect("and again");
    assert!(
        second.duration_since(first) >= hour && third.duration_since(second) >= hour,
        "an hour stands between two dials: {:?}, {:?}",
        second.duration_since(first),
        third.duration_since(second)
    );
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|one| **one == told()).count(),
        1,
        "said once over three dials, and of nothing that dials it sooner: {said:?}"
    );
    assert!(
        !said.iter().any(|line| line.contains("failed")),
        "and no dial is said to have failed: {said:?}"
    );
    keeping.abort();
}

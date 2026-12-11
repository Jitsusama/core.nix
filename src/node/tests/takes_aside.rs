//! A machine a file names whose way in says it is stopped stands
//! aside until what names it names it afresh. A take asked of this
//! node that names it has its way dialled once more, and no more
//! than once a minute however many name it: a machine started again
//! with what names it left as it was is named afresh by nothing.

use super::*;

/// A take of the harness, by a path spelled as a store path is.
fn take() -> crate::take::Take {
    crate::take::Take {
        kind: crate::take::Kind::Harness,
        path: PathBuf::from("/nix/store/harness"),
        onward: crate::take::Onward::No,
        named: false,
    }
}

/// What a take of wren is answered while no link reaches it.
fn unreached() -> Result<Reply, Unsent> {
    Err(Unsent {
        why: "no link reaches wren now".to_owned(),
        sent: false,
    })
}

// Home's file of ways, 11 December 2026: a room stopped and started
// again between two passes of what writes the file kept its line's
// text, so home's node, which had heard the room's way in say it was
// stopped, dialled it no more though it ran.
#[tokio::test(start_paused = true)]
async fn a_machine_standing_aside_is_dialled_once_more_as_a_take_names_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let way = Saying {
        named: true,
        ..stopped(dialled)
    };
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let refusals = Refusals::default();
    let asks = Asks::default().resting(refusals.at_rest.clone());
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        Memory::default(),
        membership,
        (None, starting_in(dir.path()), refusals),
        Whose::Given(named),
        || false,
    ));
    dials.recv().await.expect("the link is dialled");
    assert!(
        tokio::time::timeout(REDIAL_MOST * 4, dials.recv())
            .await
            .is_err(),
        "a machine said stopped isn't dialled again by itself"
    );

    let asked = tokio::time::Instant::now();
    assert_eq!(
        asks.take("wren", take()).await,
        unreached(),
        "its way in says it is stopped still, so the take is answered as before"
    );
    assert!(
        asked.elapsed() < link::starts::DIALLED_WITHIN,
        "and waits no longer than its way in takes to say so: {:?}",
        asked.elapsed()
    );
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("named by a take, it is dialled once more")
        .expect("the link is kept");

    assert_eq!(asks.take("wren", take()).await, unreached());
    assert!(
        tokio::time::timeout(link::at_rest::DIALLED_FOR / 2, dials.recv())
            .await
            .is_err(),
        "a second take within the minute dials it no more"
    );

    tokio::time::sleep(link::at_rest::DIALLED_FOR).await;
    assert_eq!(asks.take("wren", take()).await, unreached());
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("a take a minute on has it dialled once more")
        .expect("the link is kept");
    assert!(
        tokio::time::timeout(REDIAL_MOST * 4, dials.recv())
            .await
            .is_err(),
        "and no clock dials it after"
    );
    keeping.abort();
}

// A passing is the node's own ask: it passes a build its health
// proved on to the rooms in reach, with nobody asking, so it has no
// machine standing aside dialled, and spends nothing of the minute a
// take's dial is kept to.
#[tokio::test(start_paused = true)]
async fn a_passing_dials_no_machine_standing_aside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let way = Saying {
        named: true,
        ..stopped(dialled)
    };
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let refusals = Refusals::default();
    let asks = Asks::default().resting(refusals.at_rest.clone());
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        Memory::default(),
        membership,
        (None, starting_in(dir.path()), refusals),
        Whose::Given(named),
        || false,
    ));
    dials.recv().await.expect("the link is dialled");
    assert!(
        tokio::time::timeout(REDIAL_MOST * 4, dials.recv())
            .await
            .is_err(),
        "a machine said stopped isn't dialled again by itself"
    );

    assert_eq!(asks.pass("wren", take()).await, unreached());
    assert!(
        tokio::time::timeout(link::at_rest::DIALLED_FOR / 2, dials.recv())
            .await
            .is_err(),
        "a passing has it dialled no more"
    );

    // Half the minute on, so a passing that spent the minute would
    // leave this take nothing to dial.
    assert_eq!(asks.take("wren", take()).await, unreached());
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("a take after the passing has it dialled once more")
        .expect("the link is kept");
    keeping.abort();
}

// Council 000135 (F46) on the head that lets only a take dial a
// machine standing aside: with two ways to one name, one whose link
// the node let rest and one that stands aside, a take's wait was
// held by the record of the ways aside alone. It ended as the
// second way's way in said stopped again, with the rested link's
// dial still on its way, and the take was told no link reaches a
// machine that was linking.
#[tokio::test(start_paused = true)]
async fn a_take_waits_for_a_link_let_rest_though_another_way_to_it_says_stopped_again() {
    let at_rest = link::at_rest::AtRest::default();
    at_rest.ask("wren", "nothing is on it");
    at_rest.taken("wren", 7).expect("wren is at rest");
    let aside = at_rest.aside().stands("wren");
    let asks = Asks::default().resting(at_rest.clone());

    let began = tokio::time::Instant::now();
    let taking = {
        let asks = asks.clone();
        tokio::spawn(async move { asks.take("wren", take()).await })
    };
    // The take has the way aside dialled once more, and its way in
    // says the machine is stopped again at once.
    aside.named().await;
    let _again = at_rest.aside().stands("wren");

    assert_eq!(
        taking.await.expect("the take is answered"),
        unreached(),
        "no link came, so it is answered as of any machine none reaches"
    );
    assert!(
        began.elapsed() >= link::starts::DIALLED_WITHIN,
        "it waits for the link let rest as long as any ask of it does: {:?}",
        began.elapsed()
    );
}

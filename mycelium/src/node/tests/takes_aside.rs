//! A machine a file names whose way in says it is stopped stands
//! aside until what names it names it afresh. A take asked of this
//! node that names it has its way dialled once more, and no more
//! than once a minute however many name it: a machine started again
//! with what names it left as it was is named afresh by nothing.
//! One whose line in the links file has a note that says it is
//! stopped stands aside so from the node's start, undialled.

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
// proved on to the machines in reach, with nobody asking, so it has no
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
    // Two ways to wren are kept: the one whose link rests, and the
    // one that stands aside.
    let _rests = at_rest.kept(|| Some("wren".to_owned()));
    let _stands = at_rest.kept(|| Some("wren".to_owned()));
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
    tokio::time::timeout(PATIENCE, aside.named())
        .await
        .expect("the take has the way aside dialled once more");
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

// Council 000138 (F1, F7, F11, F15) on the head that had a take wait
// for a link let rest: that wait was held by the rest's dial alone,
// which is remembered a minute. With one way to a machine, its link
// let rest and the machine stopped meanwhile, an ask dialled the
// rest, the way said stopped and stood aside, and a take inside that
// minute then waited the whole of its patience for a link no way
// was left to bring.
#[tokio::test(start_paused = true)]
async fn a_take_waits_no_longer_for_a_link_let_rest_once_its_only_way_says_stopped_again() {
    let at_rest = link::at_rest::AtRest::default();
    let _way = at_rest.kept(|| Some("wren".to_owned()));
    at_rest.ask("wren", "nothing is on it");
    at_rest.taken("wren", 7).expect("wren is at rest");
    assert!(
        at_rest.dial("wren", "a start names it"),
        "an ask dials it out of its rest"
    );
    // Its way dialled, and its way in said the machine is stopped.
    let aside = at_rest.aside().stands("wren");
    let asks = Asks::default().resting(at_rest.clone());

    let began = tokio::time::Instant::now();
    let taking = {
        let asks = asks.clone();
        tokio::spawn(async move { asks.take("wren", take()).await })
    };
    tokio::time::timeout(PATIENCE, aside.named())
        .await
        .expect("the take has its way dialled once more");
    let _again = at_rest.aside().stands("wren");

    assert_eq!(
        taking.await.expect("the take is answered"),
        unreached(),
        "its only way says stopped again, so it is answered as of any machine none reaches"
    );
    assert!(
        began.elapsed() < link::starts::DIALLED_WITHIN,
        "and waits no longer than its way in takes to say so: {:?}",
        began.elapsed()
    );
}

// The same minute, of an ask that is no take and dials no way aside:
// it waited the whole of its patience too, for a link whose only way
// stood aside and was dialled by nothing.
#[tokio::test(start_paused = true)]
async fn an_ask_waits_for_no_link_let_rest_whose_only_way_stands_aside() {
    let at_rest = link::at_rest::AtRest::default();
    let _way = at_rest.kept(|| Some("wren".to_owned()));
    at_rest.ask("wren", "nothing is on it");
    at_rest.taken("wren", 7).expect("wren is at rest");
    assert!(
        at_rest.dial("wren", "a start names it"),
        "an ask dials it out of its rest"
    );
    let _aside = at_rest.aside().stands("wren");
    let asks = Asks::default().resting(at_rest.clone());

    let began = tokio::time::Instant::now();
    let stood = asks.stood("wren").await;
    assert!(
        stood.is_err(),
        "no link reaches it, so it is answered as of any machine none reaches: {stood:?}"
    );
    assert!(
        began.elapsed() < link::starts::DIALLED_WITHIN,
        "and waits for no link that no way is left to bring: {:?}",
        began.elapsed()
    );
}

// Council 000138 (F6): the pages say a way standing aside waits the
// wait after a node's start again where a rest of its machine's link
// ends with the way's word of it kept, and is dialled by that clock
// though the node never stopped. Nothing held it.
#[tokio::test(start_paused = true)]
async fn a_way_aside_waits_the_starts_wait_again_as_a_rest_of_its_machines_link_ends() {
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
    let refusals = Refusals::kept_in(dir.path().join("refused"));
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        Memory::default(),
        membership,
        (None, starting_in(dir.path()), refusals.clone()),
        Whose::Given(named),
        || false,
    ));
    dials.recv().await.expect("the link is dialled");
    // Time stands still, so this only lets what the dial said be
    // heeded and kept before the rest is asked.
    tokio::time::sleep(Duration::from_secs(1)).await;

    refusals.at_rest.ask("wren", "nothing is on it");
    // And this lets the way hear the rest and drop what it kept up.
    tokio::time::sleep(Duration::from_secs(1)).await;
    let ended = tokio::time::Instant::now();
    refusals.at_rest.dial("wren", "a start names it");

    let at = tokio::time::timeout(Duration::from_secs(30 * 60), dials.recv())
        .await
        .expect("nothing names it afresh, and it is still dialled once")
        .expect("the link is kept");
    assert!(
        at.duration_since(ended) >= REDIAL_MOST * 4,
        "and not as the rest ends: {:?} on",
        at.duration_since(ended)
    );
    keeping.abort();
}

/// A way in to wren that no link has come up over in this run of
/// the node, whose dial hasn't ended: it keeps its machine's name
/// only by what a link said over it in a run before.
struct Dialling(mpsc::UnboundedSender<()>);

impl Dial for Dialling {
    fn describe(&self) -> String {
        "a way in that dials still".to_owned()
    }

    fn dial(&self, _realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        let _ = self.0.send(());
        std::future::pending()
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        words.to_vec()
    }

    fn lasting(&self) -> Option<String> {
        Some(self.describe())
    }
}

// The owner's row on the head that narrowed this wait (5c8643ec),
// 11 December 2026: a second way to the machine that had not linked
// in this run of the node was counted among those kept to no
// machine. With the first way aside and the second dialling still,
// an ask of a machine dialled out of its rest was answered at once
// as of one no link reaches, where it had waited on the second.
#[tokio::test(start_paused = true)]
async fn an_ask_waits_for_a_link_let_rest_while_a_way_not_linked_in_this_run_dials_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let way = Dialling(dialled);
    let store = Memory::default();
    store
        .keep_named_over(&way.describe(), "wren")
        .expect("the name a link said over it before is kept");
    assert_eq!(
        way.lasting().and_then(|words| store.named_over(&words)),
        Some("wren".to_owned()),
        "and is read back by the words the way lasts under"
    );
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let refusals = Refusals::default();
    let at_rest = refusals.at_rest.clone();
    // The way that linked wren in this run, whose link rests.
    let _linked = at_rest.kept(|| Some("wren".to_owned()));
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        store,
        membership,
        (None, starting_in(dir.path()), refusals),
        Whose::Given(named),
        || false,
    ));
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("the way not linked in this run is kept and dials")
        .expect("the link is kept");

    at_rest.ask("wren", "nothing is on it");
    at_rest.taken("wren", 7).expect("wren is at rest");
    assert!(
        at_rest.dial("wren", "a start names it"),
        "an ask dials it out of its rest"
    );
    // The way that linked it dialled, and its way in said stopped.
    let _aside = at_rest.aside().stands("wren");
    assert!(
        at_rest.may_bring("wren"),
        "two ways are kept to wren, one by its kept name, and one stands aside"
    );
    let asks = Asks::default().resting(at_rest.clone());

    let began = tokio::time::Instant::now();
    let stood = asks.stood("wren").await;
    assert!(
        stood.is_err(),
        "no link came, so it is answered as of any machine none reaches: {stood:?}"
    );
    assert!(
        began.elapsed() >= link::starts::DIALLED_WITHIN,
        "it waits on the way that dials still, as long as any ask of it does: {:?}",
        began.elapsed()
    );
    keeping.abort();
}

// Councils 000141 (F2, F11) and 000143 (F52, F58) on the change
// that counts a way by its kept name: no test stood a way not
// linked in this run aside by the node's own road, so nothing held
// that the way is counted aside by the name it is counted kept by.
#[tokio::test(start_paused = true)]
async fn a_way_not_linked_in_this_run_stands_aside_by_the_name_kept_over_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    // Its way in says wren is stopped, and no link comes up over it.
    let way = Saying {
        named: false,
        ..stopped(dialled)
    };
    let store = Memory::default();
    store
        .keep_named_over(&way.describe(), "wren")
        .expect("the name a link said over it before is kept");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let refusals = Refusals::default();
    let at_rest = refusals.at_rest.clone();
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        store,
        membership,
        (None, starting_in(dir.path()), refusals),
        Whose::Given(named),
        || false,
    ));
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("the way not linked in this run is kept and dials")
        .expect("the link is kept");
    // The way stands aside once its way in has said wren stopped,
    // counted there by the name kept over it: waited on by that
    // count, so a way that never stands aside is a red that says so
    // (council 000145: F32).
    let aside = async {
        while at_rest.aside().standing("wren") == 0 {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    };
    tokio::time::timeout(REDIAL_MOST * 4, aside)
        .await
        .expect("the way said stopped stands aside, by the name kept over it");
    assert!(
        tokio::time::timeout(REDIAL_MOST * 4, dials.recv())
            .await
            .is_err(),
        "a machine said stopped isn't dialled again by itself"
    );
    // This holds the count aside alone: kept to no machine, the way
    // would leave it false as well. The assert after leans on the
    // count kept (council 000145: F25).
    assert!(
        !at_rest.may_bring("wren"),
        "wren's one way stands aside for it, by its kept name"
    );

    // A second way, which linked wren in this run and stands aside not.
    let _linked = at_rest.kept(|| Some("wren".to_owned()));
    assert!(
        at_rest.may_bring("wren"),
        "two ways are kept to wren now and one stands aside"
    );
    keeping.abort();
}

/// How long a case leaves a way undialled to show no clock dials it:
/// many times as long as a way that rested before is left
/// ([`refused::looked_after`]).
const NO_CLOCK: Duration = Duration::from_secs(6 * 3600);

/// A node of skiff's in `dir` keeping `way`, whose line in the links
/// file has a note that says its machine is stopped: what keeps it
/// and what names its machine.
fn kept_noted_stopped(
    way: Saying,
    dir: &Path,
    refusals: Refusals,
) -> (tokio::task::JoinHandle<Linked>, link::discovery::Naming) {
    let (naming, named) = link::discovery::naming(1);
    let noted = Whose::Given(named.said_stopped());
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let carries = (None, starting_in(dir), refusals);
    let keeping = keep_linked(
        Arc::new(way),
        Memory::default(),
        membership,
        carries,
        noted,
        || false,
    );
    (tokio::spawn(keeping), naming)
}

// A links file that keeps each stopped machine's line, under a note
// that says it is stopped: a node that started dialled every one of
// them, a program run and a tunnel begun for each, to hear what the
// note under its line had said already.
#[tokio::test(start_paused = true)]
async fn a_way_whose_line_is_noted_stopped_isnt_dialled_until_named_afresh() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let (keeping, naming) = kept_noted_stopped(stopped(dialled), dir.path(), Refusals::default());
    assert!(
        tokio::time::timeout(NO_CLOCK, dials.recv()).await.is_err(),
        "a way noted stopped isn't dialled as the node starts, nor by any clock after"
    );
    naming.afresh(2);
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("named afresh, as its note changing names it, it is dialled")
        .expect("the link is kept");
    keeping.abort();
}

// One that said stopped before the node stopped is dialled once some
// minutes after the start, since a hand may have started it and left
// what names it as it was. A note is what that hand's provider says
// of it now, so one noted stopped has no such dial.
#[tokio::test(start_paused = true)]
async fn a_way_noted_stopped_that_said_so_before_a_restart_has_no_dial_by_the_clock() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let refusals = || Refusals::kept_in(dir.path().join("refused"));
    let before = stopped(dialled.clone());
    dialled_once_before_a_restart(before, dir.path(), refusals(), &mut dials).await;

    let (keeping, naming) = kept_noted_stopped(stopped(dialled), dir.path(), refusals());
    assert!(
        tokio::time::timeout(NO_CLOCK, dials.recv()).await.is_err(),
        "noted stopped, it waits on its note and on no clock"
    );
    naming.afresh(2);
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("named afresh, it is dialled")
        .expect("the link is kept");
    keeping.abort();
}

#[tokio::test(start_paused = true)]
async fn a_way_noted_stopped_is_dialled_as_a_take_names_its_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let way = Saying {
        named: true,
        ..stopped(dialled)
    };
    let refusals = Refusals::default();
    let asks = Asks::default().resting(refusals.at_rest.clone());
    let (keeping, _naming) = kept_noted_stopped(way, dir.path(), refusals);
    assert!(
        tokio::time::timeout(NO_CLOCK, dials.recv()).await.is_err(),
        "a way noted stopped isn't dialled by itself"
    );

    assert_eq!(
        asks.take("wren", take()).await,
        unreached(),
        "no link reaches wren, so the take is answered so"
    );
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("named by a take, it is dialled")
        .expect("the link is kept");
    keeping.abort();
}

//! How long a start waits beside and how it goes on: beside a
//! machine two starts linked for, until the last of them ends; it
//! goes on as it stands once the wait ran out or the machine
//! stopped, waits on once the start the machine linked for was
//! dropped, and is placed as whoever asked it.

use super::*;

// Every test had one start a machine linked for, so nothing held the
// count of them or the later end. A machine's time taken back as the
// first of two ended its wait, or kept at the earlier end, passed them
// all, and each start asked after went to a make beside a machine still
// waited on. Two starts ride one waking of osprey here, the second
// given the longer time. The first runs its time out and a third still
// waits beside, told the longer time; the second's asker gone, a fourth
// waits beside none.
#[tokio::test]
async fn a_machine_two_starts_linked_for_is_waited_beside_until_the_last_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    let at = jiff::Timestamp::now().as_millisecond();
    let start = || skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false);
    let beside = || {
        (crate::lines::said().iter())
            .filter(|line| line.contains("its own record says") && line.contains(WAITS_BESIDE))
            .count()
    };
    let mut first = Box::pin(start());
    let mut second = Box::pin(start());
    until_dialled(&mut first.as_mut(), &mut dials).await;
    assert!(
        turn(&mut second.as_mut()).await.is_none(),
        "the second rides the same waking of osprey"
    );
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first.as_mut()).await.is_none(),
        "the first start osprey linked for waits for it to be fed"
    );
    skiff.lock().fed_within = Some(Duration::from_secs(600));
    let longer = async {
        while !told("the start it linked for waits 600s at most") {
            let answered = turn(&mut second.as_mut()).await;
            assert!(answered.is_none(), "the second waits too: {answered:?}");
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(PATIENCE, longer)
        .await
        .expect("the log is told the second waits for the machine, given longer");
    assert_eq!(
        beside(),
        0,
        "osprey linked for both, so neither waits beside the other"
    );
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(2)).await;
    tokio::time::resume();
    let refused = tokio::time::timeout(PATIENCE, &mut first)
        .await
        .expect("the first waits no longer than it was given")
        .expect_err("a machine never fed takes no start");
    assert!(
        refused.contains("osprey was given 1s to be handed what it lacks"),
        "the first waited out the time it was given: {refused}"
    );
    assert!(
        turn(&mut second.as_mut()).await.is_none(),
        "the second, given longer, waits on"
    );
    let mut third = Box::pin(start());
    until_beside(&mut third.as_mut()).await;
    assert!(
        told("of the 600s the machine was given"),
        "the machine's time is said at its later end, as the start that waits still \
         was given it: {:?}",
        crate::lines::said()
    );
    drop(third);
    drop(second);
    let fourth = tokio::time::timeout(PATIENCE, start())
        .await
        .expect("no start osprey linked for waits now, so one asked after waits for none");
    assert_eq!(
        beside(),
        1,
        "the last of them gone, a start asked after waits beside none: {fourth:?}"
    );
}

// The start that waited beside was refused as the machine's time ran
// out, with no machine made, though the same start asked a moment later
// went on to a make, and though the machine may only have been out of
// reach. It goes on as it stands, as any start does, and a refusal
// after says it waited. The provider here writes each thing it is
// asked, so the test sees none asked what it offers while the start
// waits, which is how a make begins; that it went on is the log's word,
// since a start naming its machine asks no provider. The clock is
// stilled and moved past the machine's time, so no stall lets the time
// run out early.
#[tokio::test]
async fn a_start_beside_a_wait_that_ran_out_goes_on_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let said = provider_saying_what_it_is_asked(dir.path());
    skiff.lock().fed_within = Some(Duration::from_secs(600));
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first, &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    // Half the machine's time gone before the second is asked, so
    // what is left for it is half, not the whole anew.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(300)).await;
    tokio::time::resume();
    let mut second =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_beside(&mut second).await;
    // Ten seconds short of the machine's time, both wait still and
    // no provider was asked.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(290)).await;
    tokio::time::resume();
    for _ in 0..8 {
        let (first, second) = (turn(&mut first).await, turn(&mut second).await);
        assert!(
            first.is_none() && second.is_none(),
            "both wait while the machine's time runs: {first:?} {second:?}"
        );
        tokio::task::yield_now().await;
    }
    // The log's word, said in the turn a wait ends: a provider
    // is a program, asked some while after that turn.
    assert!(
        !told("linked for goes on as it stands") && asked_for_offers(&said) == 0,
        "no wait has run out, and no provider is asked what it offers while \
         the start waits beside: {:?}",
        crate::lines::said()
    );
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(11)).await;
    tokio::time::resume();
    let both = tokio::time::timeout(PATIENCE, async { tokio::join!(&mut first, &mut second) });
    let (first, second) = both.await.expect("neither waits past the machine's time");
    let first = first.expect_err("a machine never fed takes no start");
    let second = second.expect_err("osprey takes no start as it stands, so it is refused");
    assert!(
        first.contains("osprey was given 600s to be handed what it lacks"),
        "the start osprey linked for is told the time osprey was given: {first}"
    );
    assert!(
        second.ends_with(
            "; it waited beside the start osprey linked for, and osprey was given 600s \
             to be handed atoll and wasn't seen to be"
        ) && !second.contains("no machine is made"),
        "the start that waited beside it says so last, after its refusal, and is \
         refused nothing for it: {second}"
    );
    assert!(
        told("linked for goes on as it stands") && asked_for_offers(&said) == 0,
        "it went on as it stands, and naming its machine asked no provider what it \
         offers: {:?}",
        crate::lines::said()
    );
}

// Nothing held that the start beside goes on once the machine is
// stopped, where no feed reaches it.
#[tokio::test]
async fn a_start_beside_a_machine_that_stopped_goes_on_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first, &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    let mut second =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_beside(&mut second).await;
    osprey_is_stopped(&skiff);
    let goes_on = async {
        while !told(BESIDE_PLACED_AS_IT_STANDS) {
            let answered = turn(&mut second).await;
            assert!(
                answered.is_none(),
                "stopped, the machine ends its wait and refuses it nothing: {answered:?}"
            );
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(PATIENCE, goes_on)
        .await
        .expect("it waits no longer for a machine no feed reaches");
    // The log says it goes on; where it went says it did. The
    // asking to start osprey again stands, so it rides that as
    // any start of a stopped machine does, and is asked of
    // osprey once it links with nothing lacked.
    osprey_links_lacking(&skiff, &[]);
    let asked = tokio::time::timeout(PATIENCE, &mut second)
        .await
        .expect("osprey linked again, it waits no longer")
        .expect_err("no link reaches osprey in this test");
    assert!(
        asked.contains(ASKED_OF_OSPREY)
            && waited_beside_until(&asked, "osprey was stopped")
            && !asked.contains(" and wasn't seen to be"),
        "it went on to osprey as it was started again, and is told last how long \
         it waited beside and what ended that wait, none that ran out: {asked}"
    );
}

// A start that waits beside already is not woken as the start the
// machine linked for is dropped, though one asked after waits beside
// none. It is meant, and nothing held it: a machine is handed what it
// lacks whether or not the start it linked for still waits, so a start
// beside it waits on for what was left of the machine's time as its
// wait began, through a move that mends nothing, and is placed there
// once the machine is fed. Woken by the drop, it went on to a make
// beside a machine minutes from being fed.
#[tokio::test]
async fn a_start_beside_waits_on_once_the_start_the_worker_machine_linked_for_was_dropped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        Box::pin(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first.as_mut(), &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first.as_mut()).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    let mut second =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_beside(&mut second).await;
    drop(first);
    assert!(
        skiff.lock().feeding.is_empty(),
        "osprey's time is said no longer, the start it linked for dropped"
    );
    // Looked at again with the time said by none: the machine still
    // lacks the thing, and its time as the wait began still runs.
    for _ in 0..3 {
        osprey_reads(&skiff, |_| {});
        for _ in 0..8 {
            let answered = turn(&mut second).await;
            assert!(
                answered.is_none(),
                "the start beside waits on, the machine's time still running: {answered:?}"
            );
            tokio::task::yield_now().await;
        }
    }
    osprey_links_lacking(&skiff, &[]);
    let asked = tokio::time::timeout(PATIENCE, &mut second)
        .await
        .expect("osprey fed, the start waits no longer")
        .expect_err("no link reaches osprey in this test");
    assert!(
        asked.contains(ASKED_OF_OSPREY) && !asked.contains("was given"),
        "fed, it was placed on osprey and asked there: {asked}"
    );
    assert!(
        (crate::lines::said().iter())
            .any(|line| line.ends_with("that waited beside the one it linked for is placed")),
        "the log is told its wait ended as the machine was fed: {:?}",
        crate::lines::said()
    );
}

// Who asks was read again once the wait was over, up to a quarter of an
// hour after the ask, by when the asker's process has most often ended.
// Read then, the person's own start was told as one nobody known asks,
// and refused the person's machine it had waited for. Who asks is read
// as the start is asked and held through its wait. Osprey here is the
// person's own, no machine for agents to share, and the person asks, as the
// stand-in for /proc says until it is gone.
#[tokio::test]
async fn a_start_that_waited_beside_is_placed_as_whoever_asked_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let own = dir.path().join("own");
    fs::create_dir(&own).expect("a folder with no rooms named");
    let book = Book::at(own.join("made.jsonl")).of_realm("work");
    let later = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
    let made = Made {
        asker: Some(made::PERSON.to_owned()),
        ..made_by(&skiff.providers[0], "osprey", later)
    };
    book.made(&made).expect("the make is booked");
    skiff.book = book;
    let socket = dir.path().join("node.sock");
    asks_as_person(&socket);
    skiff.processes = Arc::new(Processes::Folder(procs_of(&socket)));
    skiff.client = Some(i32::try_from(std::process::id()).expect("a process id"));
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first, &mut dials).await;
    // Booked for the person as the node's loop books a machine it
    // is told to dial, which nothing here stands in for.
    let _dial = skiff.book_for(&made);
    osprey_links_lacking(&skiff, &["atoll"]);
    let fed = async {
        while !told("so the start it linked for waits 900s at most") {
            let answered = turn(&mut first).await;
            assert!(
                answered.is_none(),
                "the start osprey linked for waits for it to be fed: {answered:?}"
            );
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(PATIENCE, fed)
        .await
        .expect("the log is told the start osprey linked for waits to be fed");
    let mut second =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_beside(&mut second).await;
    fs::remove_dir_all(procs_of(&socket)).expect("the asker's process ends");
    osprey_links_lacking(&skiff, &[]);
    let asked = tokio::time::timeout(PATIENCE, &mut second)
        .await
        .expect("osprey fed, the start waits no longer")
        .expect_err("no link reaches osprey in this test");
    assert!(
        asked.contains(ASKED_OF_OSPREY),
        "fed, it is placed on the person's machine as the person's, who asked it: {asked}"
    );
    assert!(
        waited_beside_until(
            &asked,
            "osprey's own record no longer said a session there would lack atoll"
        ),
        "and its refusal says last how long it waited beside, and that the machine \
         was fed: {asked}"
    );
}

//! A start beside weighed again as the realm's machines move: the
//! log is told nothing anew of this machine's launcher, the start
//! goes to a machine that comes to take it, one place elsewhere
//! takes one of two starts beside, and a weighing that ends no wait
//! is kept in no log.

use super::*;

// A start beside is weighed again at every move of the realm's
// machines, and each weighing said anew that this machine's launcher
// runs no agent's work: a line a move for each start beside, for as
// long as a quarter hour. The look that ends no wait says it no more.
#[tokio::test]
async fn a_start_beside_weighed_again_as_machines_move_says_a_launcher_no_more() {
    const UNPLACED_HERE: &str = "an agent's run or held start isn't placed here";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let who = skiff.asker_of_a_make().await;
    let asked = start_of_osprey(true);
    let work = placed_as(&asked);
    let ground = (Some(crate::declared::Kind::Strict), Screen::Held);
    let admits = skiff.admits_as(&who);
    let _ = skiff.weigh(&work, Counts::Never, (ground.0, ground.1, &admits), &[]);
    let before = told_times(UNPLACED_HERE);
    assert!(
        before > 0,
        "a held start weighed here is told this machine's launcher runs none"
    );
    let (realm, moved) = watch::channel(0_u64);
    let mut look = std::pin::pin!(skiff.taken_elsewhere(&work, (ground.0, ground.1, &who), moved));
    for moving in 1..=3 {
        realm
            .send(moving)
            .expect("the look hears the machines move");
        assert!(
            turn(&mut look).await.is_none(),
            "no machine takes the start, so its wait goes on"
        );
    }
    assert_eq!(
        told_times(UNPLACED_HERE),
        before,
        "weighed again at each of three moves, the log is told nothing anew of the launcher"
    );
}

// The start beside watched the one machine and was never weighed again,
// so a machine that came to take it meanwhile left it waiting out
// osprey's time. It is weighed again each time the realm's machines
// move, and goes where placement then puts it.
#[tokio::test]
async fn a_start_beside_a_worker_machine_goes_to_a_machine_that_comes_to_take_it() {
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
    let anywhere_else = Start {
        work: work(vec![Need::Other("skiff".to_owned())]),
        may_cost: true,
        ..start_of_skiff()
    };
    let mut second = std::pin::pin!(skiff.placed((anywhere_else, at), None, Screen::Ground, false));
    until_beside(&mut second).await;
    // A move that mends nothing first: the wait goes round, and
    // is weighed again at the move after.
    osprey_reads(&skiff, |_| {});
    for _ in 0..8 {
        let answered = turn(&mut second).await;
        assert!(
            answered.is_none() && !told("would take the start"),
            "a move that brings no place ends no wait: {answered:?}"
        );
        tokio::task::yield_now().await;
    }
    heron_links(&skiff);
    let asked = tokio::time::timeout(PATIENCE, &mut second)
        .await
        .expect("a machine that takes it ends its wait beside osprey's start")
        .expect_err("no link reaches heron in this test");
    assert!(
        asked.contains("no link reaches heron now")
            && told("heron would take the start")
            && waited_beside_until(&asked, "heron would take it"),
        "it was asked of heron, and it and the log are told why its wait ended: {asked}"
    );
}

// The look that ended a wait counted nothing, so one free place
// elsewhere ended the wait of every start beside, and those the counted
// weighing then turned away went on to a make with the machine's time
// still running. The place is counted as the wait ends: heron, holding
// one session, takes one of two starts beside, and the other waits on
// until osprey is fed. Which of the two it takes is the one whose asker
// is proved first, so either may be; and the placements' log keeps
// heron's start once, and of the other only where it went once fed.
#[tokio::test]
async fn one_place_elsewhere_takes_one_of_two_starts_beside_a_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let kept = dir.path().join("placements");
    skiff.placements = Some(Arc::new(placements::Log::at(kept.clone())));
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first, &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    let anywhere_else = || Start {
        work: work(vec![Need::Other("skiff".to_owned())]),
        may_cost: true,
        ..start_of_skiff()
    };
    let told_times = |words: &str| {
        let said = crate::lines::said();
        said.iter().filter(|line| line.contains(words)).count()
    };
    let mut second =
        std::pin::pin!(skiff.placed((anywhere_else(), at), None, Screen::Ground, false));
    until_beside(&mut second).await;
    let mut third =
        std::pin::pin!(skiff.placed((anywhere_else(), at), None, Screen::Ground, false));
    let both = async {
        while told_times(WAITS_BESIDE) < 2 {
            let answered = turn(&mut third).await;
            assert!(
                answered.is_none(),
                "the third waits beside too: {answered:?}"
            );
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(PATIENCE, both)
        .await
        .expect("the log is told both wait beside the start osprey linked for");
    skiff.lock().promised.insert("heron".to_owned(), 1);
    // A machine is booked, so who asks is read between a wait's end
    // and the start's own weighing, as it is on a realm that lends.
    skiff.book_for(&made_by("/usr/bin/lend", "wren", a_day_out()));
    let before = starts_kept(&kept).len();
    heron_links(&skiff);
    // Turn about, so each has seen heron before either is asked there.
    let taken = async {
        loop {
            if let Some(answered) = turn(&mut second).await {
                break (answered, true);
            }
            if let Some(answered) = turn(&mut third).await {
                break (answered, false);
            }
            tokio::task::yield_now().await;
        }
    };
    let (asked, the_second) = tokio::time::timeout(PATIENCE, taken)
        .await
        .expect("heron takes one of the two");
    let asked = asked.expect_err("no link reaches heron in this test");
    assert!(
        asked.contains("no link reaches heron now"),
        "one was asked of heron: {asked}"
    );
    let other = if the_second { &mut third } else { &mut second };
    let waits = turn(other).await;
    assert!(
        waits.is_none(),
        "the start heron has no room for waits on beside: {waits:?}"
    );
    osprey_links_lacking(&skiff, &[]);
    let fed = tokio::time::timeout(PATIENCE, other)
        .await
        .expect("osprey fed, the other waits no longer")
        .expect_err("no link reaches a machine in this test");
    assert!(
        told("osprey's own record no longer says a session there would lack atoll"),
        "the other waited until osprey was fed: {fed}"
    );
    assert_eq!(
        told_times("heron would take the start"),
        1,
        "the log is told heron takes one start, not both"
    );
    let went: Vec<String> = starts_kept(&kept)
        .into_iter()
        .skip(before)
        .map(|record| match record.decision.placement {
            Placement::Placed { machine, .. } => machine,
            Placement::Pending { .. } | Placement::Refused { .. } => "nowhere".to_owned(),
        })
        .collect();
    assert_eq!(
        went,
        ["heron", "osprey"],
        "each start is kept once, where it went: {fed}"
    );
}

// The counted weighing was kept in the placements' log though it placed
// nothing, as a start refused, each time the realm moved while the
// start waited on; and the look that finds the place read who asks as
// the wait began, so where that had changed since, every move ran one.
// A weighing that ends no wait is kept nowhere, and the look reads who
// asks as it was last read. Heron is booked for nobody told once the
// wait began, so it is none of this asker's by then.
#[tokio::test]
async fn a_start_beside_that_no_place_takes_is_kept_in_no_log_as_the_realm_moves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let kept = dir.path().join("placements");
    skiff.placements = Some(Arc::new(placements::Log::at(kept.clone())));
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first, &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    let anywhere_else = Start {
        work: work(vec![Need::Other("skiff".to_owned())]),
        may_cost: true,
        ..start_of_skiff()
    };
    let mut second = std::pin::pin!(skiff.placed((anywhere_else, at), None, Screen::Ground, false));
    until_beside(&mut second).await;
    let before = starts_kept(&kept).len();
    skiff.book_for(&made_by("/usr/bin/lend", "heron", a_day_out()));
    for _ in 0..3 {
        heron_links(&skiff);
        // No log is told of a look that ends no wait, so a clock
        // bounds each: time for who asks to be read apart.
        let until = tokio::time::Instant::now() + Duration::from_millis(200);
        while tokio::time::Instant::now() < until {
            let waits = turn(&mut second).await;
            assert!(
                waits.is_none(),
                "heron is none of its asker's, so it waits on: {waits:?}"
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
    let since = starts_kept(&kept).split_off(before);
    assert!(
        since.is_empty(),
        "a start that waits on is kept as no start refused: {since:?}"
    );
}

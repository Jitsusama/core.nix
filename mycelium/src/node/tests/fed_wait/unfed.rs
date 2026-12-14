//! What the wait for a machine to be fed goes on through and what
//! ends it, how long a machine left unfed is kept so, what has one
//! waited for again, and that one watch stands for a machine however
//! many starts waited.

use super::*;

// The wait ended the moment the machine's link dropped, as one out of
// reach lays no taint for what it lacks, and the start was refused for
// being out of reach; the machine was fed later and stood empty. A link
// that dropped says nothing of whether the machine was fed, so the
// start waits through it.
#[tokio::test]
async fn a_start_waiting_for_a_machine_to_be_fed_waits_through_a_link_that_drops() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut placed =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    let dialled = tokio::select! {
        reply = &mut placed => panic!("the start waits for osprey to link: {reply:?}"),
        dialled = tokio::time::timeout(PATIENCE, dials.recv()) => dialled,
    };
    assert!(dialled.is_ok_and(|dialled| dialled.is_some()));
    osprey_links_lacking(&skiff, &["delta"]);
    let waited = turn(&mut placed).await;
    assert!(
        waited.is_none() && told(WAITS_FOR_DELTA),
        "it waits while the machine lacks: {waited:?}"
    );
    osprey_reads(&skiff, |osprey| osprey.state = Readiness::Unreachable);
    let waited = turn(&mut placed).await;
    assert!(
        waited.is_none() && !told(FED) && !told(UNFED),
        "a link that dropped says nothing of whether the machine was fed, so it waits \
         still: {waited:?}"
    );
    osprey_links_lacking(&skiff, &[]);
    let asked = tokio::time::timeout(PATIENCE, &mut placed)
        .await
        .expect("linked again and fed, the start goes on");
    let said = asked.expect_err("no link reaches osprey in this test");
    assert!(
        said.contains(ASKED_OF_OSPREY) && !said.contains("was given"),
        "it was placed on osprey and asked there: {said}"
    );
}

// A machine whose account will never hold the thing says so at every
// link, and each start that woke it waited a quarter of an hour for the
// refusal it had at once before. One given its time that stayed unfed
// is not given it again while it lacks the same.
#[tokio::test]
async fn a_machine_given_its_time_and_left_unfed_is_waited_for_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    {
        let mut placed =
            std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
        let dialled = tokio::select! {
            reply = &mut placed => panic!("the start waits for osprey to link: {reply:?}"),
            dialled = tokio::time::timeout(PATIENCE, dials.recv()) => dialled,
        };
        assert!(dialled.is_ok_and(|dialled| dialled.is_some()));
        osprey_links_lacking(&skiff, &["delta"]);
        let refused = tokio::time::timeout(PATIENCE, &mut placed)
            .await
            .expect("it waits no longer than a machine has to be fed")
            .expect_err("a machine never fed takes no start");
        assert!(
            refused.contains("osprey was given 1s to be handed what it lacks"),
            "the first start waits out the machine's time: {refused}"
        );
    }
    // From here a wait would outlast the test's patience.
    skiff.lock().fed_within = None;
    osprey_is_stopped_again(&skiff);
    {
        let mut placed =
            std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
        let dialled = tokio::select! {
            reply = &mut placed => panic!("the start waits for osprey to link: {reply:?}"),
            dialled = tokio::time::timeout(PATIENCE, dials.recv()) => dialled,
        };
        assert!(dialled.is_ok_and(|dialled| dialled.is_some()));
        osprey_links_lacking(&skiff, &["delta"]);
        let refused = tokio::time::timeout(PATIENCE, &mut placed)
            .await
            .expect("a machine that lacks the same still is waited for no more")
            .expect_err("a machine that lacks a thing takes no start");
        let before = "osprey was given 1s before to be handed what it lacks, and \
                      lacks the same still";
        assert!(
            refused.contains("would lack delta") && refused.contains(before),
            "the next start it links for is refused at once, and told why, by the \
             time it was given and not the time a machine is given now: {refused}"
        );
        assert!(
            told(
                "would lack delta still, as when it was given 1s to be handed that, so \
                 the start it linked for waits for nothing"
            ),
            "and the log is told it waited for nothing: {:?}",
            crate::lines::said()
        );
    }
    osprey_is_stopped_again(&skiff);
    let mut placed =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    let dialled = tokio::select! {
        reply = &mut placed => panic!("the start waits for osprey to link: {reply:?}"),
        dialled = tokio::time::timeout(PATIENCE, dials.recv()) => dialled,
    };
    assert!(dialled.is_ok_and(|dialled| dialled.is_some()));
    osprey_links_lacking(&skiff, &["github"]);
    let waited = turn(&mut placed).await;
    assert!(
        waited.is_none() && told("would lack github, so the start it linked for waits"),
        "a machine that lacks another thing was handed the first, so it is waited for \
         again: {waited:?}"
    );
}

// The test above never asked about the hour, nor of a machine away as
// its time ran out. That the hour ends a mark held, and so did that
// nothing is kept of a machine away; what the second is told of it did
// not. The hour is passed on the node's own clock, stopped for the
// moment, so no time is waited.
#[tokio::test]
async fn a_machine_left_unfed_is_waited_for_again_once_the_hour_is_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    let refused = left_unfed(&skiff, &mut dials, &["delta"]).await;
    assert!(refused.contains("was given 1s to be handed what it lacks"));
    tokio::time::pause();
    tokio::time::advance(UNFED_STANDS).await;
    tokio::time::resume();
    assert!(
        waits_to_be_fed_delta(&skiff, &mut dials).await,
        "the hour up, a machine that lacks the same is given its time again: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn nothing_is_kept_of_a_machine_out_of_reach_as_its_time_ran_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    {
        let at = jiff::Timestamp::now().as_millisecond();
        let mut placed =
            std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
        until_dialled(&mut placed, &mut dials).await;
        osprey_links_lacking(&skiff, &["delta"]);
        let waited = turn(&mut placed).await;
        assert!(
            waited.is_none(),
            "it waits while the machine lacks: {waited:?}"
        );
        osprey_reads(&skiff, |osprey| osprey.state = Readiness::Unreachable);
        let refused = tokio::time::timeout(PATIENCE, &mut placed)
            .await
            .expect("it waits no longer than a machine has to be fed")
            .expect_err("a machine out of reach takes no start");
        assert!(
            refused.contains(
                "osprey was given 1s to be handed what it lacks, and it was out of \
                 reach as they ran out"
            ) && told("osprey was out of reach as the 1s it was given")
                && !told(UNFED),
            "neither the refusal nor the log says it wasn't handed the thing, which \
             nothing showed: {refused}"
        );
    }
    assert!(
        waits_to_be_fed_delta(&skiff, &mut dials).await,
        "a machine away as its time ran out may have been fed since, so it is given \
         its time again: {:?}",
        crate::lines::said()
    );
}

// The hour's test crosses the whole hour in one step, so it never asked
// that a machine is kept as unfed until then, nor that nothing is kept
// of it after; nothing asked what a machine that falls silent shows,
// nor what a machine made under the name of one kept as unfed is given.
// All held; these pin them.
#[tokio::test]
async fn a_machine_left_unfed_is_kept_so_until_its_hour_is_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    left_unfed(&skiff, &mut dials, &["delta"]).await;
    // A minute short of the hour, so a runner that stalls for less
    // while the clock runs again fails nothing.
    let short = Duration::from_secs(60);
    tokio::time::pause();
    tokio::time::advance(UNFED_STANDS.saturating_sub(short)).await;
    tokio::time::resume();
    let refused = refused_as_unfed_still(&skiff, &mut dials, &["delta"]).await;
    assert!(
        refused.is_some(),
        "a minute short of its hour it is kept as unfed still: {:?}",
        crate::lines::said()
    );
    tokio::time::pause();
    tokio::time::advance(short).await;
    tokio::time::resume();
    until_nothing_is_kept(&skiff).await;
    assert!(
        waits_to_be_fed_delta(&skiff, &mut dials).await,
        "the hour up, it is given its time again: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn a_machine_left_unfed_that_falls_silent_is_kept_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    left_unfed(&skiff, &mut dials, &["delta"]).await;
    watched().await;
    osprey_reads(&skiff, |osprey| {
        osprey.room.as_mut().expect("a room").lacks = None;
    });
    watched().await;
    let refused = refused_as_unfed_still(&skiff, &mut dials, &["delta"]).await;
    assert!(
        refused.is_some() && !told("as the time it was given to be handed that ran out"),
        "a machine that says nothing of what it lacks was not seen to be handed a \
         thing: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn a_machine_made_under_the_name_of_a_worker_machine_left_unfed_is_not_given_its_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    left_unfed(&skiff, &mut dials, &["delta"]).await;
    skiff.lock().fed_within = None;
    // Osprey reads linked and lacking the same still, as one made
    // under its name would at its first word.
    let later = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
    let made = made_by("/nowhere/provider", "osprey", later);
    let mut started =
        std::pin::pin!(skiff.start_once_linked(start_of_osprey(true), &made, None, &MADE));
    let refused = turn(&mut started)
        .await
        .expect("kept as unfed by its name, it is waited for no more")
        .expect_err("a machine that lacks a thing takes no start");
    assert!(
        refused.starts_with("osprey was made, but isn't what was offered, so it is let go: ")
            && refused.ends_with(
                "; osprey was given 1s before to be handed what it lacks, and lacks \
                 the same still"
            ),
        "a machine just made is told of the time its name was given: {refused}"
    );
}

// A machine left unfed was kept so for its hour whatever it said after,
// and its first word at a link is always that it lacks what it has not
// yet been handed. So one late feed cost a machine an hour of starts
// refused at once as lacking "the same still", though it was handed the
// thing in between. Seen to say another thing, it is given its time
// again.
#[tokio::test]
async fn a_machine_seen_fed_since_its_time_ran_out_is_waited_for_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    let refused = left_unfed(&skiff, &mut dials, &["delta"]).await;
    assert!(refused.contains("was given 1s to be handed what it lacks"));
    // The feed comes late: the machine, up still, says it lacks nothing.
    osprey_links_lacking(&skiff, &[]);
    until_told(
        "osprey's own record says a session there would lack nothing, where it lacked \
         delta as the time it was given to be handed that ran out",
    )
    .await;
    assert!(
        waits_to_be_fed_delta(&skiff, &mut dials).await,
        "its feed works, so the next start it links for waits for it: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn a_machine_seen_fed_in_part_since_its_time_ran_out_is_waited_for_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    left_unfed(&skiff, &mut dials, &["delta", "github"]).await;
    watched().await;
    // Away, whatever its record says there, and back saying the
    // same shows nothing.
    osprey_reads(&skiff, |osprey| {
        links_lacking(osprey, &["github"]);
        osprey.state = Readiness::Unreachable;
    });
    watched().await;
    osprey_links_lacking(&skiff, &["delta", "github"]);
    watched().await;
    let refused = refused_as_unfed_still(&skiff, &mut dials, &["delta", "github"]).await;
    assert!(
        refused.is_some() && !told("as the time it was given to be handed that ran out"),
        "saying the same again, it was handed nothing, so it is kept as unfed: {:?}",
        crate::lines::said()
    );
    osprey_links_lacking(&skiff, &["github"]);
    until_told(
        "osprey's own record says a session there would lack github, where it lacked \
         delta and github as the time it was given to be handed that ran out",
    )
    .await;
    // Asked of a machine that lacks both again, which one kept as
    // unfed still would be refused for at once.
    osprey_is_stopped_again(&skiff);
    let (refused, waits) = woken_lacking(&skiff, &mut dials, &["delta", "github"]).await;
    assert!(
        refused.is_none() && waits,
        "handed one of the two, its feed works: {refused:?} {:?}",
        crate::lines::said()
    );
}

// The wait went on through any way of being away, as through a link
// that dropped. A machine stopped again, or one that is the realm's no
// more, is reached by no feed, so the start held its whole time for it,
// a made machine paid for meanwhile, and was then told the machine
// wasn't handed the thing. It waits no longer, and says why.
#[tokio::test]
async fn a_start_waits_no_longer_for_a_machine_stopped_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    {
        let at = jiff::Timestamp::now().as_millisecond();
        let mut placed =
            std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
        until_dialled(&mut placed, &mut dials).await;
        osprey_links_lacking(&skiff, &["delta"]);
        let waited = turn(&mut placed).await;
        assert!(
            waited.is_none(),
            "it waits while the machine lacks: {waited:?}"
        );
        // It let go of the asking it rode as osprey linked, so none
        // stands by now.
        osprey_is_stopped(&skiff);
        let refused = turn(&mut placed)
            .await
            .expect("stopped again, it is waited for no longer")
            .expect_err("a stopped machine takes no start");
        assert_eq!(
            refused,
            "osprey was started again, but was stopped as it waited to be handed \
             what it lacks, and is kept as it stands",
            "the refusal says why the wait ended, and nothing of a time nor of what \
             the realm's machines are"
        );
        assert!(
            told("osprey was stopped ")
                && told("where no feed reaches it, so the start it linked for waits no longer")
                && !told(UNFED),
            "and so does the log: {:?}",
            crate::lines::said()
        );
    }
    // Asked again within the time the asking's answer stands for:
    // the machine it started is stopped, so its provider is asked
    // anew, where a start sharing the old answer would wait five
    // minutes for a link nothing brings.
    let (refused, waits) = woken_lacking(&skiff, &mut dials, &["delta"]).await;
    assert!(
        refused.is_none() && waits,
        "it was never given its time, so nothing is kept of it: {refused:?} {:?}",
        crate::lines::said()
    );
    let asked = fs::read_to_string(dir.path().join("asked")).expect("what its provider was asked");
    assert_eq!(
        asked.lines().count(),
        2,
        "its provider is asked to start it once for each start: {asked}"
    );
}

#[tokio::test]
async fn a_start_waits_no_longer_for_a_machine_that_left_the_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut placed =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut placed, &mut dials).await;
    osprey_links_lacking(&skiff, &["delta"]);
    let waited = turn(&mut placed).await;
    assert!(
        waited.is_none(),
        "it waits while the machine lacks: {waited:?}"
    );
    osprey_reads(&skiff, |osprey| {
        let left = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(1);
        osprey.declared.as_mut().expect("declared").leaves_at = Some(left);
    });
    let refused = turn(&mut placed)
        .await
        .expect("gone, it is waited for no longer")
        .expect_err("a machine that left takes no start");
    assert_eq!(
        refused,
        "osprey was started again, but left the realm as it waited to be handed \
         what it lacks",
        "the refusal says why the wait ended, and nothing of a time, of what the \
         realm's machines are, nor of keeping a machine that left"
    );
}

// A machine that stops saying what it lacks takes the start, as a
// machine that says none of it does, and the log was told it "was
// handed what its room lacked", which nothing showed. It is told what
// the machine says no longer.
#[tokio::test]
async fn a_machine_that_stops_saying_what_it_lacks_is_not_said_to_be_fed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut placed =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut placed, &mut dials).await;
    osprey_links_lacking(&skiff, &["delta"]);
    let waited = turn(&mut placed).await;
    assert!(
        waited.is_none(),
        "it waits while the machine lacks: {waited:?}"
    );
    osprey_reads(&skiff, |osprey| {
        osprey.room.as_mut().expect("a room").lacks = None;
    });
    let asked = tokio::time::timeout(PATIENCE, &mut placed)
        .await
        .expect("a machine that says nothing of what it lacks takes the start");
    let said = asked.expect_err("no link reaches osprey in this test");
    assert!(said.contains(ASKED_OF_OSPREY), "it was asked there: {said}");
    assert!(
        told("osprey's own record no longer says a session there would lack delta, ")
            && !told("was handed"),
        "the log says what the machine no longer says, not that it was handed a \
         thing: {:?}",
        crate::lines::said()
    );
}

// A machine with no record read as one that left the realm, though a
// record that can't be read for a moment looks the same, so one failed
// read refused the start, said the machine left, and on a make let go
// the machine made for it. Only a record that says it left ends the
// wait; none is waited through, as a link that dropped is.
#[tokio::test]
async fn a_start_waits_on_for_a_machine_whose_record_cannot_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut placed =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut placed, &mut dials).await;
    osprey_links_lacking(&skiff, &["delta"]);
    let waited = turn(&mut placed).await;
    assert!(
        waited.is_none(),
        "it waits while the machine lacks: {waited:?}"
    );
    let mut osprey = (skiff.store.machines().into_iter())
        .find(|one| one.name == "osprey")
        .expect("skiff knows osprey");
    skiff.store.take_away_machine("osprey");
    skiff.said.machines.send_modify(|moved| *moved += 1);
    let waited = turn(&mut placed).await;
    assert!(
        waited.is_none(),
        "a record that isn't there says nothing of the machine, so it waits on: {waited:?}"
    );
    // Read again, fed meanwhile.
    links_lacking(&mut osprey, &[]);
    skiff.store.put_machine(&osprey).expect("osprey is kept");
    skiff.said.machines.send_modify(|moved| *moved += 1);
    let asked = tokio::time::timeout(PATIENCE, &mut placed)
        .await
        .expect("fed, the machine takes the start");
    let said = asked.expect_err("no link reaches osprey in this test");
    assert!(said.contains(ASKED_OF_OSPREY), "it was asked there: {said}");
}

// A machine kept as unfed was taken out, and the log told it "was
// handed something since", whenever it said anything but the names it
// lacked as they were first said. A machine that lacks more beside was
// handed nothing, and neither was one that says the same names in
// another order; the next start each linked for then waited a quarter
// of an hour for a thing never held. Only a name gone shows a feed.
#[tokio::test]
async fn a_machine_left_unfed_that_lacks_more_since_is_kept_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    left_unfed(&skiff, &mut dials, &["delta"]).await;
    watched().await;
    osprey_links_lacking(&skiff, &["delta", "github"]);
    watched().await;
    let refused = refused_as_unfed_still(&skiff, &mut dials, &["delta"]).await;
    assert!(
        refused.is_some() && !told("so it was handed something since"),
        "lacking more beside, it was handed nothing: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn a_machine_left_unfed_that_says_the_same_in_another_order_is_kept_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    left_unfed(&skiff, &mut dials, &["delta", "github"]).await;
    watched().await;
    osprey_links_lacking(&skiff, &["github", "delta"]);
    watched().await;
    let refused = refused_as_unfed_still(&skiff, &mut dials, &["github", "delta"]).await;
    assert!(
        refused.is_some() && !told("so it was handed something since"),
        "the same names in another order are the same: {:?}",
        crate::lines::said()
    );
}

// Each start that waited on one machine and ran out began a watch of
// it, so starts asked together left as many watches as there were
// starts, each waking at every word of any machine for the hour. One
// watch stands for a machine, whatever number of starts waited. Counted
// by the tasks the node's runtime holds, the one thing that shows it.
#[tokio::test]
async fn starts_that_waited_together_leave_one_watch_of_the_worker_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    let tasks = || {
        tokio::runtime::Handle::current()
            .metrics()
            .num_alive_tasks()
    };
    let before = tasks();
    let at = jiff::Timestamp::now().as_millisecond();
    let both = async {
        tokio::join!(
            skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false),
            skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false),
        )
    };
    let mut both = std::pin::pin!(both);
    until_dialled(&mut both, &mut dials).await;
    osprey_links_lacking(&skiff, &["delta"]);
    let (first, second) = tokio::time::timeout(PATIENCE, &mut both)
        .await
        .expect("neither waits longer than a machine has to be fed");
    for refused in [first, second] {
        let refused = refused.expect_err("a machine never fed takes no start");
        assert!(
            refused.contains("osprey was given 1s to be handed what it lacks"),
            "each waited out the machine's time: {refused}"
        );
    }
    watched().await;
    assert_eq!(
        tasks(),
        before + 1,
        "one task watches the machine, for both starts that waited on it"
    );
}

// The refusal for a machine that went away as it waited was put
// together as any is, from what keeps the work off the machine, so of
// one stopped it said too what the machine lacks, of one gone that "the
// realm knows no machine", and of one just made that it "was stopped
// again", which had never been stopped. It says what happened and what
// becomes of the machine, no more.
#[tokio::test]
async fn a_start_of_a_machine_just_made_says_it_was_stopped_as_its_room_waited() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    osprey_links_lacking(&skiff, &["delta"]);
    let later = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
    let made = made_by("/nowhere/provider", "osprey", later);
    let mut started =
        std::pin::pin!(skiff.start_once_linked(start_of_osprey(true), &made, None, &MADE));
    let waited = turn(&mut started).await;
    assert!(
        waited.is_none(),
        "it waits while the machine lacks: {waited:?}"
    );
    osprey_is_stopped(&skiff);
    let refused = turn(&mut started)
        .await
        .expect("stopped, it is waited for no longer")
        .expect_err("a stopped machine takes no start");
    assert_eq!(
        refused,
        "osprey was made, but was stopped as it waited to be handed what it \
         lacks, so it is let go"
    );
}

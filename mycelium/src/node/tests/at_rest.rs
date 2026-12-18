//! The links a node lets rest, and dials again: an agents' machine nothing
//! keeps has its link dropped only where the node was started saying so,
//! once its row rested at every look for as long as the pace says; it reads
//! rested in what the node answers, and out of reach to every judge of the
//! node; and it is dialled again before anything is asked of it, as a
//! machine beside tells of a session on it, as no machine names it any
//! more, as ground runs short, and after an hour.

use super::rests::{itself, machines, others};
use super::rests_more::{MACHINES, linking, row};
use super::shown_alone::{Home, home_given, tells};
use super::*;
use crate::link::at_rest::{AtRest, DIALLED_FOR, Pace, SAID};

/// Why the node lets a link rest, as the row's rest is asked.
const WHY: &str = "nothing is on it, and a room beside names it";

/// The machine `name` as it says itself now: that it links each of
/// `beside` itself and its link with each stands, and that its node
/// holds `holds` programs running.
fn linking_each(name: &str, beside: &[&str], holds: u32) -> link::Frame {
    let said = itself(name, beside, Some(holds), Duration::ZERO);
    let link::Frame::Machine(mut said) = said else {
        panic!("a machine's word of itself");
    };
    said.links = beside.iter().map(|&one| one.to_owned()).collect();
    link::Frame::Machine(said)
}

/// How the node at `skiff` answers that `machine` stands, once
/// `settled` holds of it: its state, and the word it is stopped by.
async fn stands(skiff: &Home, machine: &str, settled: impl Fn(&Value) -> bool) -> Value {
    let last = std::cell::RefCell::new(Value::Null);
    let asking = async {
        loop {
            let reply = skiff.answers("\"Machines\"").await;
            let all = reply["Ok"]["Machines"].as_array().cloned();
            let one = (all.into_iter().flatten()).find(|one| one["name"] == machine);
            let one = one.unwrap_or_default();
            if settled(&one) {
                return one;
            }
            last.replace(json!({"state": one["state"], "stopped": one["stopped"]}));
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let Ok(said) = tokio::time::timeout(PATIENCE, asking).await else {
        panic!(
            "{machine} never stood so; it last stood as {}",
            last.borrow()
        );
    };
    said
}

/// Skiff's node linking each of [`MACHINES`] ([`linking`]), each claim
/// held in the place of its machine, so one can be let go.
fn linking_machines(dir: &Path) -> (Shared<Memory>, Vec<Option<store::Claim>>) {
    let (shared, claims) = linking(dir, &MACHINES);
    (shared, claims.into_iter().map(Some).collect())
}

/// Lets the link `shared` keeps with `machine` rest since `since`,
/// as its way in would: the claim among `claims` is dropped, the
/// machine marked out of reach, and its rest asked and taken.
fn rested(shared: &Shared<Memory>, claims: &mut [Option<store::Claim>], machine: &str, since: i64) {
    let place = (MACHINES.iter().position(|one| *one == machine)).expect("a machine of the kit");
    drop(claims[place].take().expect("its link is kept"));
    let marked = rest_marked(&shared.store, machine, since * 1000);
    assert_eq!(marked, "it reads out of reach, with no ending counted");
    assert!(shared.at_rest.ask(machine, WHY), "its rest is asked");
    shared.at_rest.taken(machine, since).expect("and taken");
}

/// How often the log of this test's thread says `line`.
fn times_said(line: &str) -> usize {
    let said = crate::lines::said();
    said.iter().filter(|one| *one == line).count()
}

// Joel on 8 December 2026: «we should not be relying on my laptop, it
// is heavily loaded». A node started saying it lets links rest drops
// the link of each room nothing keeps, three kept as ground, and what
// it answers reads each as rested, not lost. KP0L6A's term for it
// (901cb74d): what a room at rest gains by a road that isn't home's
// is heard at home, within a bound, by a road that is named. The
// road is the room beside it, which tells home who lives on a room
// home links no longer; the bound is one look after it tells.
#[tokio::test]
async fn a_machine_let_rest_is_dialled_again_as_a_machine_beside_tells_of_a_session_on_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "heron", "kestrel", "osprey", "tern", "wren"];
    let workers: Vec<_> = names.iter().map(|&name| (name, true)).collect();
    let pace = Pace {
        every: Duration::from_millis(20),
        apart: 0,
        ..Pace::USUAL
    };
    let resting = |given: &mut Given| given.rests = Some(pace);
    let (skiff, mut played) = home_given(dir.path(), &store, &workers, &names, resting);
    for (played_machine, name) in played.iter_mut().zip(names) {
        played_machine.opens(&others(&names, name)).await;
        played_machine
            .says(&[linking_each(name, &others(&names, name), 0)])
            .await;
    }

    let rests = |one: &Value| one["state"] == "stopped";
    for name in ["osprey", "tern", "wren"] {
        let rested = stands(&skiff, name, rests).await;
        assert_eq!(
            rested["stopped"]["by"],
            format!("{WHY}; {SAID}"),
            "{name} reads stopped on the node's own word that it let its link rest"
        );
        assert_eq!(
            store.endings(name, 0),
            0,
            "and no ending is counted of it: a rest is no drop"
        );
    }
    let ground = |machine: &str| json!({"machine": machine, "keeps": ["ground"], "named_by": 2});
    machines(
        &skiff,
        json!([ground("gull"), ground("heron"), ground("kestrel")]),
    )
    .await;

    played[0].says(&[tells("s-wren", "WRENAA", "wren")]).await;

    let wren = &mut played[5];
    wren.opens(&others(&names, "wren")).await;
    wren.says(&[linking_each("wren", &others(&names, "wren"), 1)])
        .await;
    let ready = stands(&skiff, "wren", |one| one["state"] == "ready").await;
    assert_eq!(
        ready["stopped"],
        Value::Null,
        "dialled again, wren reads as its own word says"
    );
}

// A link dialled out of its rest comes up before its machine's word
// does, and until that word is read the node has of it what it said
// before the rest: that nothing is on it. A look between the two let
// the link rest again under whatever had it dialled, where the pace
// lets a row rest that soon. Two gates were red by it on 9 December
// 2026, in the test above: its look, every 20 milliseconds, fell
// between the two once the budget of dials had the dial wait its
// turn, where before it the dial followed the look that asked it
// and the word was read long before the next. Time stands still but
// for what the test moves.
#[tokio::test(start_paused = true)]
async fn a_link_dialled_out_of_its_rest_is_let_rest_no_sooner_than_it_is_awaited() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut claims) = linking_machines(dir.path());
    let pace = Pace {
        apart: 0,
        ..Pace::USUAL
    };
    let began = jiff::Timestamp::now();
    rested(&skiff, &mut claims, "wren", began.as_second());
    assert!(
        skiff
            .at_rest
            .dial("wren", "a room beside tells of a session there"),
        "wren, at rest, is dialled again"
    );
    // Its link comes up: the claim is taken and its record reads in
    // reach again, by what wren said before its rest.
    let claim = skiff.store.claim("wren").expect("the claim is asked for");
    let _claim = claim.expect("no link holds it");
    let _ = store::reached(&skiff.store, "wren");
    assert_eq!(
        row(&skiff, "wren")["rests"],
        true,
        "its row would rest, on its word from before the rest"
    );

    let mut due = rested::Due::new();
    skiff.rest_look(&mut due, pace, began);
    assert_eq!(
        skiff.at_rest.taken("wren", 0),
        None,
        "no rest is asked of a link dialled out of its rest while what named it awaits it"
    );

    tokio::time::advance(DIALLED_FOR).await;
    skiff.rest_look(&mut due, pace, began);
    skiff
        .at_rest
        .taken("wren", 0)
        .expect("awaited no longer, it rests as its row says");
}

// A row is counted toward a rest only from when its link is awaited
// no longer: what it was counted from before its link came to be
// awaited is let go. The look skipped a link awaited and left what
// it had counted standing, so a row counted before its rest was
// asked, a link in between, rested at the look the minute ended
// and not a whole stretch after it, as the page says it does (the
// tests' keeper's rows of 9 December 2026, and its council's F1,
// F2). The stretch here is a minute, so a count from the minute's
// end is told from one that ran through it.
#[tokio::test(start_paused = true)]
async fn a_row_counted_before_its_link_was_awaited_is_counted_anew_from_the_minutes_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut claims) = linking_machines(dir.path());
    let pace = Pace {
        apart: 60,
        ..Pace::USUAL
    };
    let began = jiff::Timestamp::now();
    let on = |seconds: i64| began + jiff::SignedDuration::from_secs(seconds);
    let mut due = rested::Due::new();
    skiff.rest_look(&mut due, pace, began);
    assert!(due.contains_key("wren"), "wren's row is counted from now");

    rested(&skiff, &mut claims, "wren", began.as_second());
    assert!(
        skiff.at_rest.dial("wren", "a start names it"),
        "wren, at rest, is dialled again"
    );
    let claim = skiff.store.claim("wren").expect("the claim is asked for");
    let _claim = claim.expect("no link holds it");
    let _ = store::reached(&skiff.store, "wren");
    skiff.rest_look(&mut due, pace, on(10));
    assert!(
        !due.contains_key("wren"),
        "awaited, it is counted no longer from before its rest"
    );

    tokio::time::advance(DIALLED_FOR).await;
    skiff.rest_look(&mut due, pace, on(60));
    assert_eq!(
        skiff.at_rest.taken("wren", 0),
        None,
        "at the minute's end no rest is asked of it: it is counted from there"
    );
    skiff.rest_look(&mut due, pace, on(119));
    assert_eq!(
        skiff.at_rest.taken("wren", 0),
        None,
        "nor a second short of a whole stretch after the minute"
    );
    skiff.rest_look(&mut due, pace, on(120));
    skiff
        .at_rest
        .taken("wren", 0)
        .expect("a whole stretch after the minute's end, it rests as its row says");
}

// A link rests only once its row said so at every look for as long
// as the pace says, so one look at a room between two pieces of work
// drops nothing. KP0L6A's term (901cb74d): a rest is refused, and the
// log says why, where the room holds anything of his; what holds it
// is what keeps its row, here a run handed on to it.
#[tokio::test]
async fn a_row_kept_before_its_rest_is_due_isnt_let_rest_and_the_log_says_what_keeps_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _claims) = linking(dir.path(), &MACHINES);
    let pace = Pace {
        apart: 60,
        ..Pace::USUAL
    };
    let began = jiff::Timestamp::now();
    let at = |seconds: i64| began + jiff::SignedDuration::from_secs(seconds);
    let mut due = rested::Due::new();

    skiff.rest_look(&mut due, pace, began);
    assert_eq!(
        skiff.at_rest.taken("wren", 0),
        None,
        "no rest is asked at the first look that finds its row resting"
    );
    let handed = skiff.demand.running_on("wren");
    skiff.rest_look(&mut due, pace, at(30));
    drop(handed);
    skiff.rest_look(&mut due, pace, at(60));

    let tern = skiff
        .at_rest
        .taken("tern", 0)
        .expect("tern's rest is asked");
    assert_eq!(tern.why, WHY, "its row rested at every look for a minute");
    assert_eq!(
        (
            skiff.at_rest.taken("wren", 0),
            skiff.at_rest.taken("gull", 0)
        ),
        (None, None),
        "wren's row was kept between, and gull is ground, so neither rests"
    );
    assert_eq!(
        times_said("wren's link is not let rest: it is kept by handed"),
        1,
        "and the log says once what kept wren: {:?}",
        crate::lines::said()
    );

    skiff.rest_look(&mut due, pace, at(120));
    skiff
        .at_rest
        .taken("wren", 0)
        .expect("wren rests once its row rested a minute through");
}

// A rest is never evidence: what the node answers of its machines
// says an agents' machine at rest stopped on the node's own word, which a
// person's list of machines reads as rested, and every judge of the
// node reads it out of reach, as its record says.
#[tokio::test]
async fn a_machine_at_rest_reads_stopped_to_who_asks_and_out_of_reach_to_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut claims) = linking_machines(dir.path());
    rested(&skiff, &mut claims, "wren", 7);

    let wren = |machines: Vec<facts::Machine>| {
        let wren = machines.into_iter().find(|one| one.name == "wren");
        wren.expect("wren is among the machines")
    };
    let Ok(Response::Machines(answered)) = skiff.answer(Request::Machines) else {
        panic!("the node says its machines");
    };
    let answered = wren(answered);
    let look = crate::swarm::Look {
        width: 120,
        colour: false,
        now: jiff::Timestamp::now().to_zoned(jiff::tz::TimeZone::UTC),
        shapes: crate::swarm::Shapes::default(),
    };
    let drawn = crate::machines::table(
        std::slice::from_ref(&answered),
        &[],
        &look,
        &Guarded::of(&[]),
    );
    let row = drawn.lines().nth(1).unwrap_or_default();
    assert!(
        row.contains("  rested  "),
        "a person's list reads it rested, neither lost nor stopped: {drawn}"
    );
    let stopped = answered.stopped.expect("stopped, in what it answers");
    assert!(stopped.rests() && stopped.runs_still() && !stopped.holds_off());
    assert_eq!(
        (answered.state, stopped.since, stopped.by),
        (Readiness::Stopped, 7, format!("{WHY}; {SAID}")),
        "on the node's word, since its link was dropped"
    );
    assert_eq!(
        (
            wren(skiff.others()).state,
            wren(skiff.store.machines()).state
        ),
        (Readiness::Unreachable, Readiness::Unreachable),
        "to the node itself, and in its record, it is out of reach"
    );
    assert_eq!(skiff.store.endings("wren", 0), 0, "with no ending counted");
}

// What home hears of an agents' machine at rest by no road is bounded too:
// it is dialled again after an hour whatever is known of it, when no
// machine whose link is kept names it any more, and, the one that rested
// longest first, when fewer machines than the ground stand linked with
// nothing on them. Each dial is one line in the log, saying why.
#[tokio::test]
async fn a_machine_at_rest_is_dialled_as_ground_runs_short_as_none_names_it_and_after_an_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut claims) = linking_machines(dir.path());
    let began = jiff::Timestamp::now();
    let mut due = rested::Due::new();
    rested(&skiff, &mut claims, "wren", began.as_second() - 5);
    rested(&skiff, &mut claims, "tern", began.as_second() - 10);
    let at_rest = |shared: &Shared<Memory>| -> Vec<String> {
        let all = shared.at_rest.all();
        all.into_iter().map(|(machine, _)| machine).collect()
    };

    skiff.rest_look(&mut due, Pace::USUAL, began);
    assert_eq!(
        at_rest(&skiff),
        ["tern", "wren"],
        "named, with ground enough linked, both rest on"
    );

    let handed = skiff.demand.running_on("kestrel");
    skiff.rest_look(&mut due, Pace::USUAL, began);
    assert_eq!(
        at_rest(&skiff),
        ["wren"],
        "kestrel is kept for its run, so two stand as ground: the room that rested \
         longest is dialled"
    );
    drop(handed);

    let short = Pace {
        most: 5,
        ..Pace::USUAL
    };
    skiff.rest_look(&mut due, short, began);
    assert!(at_rest(&skiff).is_empty(), "wren rested as long as it may");

    rested(&skiff, &mut claims, "kestrel", began.as_second());
    let linked = ["gull", "heron"];
    for name in linked {
        let said = itself(name, &others(&linked, name), Some(0), Duration::ZERO);
        let link::Frame::Machine(mut said) = said else {
            panic!("a machine's word of itself");
        };
        said.worker = true;
        skiff.store.put_machine(&said).expect("its word is kept");
    }
    skiff.rest_look(&mut due, Pace::USUAL, began);
    assert!(at_rest(&skiff).is_empty(), "no room names kestrel now");

    let dialled = |machine: &str, why: &str| {
        times_said(&format!(
            "{machine}'s link, let rest, is dialled again: {why}"
        ))
    };
    assert_eq!(
        (
            dialled(
                "tern",
                "fewer rooms than the ground it keeps stand linked with nothing on them"
            ),
            dialled("wren", "it rested as long as a link rests"),
            dialled("kestrel", "no room whose link is kept names it now"),
        ),
        (1, 1, 1),
        "each dial is said once, with why: {:?}",
        crate::lines::said()
    );
}

// A link let rest is dropped by the way that keeps it and dialled no
// more, with one line in the log, until something has it dialled.
// Time stands still but for what the test waits on.
#[tokio::test(start_paused = true)]
async fn a_link_let_rest_is_dropped_and_not_dialled_until_something_dials_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (store, refusals) = (Memory::default(), Refusals::default());
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let way = Saying {
        named: true,
        ..Saying::gone(dialled, true)
    };
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        store.clone(),
        membership,
        (None, starting_in(dir.path()), refusals.clone()),
        Whose::Given(named),
        || false,
    ));
    dials.recv().await.expect("the link is dialled");
    let ended = store.endings("wren", 0);

    assert!(refusals.at_rest.ask("wren", WHY), "its rest is asked");
    let hour = Duration::from_secs(60 * 60);
    assert!(
        tokio::time::timeout(hour, dials.recv()).await.is_err(),
        "at rest, it isn't dialled for as long as nothing dials it"
    );
    let rest = refusals.at_rest.of_machine("wren");
    assert_eq!(
        rest.map(|rest| rest.why),
        Some(WHY.to_owned()),
        "its way took the rest"
    );
    assert_eq!(
        store.endings("wren", 0),
        ended,
        "and counted no ending for it"
    );

    assert!(refusals.at_rest.dial("wren", "a start names it"));
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("dialled, its way dials again")
        .expect("the link is kept");
    keeping.abort();
}

// Whatever is asked of a machine at rest dials it first, and waits
// for its link: a rest is the node's own doing, so nothing is
// refused for it, what a round reads of how a take went no more than
// a start.
#[tokio::test(start_paused = true)]
async fn what_is_asked_of_a_machine_at_rest_dials_it_first_and_waits_for_its_link() {
    let at_rest = AtRest::default();
    at_rest.ask("wren", WHY);
    at_rest.taken("wren", 7).expect("wren is at rest");
    let asks = Asks::default().resting(at_rest.clone());

    let began = tokio::time::Instant::now();
    let stood = asks.stood("wren").await;
    assert!(
        stood.is_err(),
        "no link came, so it is answered as of any machine none reaches: {stood:?}"
    );
    assert_eq!(at_rest.of_machine("wren"), None, "the ask dialled it");
    assert!(
        began.elapsed() >= link::starts::DIALLED_WITHIN,
        "and waits for its link as long as a start waits for one that dropped"
    );
    assert_eq!(
        times_said("wren's link, let rest, is dialled again: something is asked of it"),
        1,
        "said once: {:?}",
        crate::lines::said()
    );
}

// Council 000139 (F1, F17, F23) on the head that had an ask put over
// a machine's link wait for a link let rest only while a way may
// yet bring it: the node's own wait, as a run or a carry names the
// machine, read nothing of the ways aside. With the machine's only
// way standing aside, its way in having said it stopped, each run
// and carry that named it inside the minute waited the whole of that
// wait for a link nothing dialled.
#[tokio::test(start_paused = true)]
async fn a_run_or_a_carry_waits_for_no_link_let_rest_whose_only_way_stands_aside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut claims) = linking_machines(dir.path());
    let _way = skiff.at_rest.kept(|| Some("wren".to_owned()));
    rested(
        &skiff,
        &mut claims,
        "wren",
        jiff::Timestamp::now().as_second(),
    );
    assert!(
        skiff.at_rest.dial("wren", "a start names it"),
        "what named it dials it out of its rest"
    );
    let began = tokio::time::Instant::now();
    skiff.dialled("wren", "a run names it").await;
    assert!(
        began.elapsed() >= REDIAL_AWAITED_MOST,
        "while its way may bring the link, a run waits the whole of its wait: {:?}",
        began.elapsed()
    );
    // Its way dialled, and its way in said the machine is stopped.
    let _aside = skiff.at_rest.aside().stands("wren");

    for why in ["a run names it", "a carry names it"] {
        assert!(
            skiff.at_rest.awaited("wren"),
            "{why}: wren is awaited still, so nothing but its way aside ends the wait"
        );
        let began = tokio::time::Instant::now();
        skiff.dialled("wren", why).await;
        assert!(
            began.elapsed() < REDIAL_LOOKED_EVERY,
            "{why}: it waits not one look for a link no way is left to bring: {:?}",
            began.elapsed()
        );
    }
}
